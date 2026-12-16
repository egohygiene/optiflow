use super::*;
use crate::candidate_artifact::{open_directory,read_member_guarded,read_member_exact_guarded,require_private_root};
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin{pub schema:String,pub directory:PathBuf,pub receipt_digest:EvidenceDigest}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Member{pub name:String,pub digest:EvidenceDigest,pub bytes:u64}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt{
    schema:String,plan_digest:EvidenceDigest,members:Vec<Member>,state:String,
    native_qualified:bool,source_mutation:bool,replacement_authority:bool,upload_authority:bool,
}
#[derive(Debug,Serialize)]
pub struct Inspection{
    pub schema:String,pub artifact:Pin,pub preview:super::super::Pin,
    pub plan_digest:EvidenceDigest,pub frame_count:u64,pub matching_frame_hashes:u64,
    pub different_frame_hashes:u64,pub review_pngs:Vec<PathBuf>,pub review_page:PathBuf,
    pub retained_complete_reference_decode:bool,pub retained_complete_candidate_decode:bool,
    pub current_native_decode:bool,pub current_original_observed:bool,
    pub visual_quality_approval:bool,pub native_qualified:bool,pub source_mutation:bool,
    pub replacement_authority:bool,pub upload_authority:bool,pub comparison_scope:String,
}
pub(super) fn preview(pin:&super::super::Pin,cancel:&impl Fn()->bool)->Result<super::super::Evidence>{
    let check=||{ensure!(!cancel(),"upstream preview inspection cancelled");Ok::<(),anyhow::Error>(())};
    check()?;super::super::inspect_with_cancel(pin,cancel)?;
    let directory=open_directory(&pin.directory)?;
    require_private_root(&directory)?;
    let read=|name:&str,maximum:usize|read_member_guarded(&directory,name,maximum,&check);
    let read_exact=|name:&str,expected:u64,maximum:usize|read_member_exact_guarded(&directory,name,expected,maximum,&check);
    let receipt=read("preview.json",16_384)?;
    ensure!(hash(&receipt)==pin.receipt_digest,"selected upstream preview receipt changed");
    let r:serde_json::Value=serde_json::from_slice(&receipt)?;
    let expected=r["evidence_bytes"].as_u64().context("upstream evidence length absent")?;
    let body=read_exact("evidence.json",expected,METADATA_BYTES)?;
    ensure!(r["evidence_digest"]==serde_json::to_value(hash(&body))?
        &&r["evidence_bytes"].as_u64()==Some(body.len() as u64),"upstream preview evidence changed");
    let value:super::super::Evidence=serde_json::from_slice(&body)?;
    check()?;super::super::validation::same(&pin.directory,&directory)?;
    super::super::inspect_with_cancel(pin,cancel)?;check()?;
    Ok(value)
}
fn settings(p:&Plan)->WorkerSettings{
    WorkerSettings{geometry:p.payload.preview.payload.geometry.clone(),
        window:p.payload.preview.payload.window.clone(),
        audio_bitrate_bps:p.payload.preview.payload.request.audio.bitrate_bps}
}
fn raster_name(role:&str,ordinal:u64)->String{format!("{role}-{ordinal:04}.png")}
fn names(p:&Plan)->Vec<String>{
    let mut result=vec!["intent.json".into(),"evidence.json".into(),"reference.framehash".into(),"candidate.framehash".into(),"review.html".into()];
    for ordinal in &p.payload.request.frame_ordinals{
        result.push(raster_name("reference",*ordinal));result.push(raster_name("candidate",*ordinal));
    }result
}
fn version(i:&runtime::Invocation,name:&str,p:&Plan)->Result<()>{
    let text=i.version_text.as_ref().context("comparison version capture absent")?;
    let words=text.lines().next().unwrap_or("").split_whitespace().collect::<Vec<_>>();
    ensure!(words.len()>=3&&words[0]==name&&words[1]=="version"&&words[2]=="8.0.1"
        &&i.job_digest==digest(&(name,"-version"))?&&i.job.is_none()&&i.report.is_none()
        &&i.output_digest==hash(text.as_bytes())&&i.output_bytes==text.len() as u64,
        "comparison codec version capture differs");
    if name=="ffmpeg"{ensure!(i.output_digest==p.payload.preview.payload.request.backend.provider.build_digest,
        "comparison codec build capture differs");}Ok(())
}
fn invocations(e:&Evidence,reference:&[u8],candidate:&[u8])->Result<()>{
    let p=&e.plan;let n=&p.payload.native.payload;
    let request=&p.payload.request;let a=&n.request;let selected_settings=settings(p);
    let mut operations=vec!["ffmpeg_version","ffprobe_version","probe","probe",
        "transformed_reference_decode","decode_video"];
    for _ in &request.frame_ordinals{operations.extend(["transformed_reference_png","preview_candidate_png"]);}
    ensure!(e.invocations.len()==operations.len(),"comparison native operation membership differs");
    let mut elapsed=0u64;
    for (index,(i,label)) in e.invocations.iter().zip(operations).enumerate(){
        elapsed=elapsed.checked_add(i.elapsed_ms).context("comparison native time overflow")?;
        ensure!(i.operation==label&&elapsed<=request.maximum_elapsed_milliseconds,
            "comparison native sequence/shared time allowance differs");
        crate::video_sandbox::check_receipt(&i.resource,
            a.sandbox.provider_subtree_memory_bytes,a.sandbox.provider_scratch_bytes)?;
        if index<2{version(i,if index==0{"ffmpeg"}else{"ffprobe"},p)?;continue;}
        ensure!(i.version_text.is_none(),"comparison worker unexpectedly has a version capture");
        let value=i.job.clone().context("comparison worker job missing")?;
        let(original,base,args,job_digest)=if index==4||index>=6{
            let job:worker::ComparisonJob=serde_json::from_value(value.clone())?;job.validate()?;
            ensure!(serde_json::to_value(&job)?==value&&digest(&job.settings)?==digest(&selected_settings)?,
                "comparison settings/wire changed");
            let original=index==4||(index-6)%2==0;
            let output=if index==4{worker::ComparisonOutput::FrameHash}else{
                worker::ComparisonOutput::Png{ordinal:request.frame_ordinals[(index-6)/2]}};
            let role=if original{worker::ComparisonInput::OriginalSource}else{worker::ComparisonInput::PreviewCandidate};
            ensure!(job.input_role==role&&job.output==output,"comparison review input/output selection changed");
            let args=job.arguments()?;let pin=digest(&job)?;(original,job.admission,vec![args],pin)
        }else{
            let job:worker::Job=serde_json::from_value(value.clone())?;job.validate()?;
            ensure!(serde_json::to_value(&job)?==value&&job.operation==if index==5{worker::Operation::DecodeVideo}else{worker::Operation::Probe},
                "comparison complete probe/decode operation changed");
            let args=worker::expected_argv(&job)?;let pin=digest(&job)?;
            (index==2,job,args,pin)
        };
        let input=if original{&p.payload.preview.payload.source}else{&p.payload.candidate};
        ensure!(job_digest==i.job_digest&&base.input_digest==input.content_digest
            &&base.input_bytes==input.snapshot.logical_bytes&&base.media==input.media
            &&base.ffmpeg.path==a.ffmpeg.path&&base.ffmpeg.digest==a.ffmpeg.digest
            &&base.ffprobe.path==a.ffprobe.path&&base.ffprobe.digest==a.ffprobe.digest
            &&base.control==a.control&&base.allocation==n.allocation
            &&base.elapsed_ms<=request.maximum_elapsed_milliseconds
            &&base.provider_memory_bytes==a.sandbox.provider_subtree_memory_bytes
            &&base.scratch_bytes==a.sandbox.provider_scratch_bytes,
            "comparison worker input/tool/resource subject differs");
        let(expected,expected_bytes)=match index{
            2=>(hash(e.source_probe.as_bytes()),e.source_probe.len() as u64),
            3=>(hash(e.candidate_probe.as_bytes()),e.candidate_probe.len() as u64),
            4=>(hash(reference),reference.len() as u64),5=>(hash(candidate),candidate.len() as u64),
            _=>(e.rasters[index-6].digest.clone(),e.rasters[index-6].bytes),
        };
        ensure!(i.output_digest==expected&&i.output_bytes==expected_bytes,"comparison worker capture join differs");
        let report:worker::Report=serde_json::from_value(i.report.clone().context("comparison worker report absent")?)?;
        let tool=if base.operation==worker::Operation::Probe{&base.ffprobe.path}else{&base.ffmpeg.path};
        ensure!(report.schema=="optiflow.mp4-worker-report.v1"&&!report.runtime_qualified&&!report.source_mutation
            &&report.job_digest==i.job_digest&&report.output_digest==i.output_digest&&report.output_bytes==i.output_bytes
            &&report.pass_log_digests.is_empty()&&report.children.len()==args.len()
            &&report.children.iter().map(|c|&c.argv).eq(args.iter())
            &&report.children.iter().all(|c|c.exit_code==0&&c.stderr_bytes==0
                &&c.tool.as_str()==tool.to_string_lossy().as_ref()
                &&c.stdout_bytes==i.output_bytes&&c.stdout_digest==i.output_digest),
            "comparison native worker report/child/argv differs");
    }Ok(())
}
fn validate(e:&Evidence,reference:&[u8],candidate:&[u8])->Result<()>{
    let p=&e.plan;p.retained()?;
    ensure!(e.schema==EVIDENCE_SCHEMA&&reference.len() as u64<=p.payload.maximum_trace_bytes
        &&candidate.len() as u64<=p.payload.maximum_trace_bytes
        &&e.rasters.len()==p.payload.request.frame_ordinals.len()*2
        &&e.source_current_at_capture&&e.preview_current_at_capture
        &&e.complete_reference_decode_observed&&e.complete_candidate_decode_observed
        &&!e.visual_quality_approval&&!e.native_qualified&&!e.source_mutation&&!e.candidate_reencoded
        &&!e.replacement_authority&&!e.upload_authority
        &&e.comparison_scope=="complete transformed-source/candidate YUV420p frame-hash pairing and selected full-resolution RGB8 review PNGs; lossy differences are not a quality score or approval",
        "comparison evidence scope/authority differs");
    runtime::require_probe(e.source_probe.as_bytes(),&p.payload.preview.payload.source.media)?;
    runtime::require_probe(e.candidate_probe.as_bytes(),&p.payload.candidate.media)?;
    let reference_track=frames::reference_track(&p.payload.preview.payload.window,&p.payload.candidate.media.video)?;
    let(a,ar)=complete::trace_rows(reference,&reference_track)?;
    let(b,br)=complete::trace_rows(candidate,&p.payload.candidate.media.video)?;
    ensure!(a==e.reference&&b==e.candidate&&e.pairs==frames::pair(&p.payload.preview.payload.window,&ar,&br)?,
        "comparison traces/frame pairing changed");
    for (ordinal,images) in p.payload.request.frame_ordinals.iter().zip(e.rasters.chunks_exact(2)){
        ensure!(images[0].name==raster_name("reference",*ordinal)&&images[1].name==raster_name("candidate",*ordinal)
            &&images[0].role=="reference"&&images[1].role=="candidate"
            &&images.iter().all(|r|r.ordinal==*ordinal),
            "comparison review raster membership/order changed");
    }
    invocations(e,reference,candidate)?;
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonEvidence,e)?;
    Ok(())
}
pub(super) fn publish(p:&Plan,e:&Evidence,reference:&[u8],candidate:&[u8],
    path:&Path,directory:&File,written:&mut u64,cancel:impl Fn()->bool,
    precommit:impl Fn()->Result<()>)->Result<Pin>{
    let check=||{ensure!(!cancel(),"comparison finalization cancelled");Ok::<(),anyhow::Error>(())};
    let read_exact=|name:&str,expected:u64,maximum:usize|read_member_exact_guarded(directory,name,expected,maximum,&check);
    check()?;validate(e,reference,candidate)?;check()?;
    let evidence=serde_json::to_vec(e)?;ensure!(evidence.len()<=METADATA_BYTES,"comparison evidence exceeds bound");
    let intent=serde_json::to_vec(p)?;
    let html=frames::review_html(p,&e.pairs)?;
    member(p,directory,written,"evidence.json",&evidence)?;check()?;
    member(p,directory,written,"review.html",&html)?;check()?;
    let mut members=Vec::new();
    for name in names(p){
        precommit()?;
        let maximum=if name=="intent.json"{INTENT_BYTES}else if name=="evidence.json"{METADATA_BYTES}
            else if name=="review.html"{HTML_BYTES}
            else if name.ends_with(".framehash"){usize::try_from(p.payload.maximum_trace_bytes)?}
            else{usize::try_from(p.payload.maximum_png_bytes)?};
        let expected=match name.as_str(){
            "intent.json"=>intent.len() as u64,
            "evidence.json"=>evidence.len() as u64,
            "reference.framehash"=>reference.len() as u64,
            "candidate.framehash"=>candidate.len() as u64,
            "review.html"=>html.len() as u64,
            _=>e.rasters.iter().find(|r|r.name==name).context("comparison capture length absent")?.bytes,
        };
        let body=read_exact(&name,expected,maximum)?;
        if name=="intent.json"{ensure!(body==intent,"comparison intent changed");}
        if name=="evidence.json"{ensure!(body==evidence,"comparison evidence changed before receipt");}
        if name=="reference.framehash"{ensure!(body==reference,"reference trace changed");}
        if name=="candidate.framehash"{ensure!(body==candidate,"candidate trace changed");}
        if name=="review.html"{ensure!(body==html,"comparison review HTML changed");}
        if let Some(r)=e.rasters.iter().find(|r|r.name==name){
            ensure!(digest(r)?==digest(&frames::png(&r.name,&r.role,r.ordinal,&body,p)?)?,
                "comparison PNG bytes/facts changed");
        }
        members.push(Member{name,digest:hash(&body),bytes:body.len() as u64});
    }
    let receipt=Receipt{schema:RECEIPT_SCHEMA.into(),plan_digest:p.plan_digest.clone(),members,
        state:"complete_private_comparison_requires_review".into(),native_qualified:false,source_mutation:false,
        replacement_authority:false,upload_authority:false};
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonReceipt,&receipt)?;
    let raw=serde_json::to_vec(&receipt)?;ensure!(raw.len()<=16_384,"comparison receipt exceeds bound");
    precommit()?;check()?;super::super::validation::same(path,directory)?;
    runtime::require_member_names(path,&names(p),&precommit)?;check()?;
    member(p,directory,written,"comparison.json",&raw)?;directory.sync_all()?;check()?;
    super::super::validation::same(path,directory)?;
    let pin=Pin{schema:"optiflow.media-preview-comparison-pin.v1".into(),directory:path.into(),receipt_digest:hash(&raw)};
    check()?;Ok(pin)
}
pub fn inspect(pin:&Pin)->Result<Inspection>{
    inspect_with_cancel(pin,||false)
}
pub fn inspect_with_cancel(pin:&Pin,cancel:impl Fn()->bool)->Result<Inspection>{
    let check=||{ensure!(!cancel(),"comparison inspection cancelled");Ok::<(),anyhow::Error>(())};
    check()?;normalized(&pin.directory)?;planning::valid_digest(&pin.receipt_digest)?;
    ensure!(pin.schema=="optiflow.media-preview-comparison-pin.v1","comparison pin schema differs");
    let directory=open_directory(&pin.directory)?;require_private_root(&directory)?;
    let read=|name:&str,maximum:usize|read_member_guarded(&directory,name,maximum,&check);
    let read_exact=|name:&str,expected:u64,maximum:usize|read_member_exact_guarded(&directory,name,expected,maximum,&check);
    let raw=read("comparison.json",16_384)?;
    ensure!(hash(&raw)==pin.receipt_digest,"comparison receipt differs from independently selected pin");
    let receipt:Receipt=serde_json::from_slice(&raw)?;
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonReceipt,&receipt)?;
    ensure!(receipt.schema==RECEIPT_SCHEMA&&receipt.state=="complete_private_comparison_requires_review"
        &&!receipt.native_qualified&&!receipt.source_mutation&&!receipt.replacement_authority&&!receipt.upload_authority,
        "comparison receipt authority differs");
    let declared_intent=receipt.members.iter().find(|m|m.name=="intent.json").context("comparison intent declaration absent")?;
    let intent=read_exact("intent.json",declared_intent.bytes,INTENT_BYTES)?;check()?;
    ensure!(hash(&intent)==declared_intent.digest,"comparison intent declaration changed");
    let p:Plan=serde_json::from_slice(&intent)?;p.retained()?;
    ensure!(receipt.plan_digest==p.plan_digest&&receipt.members.iter().map(|m|m.name.clone()).eq(names(&p)),
        "comparison receipt membership/plan differs");
    let mut total=raw.len() as u64;let mut evidence=None;let mut reference=None;let mut candidate=None;
    for m in &receipt.members{
        check()?;let maximum=if m.name=="intent.json"{INTENT_BYTES}else if m.name=="evidence.json"{METADATA_BYTES}
            else if m.name=="review.html"{HTML_BYTES}
            else if m.name.ends_with(".framehash"){usize::try_from(p.payload.maximum_trace_bytes)?}
            else{usize::try_from(p.payload.maximum_png_bytes)?};
        let body=read_exact(&m.name,m.bytes,maximum)?;
        if m.name=="intent.json"{ensure!(body==intent,"comparison intent changed during inspection");}
        ensure!(m.digest==hash(&body)&&m.bytes==body.len() as u64,"comparison member bytes changed");
        total=total.checked_add(m.bytes).context("comparison retained bytes overflow")?;
        ensure!(total<=p.payload.maximum_total_bytes,"comparison retained total exceeds plan");
        match m.name.as_str(){
            "evidence.json"=>evidence=Some(body),"reference.framehash"=>reference=Some(body),
            "candidate.framehash"=>candidate=Some(body),_=>{},
        }
    }
    let body=evidence.context("comparison evidence absent")?;let e:Evidence=serde_json::from_slice(&body)?;
    ensure!(digest(&e.plan)?==digest(&p)?,"comparison evidence plan changed");
    validate(&e,&reference.context("reference trace absent")?,&candidate.context("candidate trace absent")?)?;
    let html_member=receipt.members.iter().find(|m|m.name=="review.html").context("comparison HTML declaration absent")?;
    let html=read_exact("review.html",html_member.bytes,HTML_BYTES)?;
    ensure!(hash(&html)==html_member.digest && html==frames::review_html(&p,&e.pairs)?,"retained comparison HTML changed");
    let mut review_pngs=Vec::new();
    for r in &e.rasters{
        check()?;
        let member=receipt.members.iter().find(|m|m.name==r.name).context("review PNG receipt member absent")?;
        ensure!(member.digest==r.digest && member.bytes==r.bytes,"review PNG receipt/evidence capture differs");
        let bytes=read_exact(&r.name,r.bytes,usize::try_from(p.payload.maximum_png_bytes)?)?;
        ensure!(digest(r)?==digest(&frames::png(&r.name,&r.role,r.ordinal,&bytes,&p)?)?,
            "retained review PNG pixels/geometry changed");
        review_pngs.push(pin.directory.join(&r.name));
    }
    // Reobserve the independently pinned upstream preview, never the original.
    let old=preview(&p.payload.request.preview,&cancel)?;
    ensure!(old.plan.plan_digest==p.payload.preview.plan_digest&&old.candidate_digest==p.payload.candidate.content_digest,
        "retained upstream preview identity changed");
    let mut expected=names(&p);expected.push("comparison.json".into());
    runtime::require_member_names(&pin.directory,&expected,&check)?;
    check()?;super::super::validation::same(&pin.directory,&directory)?;
    ensure!(read_exact("comparison.json",raw.len() as u64,16_384)?==raw,"comparison receipt changed during inspection");
    let matches=e.pairs.iter().filter(|p|p.decoded_frame_hashes_equal).count() as u64;
    let result=Inspection{schema:"optiflow.media-preview-comparison-inspection.v1".into(),artifact:pin.clone(),
        preview:p.payload.request.preview.clone(),plan_digest:p.plan_digest,
        frame_count:e.pairs.len() as u64,matching_frame_hashes:matches,
        different_frame_hashes:e.pairs.len() as u64-matches,review_pngs,review_page:pin.directory.join("review.html"),
        retained_complete_reference_decode:true,retained_complete_candidate_decode:true,
        current_native_decode:false,current_original_observed:false,visual_quality_approval:false,
        native_qualified:false,source_mutation:false,replacement_authority:false,upload_authority:false,
        comparison_scope:e.comparison_scope};
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonInspection,&result)?;
    check()?;Ok(result)
}
