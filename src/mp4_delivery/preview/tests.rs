use super::*;
use crate::mp4_delivery::container::{Summary,Time,TrackSummary};
use std::collections::BTreeMap;
fn pin()->EvidenceDigest {hash(b"synthetic-pin")}
fn time(n:i128,d:u64)->Time {Time::new(n,d).unwrap()}
fn media()->Summary {
    let video=TrackSummary{kind:"video_h264".into(),timescale:30_000,sample_count:27_000,
        width:1280,height:720,channels:0,sample_rate:0,codec_configuration:vec![1],
        payload_bytes:500_000,payload_digest:pin(),presentation_digest:pin(),
        frame_period:Some(time(1,30)),presentation_start:time(0,1),presentation_end:time(900,1),
        edit_start:time(0,1),edit_duration:time(900,1),auxiliary:BTreeMap::new()};
    let audio=TrackSummary{kind:"audio_aac_lc".into(),timescale:48_000,sample_count:42_188,
        width:0,height:0,channels:2,sample_rate:48_000,codec_configuration:vec![1],
        payload_bytes:400_000,payload_digest:pin(),presentation_digest:pin(),
        frame_period:None,presentation_start:time(0,1),presentation_end:time(900,1),
        edit_start:time(0,1),edit_duration:time(900,1),auxiliary:BTreeMap::new()};
    Summary{schema:"optiflow.mp4-container-observation.v1".into(),movie_timescale:1000,
        video,audio,metadata:BTreeMap::new(),qualification:"synthetic declaration, not native".into()}
}
fn launcher(name:&str)->PinnedLauncher {PinnedLauncher{path:format!("/synthetic/{name}").into(),digest:pin()}}
fn request()->PreviewRequest {
    let geometry:geometry::Request=serde_json::from_str(include_str!("../../../examples/media/geometry-request.json")).unwrap();
    let backend=backend::Request{schema:backend::REQUEST_SCHEMA.into(),
        provider:backend::Provider{content_digest:pin(),build_digest:pin(),version:"8.0.1".into(),
            host_os:"linux".into(),host_architecture:"x86_64".into()},
        requested:backend::Profile{backend:backend::Backend::Software,container:backend::ContainerPath::DirectMp4,
            pixel_format:backend::PixelFormat::Yuv420p,width:576,height:1024,width_alignment:16,height_alignment:16},
        software_fallback:None,evidence:vec![]};
    PreviewRequest{schema:REQUEST_SCHEMA.into(),configuration:Configuration{
        source:"/synthetic/input.mp4".into(),ffmpeg:launcher("ffmpeg"),ffprobe:launcher("ffprobe"),
        sandbox:LinuxVideoSandbox{schema:planning::SANDBOX_SCHEMA.into(),systemd_run:launcher("systemd-run"),
            systemctl:launcher("systemctl"),helper:launcher("optiflow"),user_bus:"/synthetic/bus".into(),
            provider_subtree_memory_bytes:2_147_483_648,provider_scratch_bytes:1_073_741_824,minimum_free_bytes:0},
        private_workdir:"/synthetic/work".into(),artifact_root:"/synthetic/artifacts".into(),
        control:RateControl::Quality{crf:18,preset:Preset::Medium},
        limits:Limits{input_bytes:1_048_576,candidate_bytes:16_777_216,elapsed_ms:60_000,
            memory_admission_bytes:8_589_934_592,working_bytes:1_073_741_824,minimum_free_bytes:0}},
        backend,geometry,window:WindowSelection{start_milliseconds:300_000,duration_milliseconds:10_000},
        audio:AudioSelection{kind:"reencode_aac".into(),bitrate_bps:192_000}}
}
fn snapshot(bytes:u64,mode:u32)->FileSnapshot {
    FileSnapshot{device_id:1,inode:2,mode,owner_uid:0,group_gid:0,link_count:1,logical_bytes:bytes,
        modified_unix_ns:0,changed_unix_ns:0}
}
pub(super) fn prepared()->Plan {
    let r=request();let a=r.configuration.admission().unwrap();
    let tools=[("ffmpeg",&a.ffmpeg),("ffprobe",&a.ffprobe),("systemd_run",&a.sandbox.systemd_run),
        ("systemctl",&a.sandbox.systemctl),("worker",&a.sandbox.helper)].into_iter().map(|(name,p)|planning::Tool{
            name:name.into(),path:p.path.clone(),content_digest:p.digest.clone(),snapshot:snapshot(4096,0o100755)}).collect();
    assemble(&r,Source{path:r.configuration.source.clone(),snapshot:snapshot(1_048_576,0o100600),
        content_digest:pin(),media:media()},tools).unwrap()
}
#[test]
fn exact_window_binds_frames_audio_samples_and_original_offset() {
    let w=window(&request().window,&media()).unwrap();
    assert_eq!((w.first_frame,w.frame_count),(9000,300));
    assert_eq!((w.first_audio_sample,w.audio_sample_count),(14_400_000,480_000));
    assert_eq!(w.duration,time(10,1));
}
#[test]
fn fractional_frame_overlong_outside_or_nonzero_origin_windows_refuse() {
    for selected in [
        WindowSelection{start_milliseconds:1,duration_milliseconds:10_000},
        WindowSelection{start_milliseconds:0,duration_milliseconds:333},
        WindowSelection{start_milliseconds:0,duration_milliseconds:30_001},
        WindowSelection{start_milliseconds:899_000,duration_milliseconds:10_000},
    ] {assert!(window(&selected,&media()).is_err());}
    let mut m=media();m.audio.edit_start=time(1,1000);assert!(window(&request().window,&m).is_err());
}
#[test]
fn preview_argv_is_fixed_seek_and_explicit_lossy_audio_not_an_optimization_recipe() {
    let p=prepared();let a=&p.payload.encoder_argv;
    assert!(a.windows(2).any(|v|v==["-ss","300.000"]));
    assert!(a.windows(2).any(|v|v==["-t","10.000"]));
    assert!(a.windows(2).any(|v|v==["-c:a","aac"]));
    assert!(a.windows(2).any(|v|v==["-frames:v","300"]));
    assert!(a.iter().any(|v|v.contains("crop=404:720:438:0")));
    assert!(!a.iter().any(|v|v=="-shortest" || v=="-y"));
    assert!(!p.payload.source_mutation && !p.payload.native_qualified && !p.payload.visual_reference_comparison);
}
#[test]
fn geometry_and_provider_declarations_must_join_actual_plan_subject() {
    let p=prepared();p.retained().unwrap();
    let mut changed=p.clone();changed.payload.geometry.payload.crop.x+=2;assert!(changed.retained().is_err());
    let mut r=request();r.geometry.source.width=1920;
    assert!(assemble(&r,p.payload.source.clone(),p.payload.tools.clone()).is_err());
    r=request();r.backend.provider.content_digest=hash(b"other tool");assert!(r.validate().is_err());
}
#[test]
fn zero_frame_wrong_geometry_audio_rate_and_logical_tail_cannot_pass_metadata_checks() {
    let p=prepared();let mut c=media();
    c.video.width=576;c.video.height=1024;c.video.sample_count=300;
    c.video.presentation_end=time(10,1);c.video.edit_duration=time(10,1);
    c.audio.edit_duration=time(10,1);
    validation::compare(&p,&c).unwrap(); // Synthetic structural predicate only, not native acceptance.
    let mut bad=c.clone();bad.video.sample_count=0;assert!(validation::compare(&p,&bad).is_err());
    let mut bad=c.clone();bad.video.width=720;assert!(validation::compare(&p,&bad).is_err());
    let mut bad=c.clone();bad.audio.sample_rate=44_100;assert!(validation::compare(&p,&bad).is_err());
    let mut bad=c;bad.audio.edit_duration=time(11,1);assert!(validation::compare(&p,&bad).is_err());
}
#[test]
fn audio_copy_target_size_and_unknown_request_options_are_not_implicitly_admitted() {
    let mut r=request();r.audio.kind="copy".into();assert!(r.validate().is_err());
    r=request();r.configuration.control=RateControl::TargetSize{maximum_bytes:8_388_608,mux_reserve_bytes:1_048_576,preset:Preset::Medium};
    assert!(r.validate().is_err());
    let raw=serde_json::to_vec(&request()).unwrap();
    assert!(PreviewRequest::from_json_slice(&raw).is_ok());
    let mut value=serde_json::from_slice::<serde_json::Value>(&raw).unwrap();value["command"]="sh".into();
    assert!(PreviewRequest::from_json_slice(&serde_json::to_vec(&value).unwrap()).is_err());
}
#[test]
fn legacy_encode_recipe_retains_full_media_audio_copy_and_no_window_filter() {
    let p=prepared();let r=p.payload.request.configuration.admission().unwrap();
    let legacy=planning::assemble(&r,p.payload.source.clone(),p.payload.tools.clone()).unwrap();
    for args in legacy.payload.encoder_argv {
        assert!(args.windows(2).any(|v|v==["-c:a","copy"]));
        for option in ["-ss","-vf","-af","-t","-frames:v"] {assert!(!args.iter().any(|v|v==option));}
    }
}
#[test]
fn private_preview_worker_receipt_cannot_masquerade_as_legacy_encode() {
    let p=prepared();let r=p.payload.request.configuration.admission().unwrap();
    let old=planning::assemble(&r,p.payload.source.clone(),p.payload.tools.clone()).unwrap();
    let base=worker::Job{schema:"optiflow.mp4-worker-job.v1".into(),operation:worker::Operation::Encode,
        input_digest:p.payload.source.content_digest.clone(),input_bytes:p.payload.source.snapshot.logical_bytes,
        ffmpeg:r.ffmpeg.clone(),ffprobe:r.ffprobe.clone(),media:p.payload.source.media.clone(),control:r.control.clone(),
        allocation:old.payload.allocation,elapsed_ms:60_000,provider_memory_bytes:r.sandbox.provider_subtree_memory_bytes,
        scratch_bytes:r.sandbox.provider_scratch_bytes};
    let job=worker::PreviewJob{schema:"optiflow.mp4-preview-worker-job.v1".into(),admission:base.clone(),
        settings:WorkerSettings{geometry:p.payload.geometry.clone(),window:p.payload.window.clone(),audio_bitrate_bps:192_000}};
    let payload=b"synthetic transport only".to_vec();
    let report=worker::Report{schema:"optiflow.mp4-worker-report.v1".into(),job_digest:digest(&job).unwrap(),
        output_digest:hash(&payload),output_bytes:payload.len() as u64,children:vec![worker::Child{
            tool:r.ffmpeg.path.to_string_lossy().into(),argv:job.arguments().unwrap(),stdout_digest:hash(&[]),
            stdout_bytes:0,stderr_bytes:0,exit_code:0,elapsed_ms:1}],pass_log_digests:BTreeMap::new(),
        runtime_qualified:false,source_mutation:false};
    let header=serde_json::to_vec(&report).unwrap();let mut packet=worker::MAGIC.to_vec();
    packet.extend_from_slice(&(header.len() as u32).to_be_bytes());packet.extend_from_slice(&header);packet.extend_from_slice(&payload);
    assert!(worker::unpack_preview(packet.clone(),&job).is_ok());
    assert!(worker::unpack(packet.clone(),&base).is_err());
    let mut changed=job;changed.settings.window.frame_count+=1;
    assert!(worker::unpack_preview(packet,&changed).is_err());
}
#[test]
fn receipt_inspection_requires_independent_pin_before_file_access() {
    let root=tempfile::tempdir().unwrap();
    let pin=validation::Pin{directory:root.path().join("not-created"),receipt_digest:EvidenceDigest{
        algorithm:"unknown".into(),value:"not-a-pin".into()}};
    assert!(validation::inspect(&pin).is_err());
    assert!(!pin.directory.exists());
}

#[test]
fn retained_preview_cancellation_precedes_any_artifact_access() {
    let root=tempfile::tempdir().unwrap();
    let selected=Pin{directory:root.path().join("not-created"),receipt_digest:pin()};
    let error=inspect_with_cancel(&selected,||true).unwrap_err();
    assert!(error.to_string().contains("preview inspection cancelled"));
    assert!(!selected.directory.exists());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),0);
}

#[test]
fn preview_planning_and_execution_cancel_before_missing_inputs_are_opened(){
    let root=tempfile::tempdir().unwrap();
    let mut selected=request();
    selected.configuration.source=root.path().join("missing-source.mp4");
    for error in [plan(&selected,||true).unwrap_err(),run(&selected,||true).unwrap_err()]{
        assert!(error.to_string().contains("cancelled or deadline exhausted"));
    }
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),0);
}
#[test]
fn preview_planning_and_execution_refuse_an_already_exhausted_shared_deadline(){
    let root=tempfile::tempdir().unwrap();
    let mut selected=request();
    selected.configuration.source=root.path().join("missing-source.mp4");
    selected.configuration.limits.elapsed_ms=1;
    let started=std::time::Instant::now().checked_sub(std::time::Duration::from_millis(2)).unwrap();
    for error in [plan_at(&selected,||false,started).unwrap_err(),run_at(&selected,||false,started).unwrap_err()]{
        assert!(error.to_string().contains("cancelled or deadline exhausted"));
    }
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),0);
}

#[test]
fn retained_candidate_byte_ceiling_is_subject_to_the_frozen_request_limit(){
    let p=prepared();
    let cap=p.payload.request.configuration.limits.candidate_bytes;
    assert_eq!(validation::candidate_read_limit(&p,512).unwrap(),512);
    assert!(validation::candidate_read_limit(&p,0).is_err());
    assert!(validation::candidate_read_limit(&p,cap+1).is_err());
}
#[cfg(unix)]
#[test]
fn retained_candidate_growth_refuses_at_the_declared_bound_before_container_parsing(){
    // Byte-observer control only: these generated bytes are not native MP4 evidence.
    let root=tempfile::tempdir().unwrap();
    let path=root.path().canonicalize().unwrap().join("candidate.mp4");
    let p=prepared();let maximum=validation::candidate_read_limit(&p,512).unwrap();
    std::fs::write(&path,vec![7;512]).unwrap();
    let file=BoundedFileObservation::open_mp4(&path,maximum,&||Ok(())).unwrap();
    assert_eq!(file.snapshot().logical_bytes,512);
    std::fs::write(&path,vec![7;513]).unwrap();
    assert!(BoundedFileObservation::open_mp4(&path,maximum,&||Ok(())).is_err());
    assert_eq!(std::fs::read(&path).unwrap().len(),513);
}

#[test]
fn source_edit_cannot_claim_missing_samples_in_the_five_minute_case() {
    let selected = request().window;
    let mut source = media();
    // Exactly one sample short of the exclusive 310s boundary.
    source.audio.presentation_end = time(14_879_999, 48_000);
    assert!(window(&selected, &source).is_err());
    source.audio.presentation_start = time(-1024, 48_000);
    source.audio.presentation_end = time(310, 1);
    assert!(window(&selected, &source).is_ok());
    source.audio.sample_count = 14_531; // at most 14,879,744 samples
    assert!(window(&selected, &source).is_err());

    let mut source = media();
    source.video.presentation_end = time(9_299, 30);
    assert!(window(&selected, &source).is_err());
    source.video.presentation_end = time(310, 1);
    assert!(window(&selected, &source).is_ok());
}

#[test]
fn missing_audio_origin_and_inexact_track_ticks_refuse_before_encoding() {
    let mut source = media();
    let selected = WindowSelection { start_milliseconds: 0, duration_milliseconds: 100 };
    source.audio.presentation_start = time(1, 48_000);
    assert!(window(&selected, &source).is_err());
    source.audio.presentation_start = time(0, 1);
    source.audio.timescale = 1001;
    assert!(window(&selected, &source).is_err());
    source.audio.timescale = 48_000;
    assert_eq!(window(&selected, &source).unwrap().audio_sample_count, 4_800);
}

#[test]
fn candidate_extent_is_checked_on_the_rebased_clock_with_aac_priming() {
    let plan = prepared();
    let mut candidate = media();
    candidate.video.width = 576;
    candidate.video.height = 1024;
    candidate.video.sample_count = 300;
    candidate.video.edit_duration = time(10, 1);
    candidate.video.presentation_end = time(10, 1);
    candidate.audio.edit_duration = time(10, 1);
    candidate.audio.presentation_start = time(-1024, 48_000);
    candidate.audio.presentation_end = time(10, 1);
    candidate.audio.sample_count = 470;
    validation::compare(&plan, &candidate).unwrap();
    candidate.audio.presentation_end = time(479_999, 48_000);
    assert!(validation::compare(&plan, &candidate).is_err());
    candidate.audio.presentation_end = time(10, 1);
    candidate.audio.sample_count = 469; // fits only if the priming packet is ignored
    assert!(validation::compare(&plan, &candidate).is_err());
    candidate.audio.sample_count = 468;
    assert!(validation::compare(&plan, &candidate).is_err());
}
