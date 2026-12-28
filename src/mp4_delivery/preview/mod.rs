//! Explicit bounded preview over existing MP4 source/process/resource owners.
//! The new private result never inherits lossless/replacement/upload authority.
use super::*;
use anyhow::Context;
use crate::{media_backend as backend,media_geometry as geometry};
use crate::video_sandbox::{LinuxVideoSandbox,PinnedLauncher};
use std::time::Instant;
mod validation;
pub mod comparison;
pub use validation::{Evidence,Inspection,Pin,inspect,inspect_with_cancel};
#[cfg(test)]
mod tests;

pub const REQUEST_SCHEMA:&str="optiflow.media-preview-request.v1";
pub const PLAN_SCHEMA:&str="optiflow.media-preview-plan.v1";
pub const RECEIPT_SCHEMA:&str="optiflow.media-preview-receipt.v1";
pub const EVIDENCE_SCHEMA:&str="optiflow.media-preview-evidence.v1";

#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Configuration {
    pub source:PathBuf,pub ffmpeg:PinnedLauncher,pub ffprobe:PinnedLauncher,
    pub sandbox:LinuxVideoSandbox,pub private_workdir:PathBuf,pub artifact_root:PathBuf,
    pub control:RateControl,pub limits:Limits,
}
impl Configuration {
    fn admission(&self)->Result<Request> {
        ensure!(matches!(&self.control,RateControl::Quality{crf,..} if (1..=51).contains(crf)),
            "preview currently requires explicit one-pass quality control");
        let value=Request{schema:planning::REQUEST_SCHEMA.into(),profile:PROFILE.into(),
            source:self.source.clone(),ffmpeg:self.ffmpeg.clone(),ffprobe:self.ffprobe.clone(),
            sandbox:self.sandbox.clone(),private_workdir:self.private_workdir.clone(),
            artifact_root:self.artifact_root.clone(),control:self.control.clone(),
            audio:"copy".into(),metadata:"preserve_supported_allow_encoder_change".into(),
            limits:self.limits.clone()};
        // Borrow the existing source/tool/resource admission, not its full-media
        // encoder intent. Preview's versioned audio/window/argv contract is below.
        value.validate()?;Ok(value)
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WindowSelection {pub start_milliseconds:u64,pub duration_milliseconds:u64}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AudioSelection {pub kind:String,pub bitrate_bps:u32}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewRequest {
    pub schema:String,pub configuration:Configuration,pub backend:backend::Request,
    pub geometry:geometry::Request,pub window:WindowSelection,pub audio:AudioSelection,
}
impl PreviewRequest {
    pub fn from_json_slice(bytes:&[u8])->Result<Self> {
        ensure!(bytes.len()<=131_072,"preview request exceeds128KiB");
        let wire:serde_json::Value=serde_json::from_slice(bytes)?;
        crate::contracts::validate(crate::contracts::Contract::MediaPreviewRequest,&wire)?;
        let request:Self=serde_json::from_slice(bytes)?;request.validate()?;Ok(request)
    }
    fn validate(&self)->Result<()> {
        ensure!(self.schema==REQUEST_SCHEMA && self.window.duration_milliseconds>0
            && self.window.duration_milliseconds<=30_000 && self.window.start_milliseconds<=900_000,
            "explicit preview window must be positive and at most30seconds");
        ensure!(self.audio.kind=="reencode_aac" && (64_000..=512_000).contains(&self.audio.bitrate_bps),
            "preview requires explicit lossy AAC policy and bitrate; audio-copy is not implied");
        self.configuration.admission()?;self.backend.validate()?;geometry::resolve(&self.geometry)?;
        ensure!(self.backend.provider.content_digest==self.configuration.ffmpeg.digest
            && self.backend.provider.version=="8.0.1","preview backend differs from selected FFmpeg");
        let selected=backend::resolve(&self.backend)?;
        let profile=selected.payload.effective_profile.context("preview backend unavailable")?;
        let geo=geometry::resolve(&self.geometry)?;
        ensure!(profile.backend==backend::Backend::Software
            && profile.container==backend::ContainerPath::DirectMp4
            && profile.pixel_format==backend::PixelFormat::Yuv420p
            && profile.width==geo.payload.canvas.width && profile.height==geo.payload.canvas.height
            && profile.width_alignment==self.geometry.alignment.width
            && profile.height_alignment==self.geometry.alignment.height
            && profile.width<=4096 && profile.height<=2160,
            "preview requires exact software/direct-MP4 geometry within current container bounds");
        Ok(())
    }
}
#[derive(Debug,Clone,PartialEq,Eq,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Window {
    pub start_milliseconds:u64,pub duration_milliseconds:u64,pub first_frame:u64,
    pub frame_count:u64,pub first_audio_sample:u64,pub audio_sample_count:u64,
    pub duration:container::Time,pub frame_period:container::Time,
}
fn count(time:container::Time,period:container::Time)->Result<u64> {
    ensure!(time.numerator>=0 && period.numerator>0 && time.denominator>0 && period.denominator>0,
        "positive source/window clock required");
    let n=u128::try_from(time.numerator)?*u128::from(period.denominator);
    let d=u128::from(time.denominator)*u128::try_from(period.numerator)?;
    ensure!(n%d==0,"preview boundary is not exactly aligned to source frames/samples");
    Ok(u64::try_from(n/d)?)
}
// The edit list states an intended playing duration. Check the independently
// observed sample tables as well. AAC packets may precede zero for priming.
fn require_audio_extent(
    audio: &container::TrackSummary,
    end: container::Time,
    end_sample: u64,
) -> Result<()> {
    let zero = container::Time::new(0, 1)?;
    ensure!(
        audio.presentation_start.denominator > 0
            && audio.presentation_end.denominator > 0
            && audio.presentation_start <= zero
            && audio.presentation_end >= end,
        "AAC sample timeline does not cover the selected presentation"
    );
    // Same AAC-LC ceiling as the full decode validator. An edit cannot create
    // samples beyond the packet budget, even if a duration table claims more.
    let spare = (u64::from(audio.sample_count) * 1024)
        .checked_sub(end_sample)
        .context("AAC packet count cannot cover the selected sample boundary")?;
    let priming = u128::from(audio.presentation_start.numerator.unsigned_abs())
        * u128::from(audio.sample_rate);
    ensure!(
        priming <= u128::from(spare) * u128::from(audio.presentation_start.denominator),
        "AAC priming leaves too few samples for the selected presentation"
    );
    Ok(())
}

pub(crate) fn window(selected:&WindowSelection,media:&container::Summary)->Result<Window> {
    ensure!((1..=30_000).contains(&selected.duration_milliseconds) && selected.start_milliseconds<=900_000,
        "bounded preview window required");
    let zero=container::Time::new(0,1)?;
    ensure!(media.video.edit_start==zero && media.audio.edit_start==zero
        && media.video.presentation_start==zero,"initial preview requires zero-origin edited tracks");
    let start=container::Time::new(i128::from(selected.start_milliseconds),1000)?;
    let duration=container::Time::new(i128::from(selected.duration_milliseconds),1000)?;
    let end=start.add(duration)?;
    ensure!(
        media.video.edit_duration.denominator > 0
            && media.audio.edit_duration.denominator > 0
            && media.video.presentation_end.denominator > 0
            && end <= media.video.edit_duration
            && end <= media.audio.edit_duration
            && end <= media.video.presentation_end,
        "preview window exceeds the edited source or video sample timeline"
    );
    let period=media.video.frame_period.context("CFR frame period required")?;
    let frames=count(duration,period)?;let first=count(start,period)?;
    ensure!((1..=1800).contains(&frames) && first.checked_add(frames).is_some_and(|v|v<=u64::from(media.video.sample_count)),
        "preview frame window exceeds bounded source extent");
    let sample=container::Time::new(1,u64::from(media.audio.sample_rate))?;
    require_audio_extent(&media.audio, end, count(end, sample)?)?;
    // Both boundaries must survive the original movie and both track clocks.
    for scale in [media.movie_timescale, media.video.timescale, media.audio.timescale] {
        count(start,container::Time::new(1,u64::from(scale))?)?;
        count(duration,container::Time::new(1,u64::from(scale))?)?;
    }
    Ok(Window{start_milliseconds:selected.start_milliseconds,duration_milliseconds:selected.duration_milliseconds,
        first_frame:first,frame_count:frames,first_audio_sample:count(start,sample)?,
        audio_sample_count:count(duration,sample)?,duration,frame_period:period})
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Payload {
    pub request:PreviewRequest,pub source:Source,pub tools:Vec<planning::Tool>,
    pub backend:backend::Plan,pub geometry:geometry::Plan,pub window:Window,
    pub encoder_argv:Vec<String>,pub projected_host_payload_bytes:u64,pub projected_scratch_bytes:u64,
    pub video_policy:String,pub audio_policy:String,pub timeline_policy:String,
    pub visual_reference_comparison:bool,pub native_qualified:bool,pub source_mutation:bool,
    pub replacement_authority:bool,pub upload_authority:bool,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Plan {pub schema:String,pub plan_digest:EvidenceDigest,pub payload:Payload}
fn assemble(request:&PreviewRequest,source:Source,tools:Vec<planning::Tool>)->Result<Plan> {
    request.validate()?;
    ensure!(request.geometry.source.width==u32::from(source.media.video.width)
        && request.geometry.source.height==u32::from(source.media.video.height),
        "geometry declaration differs from independently observed MP4 source");
    let admission=request.configuration.admission()?;
    let existing=planning::assemble(&admission,source.clone(),tools.clone())?;
    planning::retained(&existing)?;
    let geometry=geometry::resolve(&request.geometry)?;
    let window=window(&request.window,&source.media)?;
    let settings=WorkerSettings{geometry:geometry.clone(),window:window.clone(),audio_bitrate_bps:request.audio.bitrate_bps};
    let args=encoder_argv(&source.media,&request.configuration.control,&settings)?;
    let payload=Payload{request:request.clone(),source,tools,backend:backend::resolve(&request.backend)?,geometry,
        window,encoder_argv:args,projected_host_payload_bytes:existing.payload.projected_host_payload_bytes,
        projected_scratch_bytes:existing.payload.projected_scratch_bytes,
        video_policy:"explicit_lossy_h264_geometry_preview; creative_review_required".into(),
        audio_policy:"explicit_lossy_AAC_reencode; original_channels_rate_retained; no_PCM_equivalence_claim".into(),
        timeline_policy:"exact_declared_source_window; preview_clock_rebased_to_zero; AAC_raw_tail_retained_explicitly".into(),
        visual_reference_comparison:false,native_qualified:false,source_mutation:false,
        replacement_authority:false,upload_authority:false};
    let plan=Plan{schema:PLAN_SCHEMA.into(),plan_digest:digest(&payload)?,payload};
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewPlan,&plan)?;
    Ok(plan)
}
pub fn plan(request:&PreviewRequest,cancel:impl Fn()->bool)->Result<Plan> {
    plan_at(request,cancel,Instant::now())
}
fn plan_at(request:&PreviewRequest,cancel:impl Fn()->bool,started:Instant)->Result<Plan> {
    let stop=||cancel() || started.elapsed().as_millis()>=u128::from(request.configuration.limits.elapsed_ms);
    ensure!(!stop(),"preview planning cancelled or deadline exhausted");
    request.validate()?;
    ensure!(!stop(),"preview planning cancelled or deadline exhausted");
    let admission=request.configuration.admission()?;
    let legacy=planning::plan(&admission,&stop)?;
    let value=assemble(request,legacy.payload.source,legacy.payload.tools)?;
    ensure!(!stop(),"preview planning cancelled or deadline exhausted");Ok(value)
}
impl Plan {
    pub(crate) fn retained(&self)->Result<()> {
        ensure!(self.schema==PLAN_SCHEMA && self.plan_digest==digest(&self.payload)?
            && self.plan_digest==assemble(&self.payload.request,self.payload.source.clone(),self.payload.tools.clone())?.plan_digest,
            "retained preview plan differs");
        Ok(())
    }
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct WorkerSettings {
    pub geometry:geometry::Plan,pub window:Window,pub audio_bitrate_bps:u32,
}
impl WorkerSettings {
    pub(crate) fn validate(&self,media:&container::Summary)->Result<()> {
        self.geometry.validate()?;
        ensure!(self.geometry.payload.request.source.width==u32::from(media.video.width)
            && self.geometry.payload.request.source.height==u32::from(media.video.height)
            && self.geometry.payload.canvas.width<=4096 && self.geometry.payload.canvas.height<=2160
            && self.window==window(&WindowSelection{start_milliseconds:self.window.start_milliseconds,
                duration_milliseconds:self.window.duration_milliseconds},media)?
            && (64_000..=512_000).contains(&self.audio_bitrate_bps),"preview worker subject differs");
        Ok(())
    }
}
fn seconds(milliseconds:u64)->String {format!("{}.{:03}",milliseconds/1000,milliseconds%1000)}
pub(crate) fn encoder_argv(media:&container::Summary,control:&RateControl,settings:&WorkerSettings)->Result<Vec<String>> {
    settings.validate(media)?;
    let RateControl::Quality{crf,preset}=control else {anyhow::bail!("preview requires one-pass quality");};
    ensure!((1..=51).contains(crf),"bounded preview CRF required");
    let duration=seconds(settings.window.duration_milliseconds);
    let mut args=["-hide_banner","-nostdin","-loglevel","error","-xerror","-err_detect","explode",
        "-accurate_seek","-ss"].into_iter().map(str::to_owned).collect::<Vec<_>>();
    args.extend([seconds(settings.window.start_milliseconds),"-i".into(),planning::INPUT_FILE.into(),
        "-map".into(),"0:v:0".into(),"-map".into(),"0:a:0".into(),
        "-vf".into(),format!("{},trim=end_frame={},setpts=PTS-STARTPTS",settings.geometry.payload.ffmpeg_filter,settings.window.frame_count),
        "-af".into(),format!("atrim=start=0:duration={duration},asetpts=PTS-STARTPTS"),
        "-c:v".into(),"libx264".into(),"-preset".into(),preset.argument().into(),"-crf".into(),crf.to_string(),
        "-pix_fmt".into(),"+yuv420p".into(),"-fps_mode:v".into(),"passthrough".into(),
        "-enc_time_base:v".into(),format!("1/{}",media.video.timescale),
        "-c:a".into(),"aac".into(),"-b:a".into(),settings.audio_bitrate_bps.to_string(),
        "-ar".into(),media.audio.sample_rate.to_string(),"-ac".into(),media.audio.channels.to_string(),
        "-t".into(),duration,"-frames:v".into(),settings.window.frame_count.to_string()]);
    args.extend(["-map_metadata","0","-map_metadata:s:v:0","0:s:v:0","-map_metadata:s:a:0","0:s:a:0",
        "-map_chapters","-1","-color_range","tv","-colorspace","bt709","-color_trc","bt709","-color_primaries","bt709",
        "-avoid_negative_ts","disabled","-use_editlist","1","-movflags","+faststart","-video_track_timescale"]
        .into_iter().map(str::to_owned));
    args.extend([media.video.timescale.to_string(),"-movie_timescale".into(),media.movie_timescale.to_string(),
        "-n".into(),planning::OUTPUT_FILE.into()]);
    Ok(args)
}
pub fn run(request:&PreviewRequest,cancel:impl Fn()->bool)->Result<Pin> {
    run_at(request,cancel,Instant::now())
}
fn run_at(request:&PreviewRequest,cancel:impl Fn()->bool,started:Instant)->Result<Pin> {
    let stop=||cancel() || started.elapsed().as_millis()>=u128::from(request.configuration.limits.elapsed_ms);
    let prepared=plan_at(request,&stop,started)?;
    let admission=request.configuration.admission()?;
    let mut session=runtime::Session::new_at(&admission,&stop,started)?;
    ensure!(digest(&session.plan.payload.source)?==digest(&prepared.payload.source)?
        && session.plan.payload.tools==prepared.payload.tools,"preview source/tools changed after planning");
    ensure!(request.backend.provider.host_os==std::env::consts::OS
        && request.backend.provider.host_architecture==std::env::consts::ARCH,
        "preview backend host declaration differs from actual host");
    let version=session.invocations.first().and_then(|v|v.version_text.as_ref()).context("actual FFmpeg version capture absent")?;
    ensure!(hash(version.as_bytes())==request.backend.provider.build_digest,
        "actual FFmpeg build capture differs from declared backend subject");
    let (attempt,directory)=runtime::fresh_directory(&request.configuration.private_workdir,"media-preview")?;
    runtime::write_member(&directory,"intent.json",&serde_json::to_vec(&prepared)?)?;
    let result=(||->Result<Pin> {
        let input=session.source_bytes()?;
        let media=prepared.payload.source.media.clone();
        let source_probe=session.call(worker::Operation::Probe,&input,&media)?;
        runtime::require_probe(&source_probe,&media)?;
        let settings=WorkerSettings{geometry:prepared.payload.geometry.clone(),window:prepared.payload.window.clone(),
            audio_bitrate_bps:request.audio.bitrate_bps};
        let candidate=session.call_preview(&input,&media,&settings)?;
        runtime::write_member(&directory,"candidate.mp4",&candidate)?;
        let guard=||session.check();
        let file=BoundedFileObservation::open_mp4(&attempt.join("candidate.mp4"),
            request.configuration.limits.candidate_bytes,&guard)?;
        let actual=container::observe(&file,&guard)?.summary;
        validation::compare(&prepared,&actual)?;
        let candidate_probe=session.call(worker::Operation::Probe,&candidate,&actual)?;
        runtime::require_probe(&candidate_probe,&actual)?;
        let video=session.call(worker::Operation::DecodeVideo,&candidate,&actual)?;
        let audio=session.call(worker::Operation::DecodeAudio,&candidate,&actual)?;
        let evidence=validation::evidence(prepared,actual,&candidate,source_probe,candidate_probe,video,audio,session.invocations.clone())?;
        file.verify_current_guarded(&||session.check())?;
        session.recheck()?;
        validation::publish(&attempt,&directory,&candidate,&evidence,&stop,||session.recheck())
    })();
    result.with_context(||format!("preview refused; retain private attempt {}",attempt.display()))
}
