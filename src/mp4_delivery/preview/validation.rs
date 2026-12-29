//! Independent retained-container/complete-decode observations. Human-visible
//! quality and source-specific perceptual comparison remain explicitly pending.
use super::*;
use super::super::{validation as complete,worker};
use std::fs::File;

#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Evidence {
    pub schema:String,pub plan:Plan,pub candidate_digest:EvidenceDigest,pub candidate_bytes:u64,
    pub candidate:container::Summary,pub source_probe:String,pub candidate_probe:String,
    pub candidate_video_framehash:String,pub candidate_audio_framehash:String,
    pub candidate_video:complete::Trace,pub candidate_audio:complete::Trace,
    pub decoded_audio_tail_samples:u64,pub invocations:Vec<runtime::Invocation>,
    pub full_native_decode_observed:bool,pub visual_reference_comparison:bool,
    pub audio_content_equivalence:bool,pub native_qualified:bool,pub quality_review:String,
    pub source_unchanged_at_precommit:bool,pub source_mutation:bool,
    pub replacement_authority:bool,pub upload_authority:bool,
}
pub(super) fn compare(plan:&Plan,candidate:&container::Summary)->Result<()> {
    plan.retained()?;
    let p=&plan.payload;let source=&p.source.media;let zero=container::Time::new(0,1)?;
    ensure!(candidate.schema==source.schema && candidate.movie_timescale==source.movie_timescale
        && candidate.metadata==source.metadata,"preview movie clock/supported metadata changed");
    let v=&candidate.video;let a=&candidate.audio;
    ensure!(v.kind==source.video.kind && u32::from(v.width)==p.geometry.payload.canvas.width
        && u32::from(v.height)==p.geometry.payload.canvas.height
        && u64::from(v.sample_count)==p.window.frame_count && v.frame_period==Some(p.window.frame_period)
        && v.timescale==source.video.timescale && v.presentation_start==zero
        && v.presentation_end==p.window.duration && v.edit_start==zero && v.edit_duration==p.window.duration,
        "preview video geometry/count/clock/extent differs");
    ensure!(a.kind==source.audio.kind && a.channels==source.audio.channels
        && a.sample_rate==source.audio.sample_rate && a.timescale==source.audio.timescale
        && a.edit_start==zero && a.edit_duration==p.window.duration,
        "preview AAC channels/rate/logical extent differs");
    require_audio_extent(a, p.window.duration, p.window.audio_sample_count)?;
    Ok(())
}
fn validate(e:&Evidence,content:&EvidenceDigest,bytes:u64)->Result<()> {
    e.plan.retained()?;compare(&e.plan,&e.candidate)?;
    let p=&e.plan.payload;let c=&p.request.configuration;
    ensure!(e.schema==EVIDENCE_SCHEMA && e.candidate_digest==*content && e.candidate_bytes==bytes
        && bytes>0 && bytes<=c.limits.candidate_bytes && e.full_native_decode_observed
        && !e.visual_reference_comparison && !e.audio_content_equivalence && !e.native_qualified
        && e.quality_review=="required; preview_video_and_AAC_are_explicitly_lossy"
        && e.source_unchanged_at_precommit && !e.source_mutation && !e.replacement_authority && !e.upload_authority,
        "preview evidence identity/authority differs");
    runtime::require_probe(e.source_probe.as_bytes(),&p.source.media)?;
    runtime::require_probe(e.candidate_probe.as_bytes(),&e.candidate)?;
    ensure!(e.candidate_video==complete::trace(e.candidate_video_framehash.as_bytes(),&e.candidate.video)?
        && e.candidate_audio==complete::trace(e.candidate_audio_framehash.as_bytes(),&e.candidate.audio)?,
        "preview complete decode trace rebound");
    let zero=container::Time::new(0,1)?;
    let samples=e.candidate_audio.decoded_audio_samples.context("complete preview PCM extent absent")?;
    ensure!(e.candidate_video.first_pts==zero && e.candidate_video.last_end==p.window.duration
        && e.candidate_video.frames==p.window.frame_count && e.candidate_audio.first_pts==zero
        && samples>=p.window.audio_sample_count
        && samples-p.window.audio_sample_count<=2048
        && e.decoded_audio_tail_samples==samples-p.window.audio_sample_count,
        "preview complete frame/sample extent differs; raw AAC tail must remain explicit");
    let operations=["ffmpeg_version","ffprobe_version","probe","preview_encode","probe","decode_video","decode_audio"];
    ensure!(e.invocations.len()==operations.len(),"preview native operation membership differs");
    let admission=c.admission()?;
    let legacy=planning::assemble(&admission,p.source.clone(),p.tools.clone())?;
    for (index,(invocation,operation)) in e.invocations.iter().zip(operations).enumerate() {
        ensure!(invocation.operation==operation && invocation.elapsed_ms<=c.limits.elapsed_ms,
            "preview native operation order/budget differs");
        crate::video_sandbox::check_receipt(&invocation.resource,
            c.sandbox.provider_subtree_memory_bytes,c.sandbox.provider_scratch_bytes)?;
        if index<2 {
            let text=invocation.version_text.as_ref().context("version capture absent")?;
            let name=if index==0{"ffmpeg"}else{"ffprobe"};
            let words=text.lines().next().unwrap_or("").split_whitespace().collect::<Vec<_>>();
            ensure!(words.len()>=3 && words[0]==name && words[1]=="version" && words[2]=="8.0.1"
                && invocation.job_digest==digest(&(name,"-version"))?
                && invocation.job.is_none() && invocation.report.is_none()
                && invocation.output_digest==hash(text.as_bytes()) && invocation.output_bytes==text.len() as u64,
                "preview version subject differs");
            if index==0 {ensure!(invocation.output_digest==p.request.backend.provider.build_digest,
                "preview build capture differs from selected backend");}
            continue;
        }
        let report:worker::Report=serde_json::from_value(invocation.report.clone().context("worker report absent")?)?;
        ensure!(report.schema=="optiflow.mp4-worker-report.v1" && !report.runtime_qualified
            && !report.source_mutation && report.job_digest==invocation.job_digest
            && report.output_digest==invocation.output_digest && report.output_bytes==invocation.output_bytes
            && report.pass_log_digests.is_empty(),"preview worker envelope differs");
        let job_value=invocation.job.clone().context("worker job absent")?;
        let (base,expected_args)=if index==3 {
            let job:worker::PreviewJob=serde_json::from_value(job_value)?;job.validate()?;
            ensure!(digest(&job)?==invocation.job_digest && job.settings.window==p.window
                && job.settings.audio_bitrate_bps==p.request.audio.bitrate_bps
                && digest(&job.settings.geometry)?==digest(&p.geometry)?,
                "preview worker geometry/window/audio changed");
            let args=vec![job.arguments()?];(job.admission,args)
        } else {
            let job:worker::Job=serde_json::from_value(job_value)?;job.validate()?;
            ensure!(digest(&job)?==invocation.job_digest,"preview worker job rebound");
            let expected=match index {2|4=>worker::Operation::Probe,5=>worker::Operation::DecodeVideo,_=>worker::Operation::DecodeAudio};
            ensure!(job.operation==expected,"preview decode/probe operation differs");
            let args=worker::expected_argv(&job)?;(job,args)
        };
        let original=index==2||index==3;
        let expected_input=if original{&p.source.content_digest}else{content};
        let expected_bytes=if original{p.source.snapshot.logical_bytes}else{bytes};
        let expected_media=if original{&p.source.media}else{&e.candidate};
        ensure!(base.input_digest==*expected_input && base.input_bytes==expected_bytes
            && base.media==*expected_media && base.ffmpeg.path==c.ffmpeg.path && base.ffmpeg.digest==c.ffmpeg.digest
            && base.ffprobe.path==c.ffprobe.path && base.ffprobe.digest==c.ffprobe.digest
            && base.elapsed_ms<=c.limits.elapsed_ms && base.control==c.control
            && base.allocation==legacy.payload.allocation
            && base.provider_memory_bytes==c.sandbox.provider_subtree_memory_bytes
            && base.scratch_bytes==c.sandbox.provider_scratch_bytes,
            "preview worker source/tool/resource subject differs");
        let selected_tool=if base.operation==worker::Operation::Probe {&base.ffprobe.path}else{&base.ffmpeg.path};
        ensure!(report.children.len()==expected_args.len()
            && report.children.iter().map(|v|&v.argv).eq(expected_args.iter())
            && report.children.iter().all(|v|v.exit_code==0 && v.stderr_bytes==0
                && v.tool.as_str()==selected_tool.to_string_lossy().as_ref()),
            "preview worker child/argv differs");
        for child in &report.children {
            ensure!(if index==3 {
                child.stdout_bytes==0 && child.stdout_digest==hash(&[])
            } else {
                child.stdout_bytes==invocation.output_bytes && child.stdout_digest==invocation.output_digest
            },"preview worker child capture join differs");
        }
        let expected_output=match index {
            2=>hash(e.source_probe.as_bytes()),3=>content.clone(),
            4=>hash(e.candidate_probe.as_bytes()),5=>e.candidate_video.trace_digest.clone(),
            _=>e.candidate_audio.trace_digest.clone(),
        };
        ensure!(invocation.output_digest==expected_output,"preview worker output capture join differs");
    }
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewEvidence,e)?;
    Ok(())
}
pub(super) fn evidence(plan:Plan,candidate:container::Summary,bytes:&[u8],source_probe:Vec<u8>,
    candidate_probe:Vec<u8>,video:Vec<u8>,audio:Vec<u8>,invocations:Vec<runtime::Invocation>)->Result<Evidence> {
    let candidate_video=complete::trace(&video,&candidate.video)?;
    let candidate_audio=complete::trace(&audio,&candidate.audio)?;
    let tail=candidate_audio.decoded_audio_samples.context("preview PCM extent absent")?
        .checked_sub(plan.payload.window.audio_sample_count).context("preview PCM shorter than selected window")?;
    let e=Evidence{schema:EVIDENCE_SCHEMA.into(),plan,candidate_digest:hash(bytes),candidate_bytes:bytes.len() as u64,
        candidate,source_probe:String::from_utf8(source_probe)?,candidate_probe:String::from_utf8(candidate_probe)?,
        candidate_video_framehash:String::from_utf8(video)?,candidate_audio_framehash:String::from_utf8(audio)?,
        candidate_video,candidate_audio,decoded_audio_tail_samples:tail,invocations,
        full_native_decode_observed:true,visual_reference_comparison:false,audio_content_equivalence:false,
        native_qualified:false,quality_review:"required; preview_video_and_AAC_are_explicitly_lossy".into(),
        source_unchanged_at_precommit:true,source_mutation:false,replacement_authority:false,upload_authority:false};
    validate(&e,&e.candidate_digest,e.candidate_bytes)?;Ok(e)
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Pin {pub directory:PathBuf,pub receipt_digest:EvidenceDigest}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
struct Receipt {
    schema:String,plan_digest:EvidenceDigest,candidate_digest:EvidenceDigest,candidate_bytes:u64,
    evidence_digest:EvidenceDigest,evidence_bytes:u64,intent_digest:EvidenceDigest,
    state:String,native_qualified:bool,replacement_authority:bool,upload_authority:bool,
}
#[derive(Debug,Serialize)]
pub struct Inspection {
    pub schema:String,pub artifact:Pin,pub candidate:PathBuf,pub plan_digest:EvidenceDigest,
    pub source_digest:EvidenceDigest,pub candidate_digest:EvidenceDigest,pub candidate_bytes:u64,
    pub retained_full_native_decode_observed:bool,pub current_native_decode:bool,
    pub current_original_observed:bool,pub decoded_audio_tail_samples:u64,
    pub quality_review:String,pub native_qualified:bool,pub replacement_authority:bool,pub upload_authority:bool,
}
pub(super) fn same(path:&Path,held:&File)->Result<()> {
    #[cfg(unix)] {
        let current=crate::candidate_artifact::open_directory(path)?;
        let a=rustix::fs::fstat(held)?;let b=rustix::fs::fstat(&current)?;
        ensure!(a.st_dev==b.st_dev && a.st_ino==b.st_ino,"preview attempt directory changed");
        Ok(())
    }
    #[cfg(not(unix))] {let _=(path,held);anyhow::bail!("private preview unavailable")}
}
pub(super) fn candidate_read_limit(plan:&Plan,declared_bytes:u64)->Result<u64> {
    plan.retained()?;
    ensure!(declared_bytes>0 && declared_bytes<=plan.payload.request.configuration.limits.candidate_bytes,
        "retained preview candidate exceeds its selected byte ceiling");
    Ok(declared_bytes)
}
pub(super) fn publish(path:&Path,directory:&File,bytes:&[u8],e:&Evidence,
    cancel:impl Fn()->bool,precommit:impl Fn()->Result<()>)->Result<Pin> {
    let check=||{ensure!(!cancel(),"preview finalization cancelled");Ok::<(),anyhow::Error>(())};
    check()?;validate(e,&hash(bytes),bytes.len() as u64)?;check()?;
    let body=serde_json::to_vec(e)?;ensure!(body.len()<=METADATA_BYTES,"preview evidence exceeds bound");
    runtime::write_member(directory,"evidence.json",&body)?;check()?;
    let expected_intent=serde_json::to_vec(&e.plan)?;
    let intent=crate::candidate_artifact::read_member_exact_guarded(directory,"intent.json",expected_intent.len() as u64,METADATA_BYTES,&check)?;
    ensure!(intent==expected_intent,"preview retained intent differs");
    let retained=crate::candidate_artifact::read_member_exact_guarded(directory,"candidate.mp4",bytes.len() as u64,
        usize::try_from(e.plan.payload.request.configuration.limits.candidate_bytes)?,&check)?;
    ensure!(retained==bytes,"preview candidate changed before receipt");
    precommit()?;check()?;same(path,directory)?;
    let receipt=Receipt{schema:RECEIPT_SCHEMA.into(),plan_digest:e.plan.plan_digest.clone(),
        candidate_digest:hash(bytes),candidate_bytes:bytes.len() as u64,evidence_digest:hash(&body),
        evidence_bytes:body.len() as u64,intent_digest:hash(&intent),
        state:"complete_private_preview_requires_review".into(),native_qualified:false,
        replacement_authority:false,upload_authority:false};
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewReceipt,&receipt)?;
    let raw=serde_json::to_vec(&receipt)?;
    check()?;runtime::write_member(directory,"preview.json",&raw)?;directory.sync_all()?;
    same(path,directory)?;check()?;
    let pin=Pin{directory:path.into(),receipt_digest:hash(&raw)};
    inspect_with_cancel(&pin,&cancel)?;Ok(pin)
}
/// Compatibility wrapper for callers without a cancellation token.
pub fn inspect(pin:&Pin)->Result<Inspection> {
    inspect_with_cancel(pin,||false)
}
/// Recheck retained bytes with cooperative cancellation/deadline checks.
pub fn inspect_with_cancel(pin:&Pin,cancel:impl Fn()->bool)->Result<Inspection> {
    let guard=||{ensure!(!cancel(),"preview inspection cancelled");Ok::<(),anyhow::Error>(())};
    guard()?;normalized(&pin.directory)?;planning::valid_digest(&pin.receipt_digest)?;
    let directory=crate::candidate_artifact::open_directory(&pin.directory)?;
    crate::candidate_artifact::require_private_root(&directory)?;guard()?;
    let read=|name:&str,maximum:usize|crate::candidate_artifact::read_member_guarded(&directory,name,maximum,&guard);
    let read_exact=|name:&str,expected:u64,maximum:usize|crate::candidate_artifact::read_member_exact_guarded(&directory,name,expected,maximum,&guard);
    let raw=read("preview.json",16_384)?;
    ensure!(hash(&raw)==pin.receipt_digest,"preview receipt differs from selected pin");
    let receipt:Receipt=serde_json::from_slice(&raw)?;
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewReceipt,&receipt)?;
    ensure!(receipt.schema==RECEIPT_SCHEMA && receipt.state=="complete_private_preview_requires_review"
        && !receipt.native_qualified && !receipt.replacement_authority && !receipt.upload_authority
        && receipt.evidence_bytes<=METADATA_BYTES as u64,"preview receipt scope differs");
    let body=read_exact("evidence.json",receipt.evidence_bytes,METADATA_BYTES)?;
    ensure!(body.len() as u64==receipt.evidence_bytes && hash(&body)==receipt.evidence_digest,"preview evidence changed");
    let e:Evidence=serde_json::from_slice(&body)?;
    let expected_intent=serde_json::to_vec(&e.plan)?;
    let intent=read_exact("intent.json",expected_intent.len() as u64,METADATA_BYTES)?;
    ensure!(hash(&intent)==receipt.intent_digest && intent==expected_intent
        && e.plan.plan_digest==receipt.plan_digest,"preview intent changed");
    guard()?;let maximum=candidate_read_limit(&e.plan,receipt.candidate_bytes)?;guard()?;
    ensure!(e.candidate_bytes==receipt.candidate_bytes && e.candidate_digest==receipt.candidate_digest,
        "retained preview candidate declarations differ");
    let file=BoundedFileObservation::open_mp4(&pin.directory.join("candidate.mp4"),maximum,&guard)?;
    ensure!(file.digest()==&receipt.candidate_digest && file.snapshot().logical_bytes==receipt.candidate_bytes,
        "preview candidate bytes changed");
    let observed=container::observe(&file,&guard)?;
    ensure!(observed.summary==e.candidate,"preview retained container differs");
    guard()?;validate(&e,file.digest(),file.snapshot().logical_bytes)?;guard()?;
    ensure!(file.snapshot().link_count==1,"preview candidate must remain singly linked");
    let members=["intent.json","candidate.mp4","evidence.json","preview.json"].map(str::to_owned);
    runtime::require_member_names(&pin.directory,&members,&guard)?;
    file.verify_current_guarded(&guard)?;same(&pin.directory,&directory)?;guard()?;
    ensure!(read_exact("preview.json",raw.len() as u64,16_384)?==raw,"preview receipt changed during inspection");
    let result=Inspection{schema:"optiflow.media-preview-inspection.v1".into(),artifact:pin.clone(),
        candidate:pin.directory.join("candidate.mp4"),plan_digest:e.plan.plan_digest.clone(),
        source_digest:e.plan.payload.source.content_digest.clone(),candidate_digest:receipt.candidate_digest,
        candidate_bytes:receipt.candidate_bytes,retained_full_native_decode_observed:true,current_native_decode:false,
        current_original_observed:false,decoded_audio_tail_samples:e.decoded_audio_tail_samples,
        quality_review:e.quality_review,native_qualified:false,replacement_authority:false,upload_authority:false};
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewInspection,&result)?;
    guard()?;Ok(result)
}
