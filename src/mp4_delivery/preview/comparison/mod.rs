//! Explicit source-preserving comparison of a retained preview and original.
//! Current native decode, review rasters and retained readback stay distinct.
use super::*;
use super::super::{validation as complete,worker};
use crate::video_sandbox::PinnedLauncher;
use std::fs::File;
mod frames;
mod retained;
pub use frames::{FramePair,Raster};
pub use retained::{inspect,inspect_with_cancel,Inspection,Pin};
#[cfg(test)]
mod tests;

pub const REQUEST_SCHEMA:&str="optiflow.media-preview-comparison-request.v1";
pub const PLAN_SCHEMA:&str="optiflow.media-preview-comparison-plan.v1";
pub const EVIDENCE_SCHEMA:&str="optiflow.media-preview-comparison-evidence.v1";
pub const RECEIPT_SCHEMA:&str="optiflow.media-preview-comparison-receipt.v1";
const INTENT_BYTES:usize=131_072;
const HTML_BYTES:usize=65_536;

#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request{
    pub schema:String,pub preview:super::Pin,pub output_root:PathBuf,
    pub worker:PinnedLauncher,pub frame_ordinals:Vec<u64>,
    pub maximum_elapsed_milliseconds:u64,pub maximum_output_bytes:u64,
    pub maximum_working_bytes:u64,pub memory_admission_bytes:u64,
}
impl Request{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        ensure!(bytes.len()<=INTENT_BYTES,"comparison request exceeds128KiB");
        let wire:serde_json::Value=serde_json::from_slice(bytes)?;
        crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonRequest,&wire)?;
        let selected:Self=serde_json::from_slice(bytes)?;selected.validate()?;Ok(selected)
    }
    fn validate(&self)->Result<()>{
        normalized(&self.preview.directory)?;planning::valid_digest(&self.preview.receipt_digest)?;
        normalized(&self.output_root)?;normalized(&self.worker.path)?;planning::valid_digest(&self.worker.digest)?;
        ensure!(self.schema==REQUEST_SCHEMA&&(1..=MAX_ELAPSED_MS).contains(&self.maximum_elapsed_milliseconds)
            &&(1..=OUTPUT_BYTES).contains(&self.maximum_output_bytes)
            &&(1..=4_294_967_296).contains(&self.maximum_working_bytes)
            &&(134_217_728..=8_589_934_592).contains(&self.memory_admission_bytes)
            &&(1..=3).contains(&self.frame_ordinals.len())
            &&self.frame_ordinals.windows(2).all(|p|p[0]<p[1])
            &&self.frame_ordinals.iter().all(|n|*n<1800),
            "explicit sorted unique bounded comparison frames/time/output required");
        ensure!(!self.output_root.starts_with(&self.preview.directory),
            "comparison cannot write into its retained preview");
        Ok(())
    }
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Payload{
    pub request:Request,pub preview:super::Plan,pub candidate:Source,pub native:planning::Plan,
    pub maximum_png_bytes:u64,pub maximum_trace_bytes:u64,pub maximum_total_bytes:u64,
    pub projected_working_bytes:u64,pub projected_host_payload_bytes:u64,
    pub native_qualified:bool,pub source_mutation:bool,pub replacement_authority:bool,pub upload_authority:bool,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan{pub schema:String,pub plan_digest:EvidenceDigest,pub payload:Payload}
fn admission(request:&Request,preview:&super::Plan)->Result<super::super::Request>{
    let mut value=preview.payload.request.configuration.admission()?;
    value.sandbox.helper=request.worker.clone();
    value.artifact_root=request.output_root.clone();
    value.limits.elapsed_ms=request.maximum_elapsed_milliseconds;
    value.limits.working_bytes=request.maximum_working_bytes;
    value.limits.memory_admission_bytes=request.memory_admission_bytes;
    value.validate()?;Ok(value)
}
fn assemble(request:&Request,preview:super::Plan,candidate:Source,native:planning::Plan)->Result<Plan>{
    request.validate()?;preview.retained()?;planning::retained(&native)?;
    let selected=admission(request,&preview)?;
    ensure!(digest(&selected)?==digest(&native.payload.request)?
        &&digest(&native.payload.source)?==digest(&preview.payload.source)?
        &&candidate.path==request.preview.directory.join("candidate.mp4"),
        "comparison source/admission/candidate locator differs");
    super::validation::compare(&preview,&candidate.media)?;
    for old in &preview.payload.tools{
        if old.name=="worker"{continue;}
        ensure!(native.payload.tools.iter().any(|tool|tool==old),
            "comparison codec/guard tools differ from the preview owner");
    }
    ensure!(native.payload.tools.len()==preview.payload.tools.len()
        &&native.payload.tools.iter().filter(|t|t.name=="worker").count()==1
        &&native.payload.tools.iter().any(|t|t.name=="worker"&&t.path==request.worker.path
            &&t.content_digest==request.worker.digest),
        "explicit comparison worker subject differs");
    let w=&preview.payload.window;
    ensure!(request.frame_ordinals.iter().all(|n|*n<w.frame_count),
        "review frame exceeds actual selected preview");
    let g=&preview.payload.geometry.payload.canvas;
    let png=u64::from(g.width).checked_mul(u64::from(g.height)).and_then(|v|v.checked_mul(4))
        .and_then(|v|v.checked_add(65_536)).context("comparison PNG bound overflow")?;
    let trace=w.frame_count.checked_mul(256).and_then(|v|v.checked_add(65_536))
        .context("comparison framehash bound overflow")?;
    let total=png.checked_mul(2*request.frame_ordinals.len() as u64)
        .and_then(|v|v.checked_add(trace.checked_mul(2)?))
        .and_then(|v|v.checked_add(METADATA_BYTES as u64+INTENT_BYTES as u64+HTML_BYTES as u64+16_384))
        .context("comparison output bound overflow")?;
    let working=native.payload.projected_scratch_bytes.checked_add(total)
        .and_then(|v|v.checked_add(candidate.snapshot.logical_bytes))
        .context("comparison working bound overflow")?;
    let host=native.payload.projected_host_payload_bytes.checked_add(candidate.snapshot.logical_bytes)
        .and_then(|v|v.checked_add(png.checked_mul(4)?))
        .and_then(|v|v.checked_add(trace.checked_mul(2)?))
        .and_then(|v|v.checked_add(METADATA_BYTES as u64))
        .context("comparison host payload bound overflow")?;
    ensure!(total<=request.maximum_output_bytes&&working<=selected.limits.working_bytes
        &&host.checked_add(selected.sandbox.provider_subtree_memory_bytes)
            .is_some_and(|v|v<=selected.limits.memory_admission_bytes),
        "comparison output/working/host payload plus provider quota exceeds its selected limit");
    let payload=Payload{request:request.clone(),preview,candidate,native,maximum_png_bytes:png,
        maximum_trace_bytes:trace,maximum_total_bytes:total,projected_working_bytes:working,
        projected_host_payload_bytes:host,native_qualified:false,source_mutation:false,
        replacement_authority:false,upload_authority:false};
    let result=Plan{schema:PLAN_SCHEMA.into(),plan_digest:digest(&payload)?,payload};
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonPlan,&result)?;
    Ok(result)
}
impl Plan{
    pub(crate) fn retained(&self)->Result<()>{
        ensure!(self.schema==PLAN_SCHEMA&&self.plan_digest==digest(&self.payload)?
            &&self.plan_digest==assemble(&self.payload.request,self.payload.preview.clone(),
                self.payload.candidate.clone(),self.payload.native.clone())?.plan_digest,
            "retained comparison plan differs");
        Ok(())
    }
}
pub fn plan(request:&Request,cancel:impl Fn()->bool)->Result<Plan>{
    plan_at(request,cancel,Instant::now())
}
fn plan_at(request:&Request,cancel:impl Fn()->bool,started:Instant)->Result<Plan>{
    let stop=||cancel()||started.elapsed().as_millis()>=u128::from(request.maximum_elapsed_milliseconds);
    ensure!(!stop(),"comparison planning cancelled or deadline exhausted");
    request.validate()?;
    ensure!(!stop(),"comparison planning cancelled or deadline exhausted");
    let old=retained::preview(&request.preview,&stop)?;
    ensure!(!stop(),"comparison planning deadline exhausted");
    let native=planning::plan(&admission(request,&old.plan)?,&stop)?;
    let candidate=super::super::inspect(&request.preview.directory.join("candidate.mp4"),
        old.candidate_bytes,&stop)?;
    ensure!(candidate.content_digest==old.candidate_digest,
        "selected retained preview candidate changed");
    let result=assemble(request,old.plan,candidate,native)?;
    retained::preview(&request.preview,&stop)?;
    ensure!(!stop(),"comparison planning cancelled or deadline exhausted");Ok(result)
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence{
    pub schema:String,pub plan:Plan,pub source_probe:String,pub candidate_probe:String,
    pub reference:complete::Trace,pub candidate:complete::Trace,pub pairs:Vec<FramePair>,
    pub rasters:Vec<Raster>,pub invocations:Vec<runtime::Invocation>,
    pub source_current_at_capture:bool,pub preview_current_at_capture:bool,
    pub complete_reference_decode_observed:bool,pub complete_candidate_decode_observed:bool,
    pub visual_quality_approval:bool,pub native_qualified:bool,pub source_mutation:bool,
    pub candidate_reencoded:bool,pub replacement_authority:bool,pub upload_authority:bool,
    pub comparison_scope:String,
}
fn overlap(a:&Path,b:&Path)->bool{a.starts_with(b)||b.starts_with(a)}
fn disjoint(attempt:&Path,p:&Plan)->Result<()>{
    let q=&p.payload;
    for input in [&q.request.preview.directory,&q.preview.payload.source.path,
        &q.candidate.path,&q.request.worker.path]{
        ensure!(!overlap(attempt,input),"comparison output overlaps retained inputs");
    }
    for tool in &q.native.payload.tools{
        ensure!(!overlap(attempt,&tool.path),"comparison output overlaps a selected tool");
    }Ok(())
}
pub(super) fn reserve(plan:&Plan,written:u64)->Result<()>{
    let q=&plan.payload;
    let remaining=q.maximum_total_bytes.checked_sub(written).context("comparison total output exceeds plan")?;
    let floor=q.native.payload.request.limits.minimum_free_bytes
        .max(q.native.payload.request.sandbox.minimum_free_bytes);
    let needed=remaining.checked_add(floor).context("comparison reserve overflow")?;
    runtime::free(&q.request.output_root,needed)
}
fn member(plan:&Plan,directory:&File,written:&mut u64,name:&str,bytes:&[u8])->Result<()>{
    reserve(plan,*written)?;
    *written=written.checked_add(bytes.len() as u64).context("comparison output sum overflow")?;
    ensure!(*written<=plan.payload.maximum_total_bytes,"comparison output bound exhausted");
    runtime::write_member(directory,name,bytes)?;reserve(plan,*written)
}
pub fn run(request:&Request,cancel:impl Fn()->bool)->Result<Pin>{
    run_at(request,cancel,Instant::now())
}
fn run_at(request:&Request,cancel:impl Fn()->bool,started:Instant)->Result<Pin>{
    let stop=||cancel()||started.elapsed().as_millis()>=u128::from(request.maximum_elapsed_milliseconds);
    let prepared=plan_at(request,&stop,started)?;prepared.retained()?;
    let p=&prepared.payload;let config=admission(request,&p.preview)?;
    crate::candidate_artifact::validate_private_root(&request.output_root)?;
    reserve(&prepared,0)?;
    let mut session=runtime::Session::new_at(&config,&stop,started)?;
    ensure!(digest(&session.plan)?==digest(&p.native)?,"comparison native source/tools changed after planning");
    let version=session.invocations.first().and_then(|v|v.version_text.as_ref())
        .context("comparison FFmpeg version capture missing")?;
    ensure!(hash(version.as_bytes())==p.preview.payload.request.backend.provider.build_digest
        &&p.preview.payload.request.backend.provider.host_os==std::env::consts::OS
        &&p.preview.payload.request.backend.provider.host_architecture==std::env::consts::ARCH,
        "comparison current codec build/host differs");
    let (attempt,directory)=runtime::fresh_directory(&request.output_root,"media-comparison")?;
    disjoint(&attempt,&prepared)?;
    let result=(||->Result<Pin>{
        let mut written=0u64;
        let intent=serde_json::to_vec(&prepared)?;ensure!(intent.len()<=INTENT_BYTES,"comparison intent exceeds128KiB");
        member(&prepared,&directory,&mut written,"intent.json",&intent)?;
        let guard=||session.check();
        let held=BoundedFileObservation::open_mp4(&p.candidate.path,p.candidate.snapshot.logical_bytes,&guard)?;
        ensure!(held.digest()==&p.candidate.content_digest&&held.snapshot()==&p.candidate.snapshot,
            "comparison preview bytes changed");
        let candidate_bytes=held.read_mp4_bytes(&guard)?;
        let input=session.source_bytes()?;
        let source_media=&p.preview.payload.source.media;let candidate_media=&p.candidate.media;
        let source_probe=session.call(worker::Operation::Probe,&input,source_media)?;
        runtime::require_probe(&source_probe,source_media)?;
        let candidate_probe=session.call(worker::Operation::Probe,&candidate_bytes,candidate_media)?;
        runtime::require_probe(&candidate_probe,candidate_media)?;
        let settings=WorkerSettings{geometry:p.preview.payload.geometry.clone(),
            window:p.preview.payload.window.clone(),audio_bitrate_bps:p.preview.payload.request.audio.bitrate_bps};
        let reference_raw=session.call_comparison(&input,source_media,&settings,
            worker::ComparisonInput::OriginalSource,worker::ComparisonOutput::FrameHash)?;
        let candidate_raw=session.call(worker::Operation::DecodeVideo,&candidate_bytes,candidate_media)?;
        ensure!(reference_raw.len() as u64<=p.maximum_trace_bytes&&candidate_raw.len() as u64<=p.maximum_trace_bytes,
            "comparison trace exceeds selected-window bound");
        let reference_track=frames::reference_track(&settings.window,&candidate_media.video)?;
        let(reference,reference_rows)=complete::trace_rows(&reference_raw,&reference_track)?;
        let(candidate,candidate_rows)=complete::trace_rows(&candidate_raw,&candidate_media.video)?;
        let pairs=frames::pair(&settings.window,&reference_rows,&candidate_rows)?;
        member(&prepared,&directory,&mut written,"reference.framehash",&reference_raw)?;
        member(&prepared,&directory,&mut written,"candidate.framehash",&candidate_raw)?;
        let mut rasters=Vec::new();
        for ordinal in &request.frame_ordinals{
            for (role,source,media,name_prefix) in [
                (worker::ComparisonInput::OriginalSource,input.as_slice(),source_media,"reference"),
                (worker::ComparisonInput::PreviewCandidate,candidate_bytes.as_slice(),candidate_media,"candidate")]{
                reserve(&prepared,written)?;
                let bytes=session.call_comparison(source,media,&settings,role,worker::ComparisonOutput::Png{ordinal:*ordinal})?;
                let name=format!("{name_prefix}-{ordinal:04}.png");
                let observed=frames::png(&name,name_prefix,*ordinal,&bytes,&prepared)?;
                session.check()?;member(&prepared,&directory,&mut written,&name,&bytes)?;
                rasters.push(observed);
            }
        }
        held.verify_current_guarded(&||session.check())?;
        session.recheck()?;retained::preview(&request.preview,&stop)?;
        let evidence=Evidence{schema:EVIDENCE_SCHEMA.into(),plan:prepared.clone(),
            source_probe:String::from_utf8(source_probe)?,candidate_probe:String::from_utf8(candidate_probe)?,
            reference,candidate,pairs,rasters,invocations:session.invocations.clone(),
            source_current_at_capture:true,preview_current_at_capture:true,
            complete_reference_decode_observed:true,complete_candidate_decode_observed:true,
            visual_quality_approval:false,native_qualified:false,source_mutation:false,candidate_reencoded:false,
            replacement_authority:false,upload_authority:false,
            comparison_scope:"complete transformed-source/candidate YUV420p frame-hash pairing and selected full-resolution RGB8 review PNGs; lossy differences are not a quality score or approval".into()};
        retained::publish(&prepared,&evidence,&reference_raw,&candidate_raw,&attempt,&directory,&mut written,&stop,||{
            session.recheck()?;held.verify_current_guarded(&||session.check())?;
            retained::preview(&request.preview,&stop)?;Ok(())
        })
    })();
    result.with_context(||format!("comparison refused; retain private attempt {}",attempt.display()))
}
