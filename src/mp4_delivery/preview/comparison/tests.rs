//! Authored synthetic controls, NOT RUN. No real media/provider/host evidence.
use super::*;
use container::Time;
fn time(n:i128,d:u64)->Time{Time::new(n,d).unwrap()}
fn fixture()->Plan{
    let old=super::super::tests::prepared();
    let request=Request{schema:REQUEST_SCHEMA.into(),
        preview:super::super::Pin{directory:"/synthetic/retained-preview".into(),receipt_digest:hash(b"synthetic receipt")},
        output_root:"/synthetic/comparisons".into(),
        worker:PinnedLauncher{path:"/synthetic/comparison-worker".into(),digest:hash(b"synthetic comparison worker")},
        frame_ordinals:vec![0,149,299],maximum_elapsed_milliseconds:60_000,
        maximum_output_bytes:134_217_728,maximum_working_bytes:1_073_741_824,
        memory_admission_bytes:8_589_934_592};
    let mut tools=old.payload.tools.clone();
    let worker=tools.iter_mut().find(|t|t.name=="worker").unwrap();
    worker.path=request.worker.path.clone();worker.content_digest=request.worker.digest.clone();
    let native=planning::assemble(&admission(&request,&old).unwrap(),old.payload.source.clone(),tools).unwrap();
    let mut media=old.payload.source.media.clone();let w=&old.payload.window;
    let clocks=(0..w.frame_count).map(|n|(time(i128::from(n),30),time(1,30))).collect::<Vec<_>>();
    media.video.width=576;media.video.height=1024;media.video.sample_count=w.frame_count as u32;
    media.video.presentation_start=time(0,1);media.video.presentation_end=w.duration;
    media.video.edit_start=time(0,1);media.video.edit_duration=w.duration;
    media.video.presentation_digest=digest(&clocks).unwrap();
    media.audio.edit_start=time(0,1);media.audio.edit_duration=w.duration;
    media.audio.presentation_start=time(0,1);media.audio.presentation_end=w.duration;
    let mut snapshot=old.payload.source.snapshot.clone();snapshot.logical_bytes=524_288;
    let candidate=Source{path:request.preview.directory.join("candidate.mp4"),snapshot,
        content_digest:hash(b"synthetic candidate declaration"),media};
    assemble(&request,old,candidate,native).unwrap()
}
fn trace(p:&Plan,changed:Option<usize>,original_clock:bool)->Vec<u8>{
    let mut text=String::from("#hash: SHA256\n#tb 0: 1/30000\n#media_type 0: video\n#codec_id 0: rawvideo\n");
    let width=u64::from(p.payload.candidate.media.video.width);
    let height=u64::from(p.payload.candidate.media.video.height);
    for n in 0..p.payload.preview.payload.window.frame_count as usize{
        let sha=if changed==Some(n){"b".repeat(64)}else{"a".repeat(64)};
        let pts=(n+if original_clock{p.payload.preview.payload.window.first_frame as usize}else{0})*1000;
        text.push_str(&format!("0, {pts}, {pts}, 1000, {}, {sha}\n",width*height*3/2));
    }text.into_bytes()
}
#[test]
fn complete_source_candidate_pairing_retains_original_ordinals_without_quality_approval(){
    let p=fixture();let a=trace(&p,None,true);let b=trace(&p,Some(149),false);
    let reference_track=frames::reference_track(&p.payload.preview.payload.window,&p.payload.candidate.media.video).unwrap();
    let(_,ar)=complete::trace_rows(&a,&reference_track).unwrap();
    let(_,br)=complete::trace_rows(&b,&p.payload.candidate.media.video).unwrap();
    let pairs=frames::pair(&p.payload.preview.payload.window,&ar,&br).unwrap();
    assert_eq!(pairs.len(),300);
    assert_eq!(pairs.iter().filter(|v|v.decoded_frame_hashes_equal).count(),299);
    assert_eq!(pairs[149].original_ordinal,9149);
    assert_eq!(pairs[149].preview_start,time(149,30));
    assert_eq!(pairs[149].original_start,time(9149,30));
    assert!(!p.payload.native_qualified&&!p.payload.replacement_authority&&!p.payload.upload_authority);
}
#[test]
fn incomplete_shifted_or_wrong_raster_traces_refuse(){
    let p=fixture();let good=trace(&p,None,false);let raw=String::from_utf8(good.clone()).unwrap();
    let short=raw.lines().take(303).collect::<Vec<_>>().join("\n");
    assert!(complete::trace_rows(short.as_bytes(),&p.payload.candidate.media.video).is_err());
    let shifted=raw.replace("0, 149000, 149000,","0, 149001, 149001,");
    assert!(complete::trace_rows(shifted.as_bytes(),&p.payload.candidate.media.video).is_err());
    let wrong=raw.replace("884736","884734");
    assert!(complete::trace_rows(wrong.as_bytes(),&p.payload.candidate.media.video).is_err());
    let(_,mut rows)=complete::trace_rows(&good,&p.payload.candidate.media.video).unwrap();
    rows[149].0=time(149001,30000);
    let reference_track=frames::reference_track(&p.payload.preview.payload.window,&p.payload.candidate.media.video).unwrap();
    let(_,reference)=complete::trace_rows(&trace(&p,None,true),&reference_track).unwrap();
    assert!(frames::pair(&p.payload.preview.payload.window,&reference,&rows).is_err());
    // A zero-rebased source trace cannot stand for the actual original clock.
    assert!(complete::trace_rows(&good,&reference_track).is_err());
}
#[test]
fn independent_output_time_memory_working_and_frame_selection_limits_are_bound(){
    let p=fixture();p.retained().unwrap();
    for mutate in 0..5{
        let mut bad=p.clone();
        match mutate{
            0=>bad.payload.request.frame_ordinals=vec![0,0],
            1=>bad.payload.request.frame_ordinals=vec![300],
            2=>bad.payload.request.maximum_output_bytes=1,
            3=>bad.payload.request.maximum_working_bytes=1,
            _=>bad.payload.request.memory_admission_bytes=134_217_728,
        }
        bad.plan_digest=digest(&bad.payload).unwrap();
        assert!(bad.retained().is_err());
    }
    let mut bad=p.clone();bad.payload.request.worker.digest=hash(b"changed helper");
    bad.plan_digest=digest(&bad.payload).unwrap();assert!(bad.retained().is_err());
    let mut bad=p;bad.payload.preview.payload.geometry.payload.canvas.width+=2;
    bad.plan_digest=digest(&bad.payload).unwrap();assert!(bad.retained().is_err());
}
#[test]
fn closed_requests_reject_command_injection_aliases_and_cancel_before_any_probe(){
    let r=fixture().payload.request;
    let wire=serde_json::to_value(&r).unwrap();
    Request::from_json_slice(&serde_json::to_vec(&wire).unwrap()).unwrap();
    for key in ["filter","encoder","network","fallback","replace","publish"]{
        let mut bad=wire.clone();bad[key]=serde_json::json!("unsupported");
        assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    }
    let mut bad=wire;bad["worker"]=serde_json::json!(["/synthetic/worker",hash(b"pin")]);
    assert!(Request::from_json_slice(&serde_json::to_vec(&bad).unwrap()).is_err());
    assert!(plan(&r,||true).is_err());
}
#[test]
fn reference_and_candidate_renderers_have_fixed_distinct_inputs_and_bounded_output(){
    let p=fixture();let s=settings_for_test(&p);
    let base=worker::Job{schema:"optiflow.mp4-worker-job.v1".into(),
        operation:worker::Operation::DecodeVideo,input_digest:p.payload.preview.payload.source.content_digest.clone(),
        input_bytes:p.payload.preview.payload.source.snapshot.logical_bytes,
        ffmpeg:p.payload.native.payload.request.ffmpeg.clone(),ffprobe:p.payload.native.payload.request.ffprobe.clone(),
        media:p.payload.preview.payload.source.media.clone(),control:p.payload.native.payload.request.control.clone(),
        allocation:p.payload.native.payload.allocation.clone(),elapsed_ms:60_000,
        provider_memory_bytes:p.payload.native.payload.request.sandbox.provider_subtree_memory_bytes,
        scratch_bytes:p.payload.native.payload.request.sandbox.provider_scratch_bytes};
    let mut job=worker::ComparisonJob{schema:"optiflow.mp4-preview-comparison-worker.v1".into(),
        admission:base,settings:s,input_role:worker::ComparisonInput::OriginalSource,
        output:worker::ComparisonOutput::FrameHash};
    let args=job.arguments().unwrap();
    assert!(args.windows(2).any(|a|a==["-ss","300.000"]));
    assert!(args.windows(2).any(|a|a==["-frames:v","300"]));
    for flag in ["-c:a","-ar","-ac","-shortest","-start_at_zero"]{assert!(!args.iter().any(|v|v==flag));}
    job.input_role=worker::ComparisonInput::PreviewCandidate;
    job.admission.input_digest=p.payload.candidate.content_digest.clone();
    job.admission.input_bytes=p.payload.candidate.snapshot.logical_bytes;
    job.admission.media=p.payload.candidate.media.clone();
    assert!(job.validate().is_err());
    job.output=worker::ComparisonOutput::Png{ordinal:149};
    let args=job.arguments().unwrap();
    assert!(!args.iter().any(|v|v=="-ss"));
    assert!(args.windows(2).any(|a|a==["-frames:v","1"]));
    assert!(args.iter().any(|v|v.contains("select=eq(n\\,149)")));
    assert_eq!(job.output_limit().unwrap(),2_424_832);
    job.output=worker::ComparisonOutput::Png{ordinal:300};assert!(job.validate().is_err());
}
fn settings_for_test(p:&Plan)->WorkerSettings{
    WorkerSettings{geometry:p.payload.preview.payload.geometry.clone(),window:p.payload.preview.payload.window.clone(),
        audio_bitrate_bps:p.payload.preview.payload.request.audio.bitrate_bps}
}
fn png_bytes(width:u32,height:u32)->Vec<u8>{
    let mut bytes=Vec::new();
    {
        let mut encoder=png::Encoder::new(&mut bytes,width,height);
        encoder.set_color(png::ColorType::Rgb);encoder.set_depth(png::BitDepth::Eight);
        let mut writer=encoder.write_header().unwrap();
        writer.write_image_data(&vec![64;(width*height*3) as usize]).unwrap();
    }bytes
}
#[test]
fn png_review_requires_actual_complete_pixels_checksum_and_exact_geometry(){
    let p=fixture();let bytes=png_bytes(576,1024);
    let observed=frames::png("reference-0000.png","reference",0,&bytes,&p).unwrap();
    assert!(observed.png.complete_decode);assert_eq!(observed.png.decoded_bytes,1_769_472);
    assert!(frames::png("reference-0000.png","reference",0,&png_bytes(574,1024),&p).is_err());
    assert!(frames::png("reference-0000.png","reference",0,&bytes[..bytes.len()-8],&p).is_err());
    let mut bad=bytes;let index=bad.len()/2;bad[index]^=1;
    assert!(frames::png("reference-0000.png","reference",0,&bad,&p).is_err());
}
#[test]
fn typed_contract_views_and_all_bundled_references_remain_closed_and_local(){
    let p=fixture();
    crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonPlan,&p).unwrap();
    let mut bad=serde_json::to_value(&p).unwrap();bad["payload"]["native_qualified"]=serde_json::json!(true);
    assert!(crate::contracts::validate(crate::contracts::Contract::MediaPreviewComparisonPlan,&bad).is_err());
    let schema:serde_json::Value=serde_json::from_str(include_str!(
        "../../../../schemas/media-preview-comparison-v1.schema.json")).unwrap();
    fn walk(v:&serde_json::Value,root:&serde_json::Value){
        if let Some(r)=v.get("$ref").and_then(serde_json::Value::as_str){
            assert!(r.starts_with("#/"));assert!(root.pointer(&r[1..]).is_some(),"{r}");
        }
        match v{serde_json::Value::Object(o)=>for x in o.values(){walk(x,root);},
            serde_json::Value::Array(a)=>for x in a{walk(x,root);},_=>{}}
    }walk(&schema,&schema);
}

#[test]
fn review_html_is_private_static_and_bound_to_numeric_selected_frames(){
    let p=fixture();
    let reference_track=frames::reference_track(&p.payload.preview.payload.window,&p.payload.candidate.media.video).unwrap();
    let(_,a)=complete::trace_rows(&trace(&p,None,true),&reference_track).unwrap();
    let(_,b)=complete::trace_rows(&trace(&p,Some(149),false),&p.payload.candidate.media.video).unwrap();
    let pairs=frames::pair(&p.payload.preview.payload.window,&a,&b).unwrap();
    let html=String::from_utf8(frames::review_html(&p,&pairs).unwrap()).unwrap();
    for expected in ["reference-0000.png","candidate-0299.png","original frame 9149","Visual review needed"]{
        assert!(html.contains(expected),"{expected}");
    }
    for forbidden in ["<script","http://","https://","file://","/synthetic/"]{
        assert!(!html.contains(forbidden),"{forbidden}");
    }
    assert!(html.len()<=HTML_BYTES);
}
#[test]
fn missing_comparison_receipt_cannot_adopt_a_partial_directory(){
    let root=tempfile::tempdir().unwrap();
    let pin=Pin{schema:"optiflow.media-preview-comparison-pin.v1".into(),
        directory:root.path().canonicalize().unwrap(),receipt_digest:hash(b"no receipt")};
    std::fs::write(root.path().join("intent.json"),b"{}").unwrap();
    assert!(inspect(&pin).is_err());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),1);
}
#[test]
fn worker_protocol_refuses_swapped_argv_even_with_matching_payload_and_job_digest(){
    let p=fixture();let a=&p.payload.native.payload.request;
    let job=worker::ComparisonJob{schema:"optiflow.mp4-preview-comparison-worker.v1".into(),
        admission:worker::Job{schema:"optiflow.mp4-worker-job.v1".into(),operation:worker::Operation::DecodeVideo,
            input_digest:p.payload.preview.payload.source.content_digest.clone(),
            input_bytes:p.payload.preview.payload.source.snapshot.logical_bytes,ffmpeg:a.ffmpeg.clone(),ffprobe:a.ffprobe.clone(),
            media:p.payload.preview.payload.source.media.clone(),control:a.control.clone(),allocation:p.payload.native.payload.allocation.clone(),
            elapsed_ms:60_000,provider_memory_bytes:a.sandbox.provider_subtree_memory_bytes,scratch_bytes:a.sandbox.provider_scratch_bytes},
        settings:settings_for_test(&p),input_role:worker::ComparisonInput::OriginalSource,output:worker::ComparisonOutput::FrameHash};
    let data=b"synthetic protocol payload; not a decoded media trace";
    let mut report=worker::Report{schema:"optiflow.mp4-worker-report.v1".into(),job_digest:digest(&job).unwrap(),
        output_digest:hash(data),output_bytes:data.len() as u64,
        children:vec![worker::Child{tool:a.ffmpeg.path.to_string_lossy().into(),argv:job.arguments().unwrap(),
            stdout_digest:hash(data),stdout_bytes:data.len() as u64,stderr_bytes:0,exit_code:0,elapsed_ms:1}],
        pass_log_digests:Default::default(),runtime_qualified:false,source_mutation:false};
    fn pack(report:&worker::Report,data:&[u8])->Vec<u8>{
        let header=serde_json::to_vec(report).unwrap();
        let mut result=worker::MAGIC.to_vec();result.extend_from_slice(&(header.len() as u32).to_be_bytes());
        result.extend_from_slice(&header);result.extend_from_slice(data);result
    }
    worker::unpack_comparison(pack(&report,data),&job).unwrap();
    report.children[0].argv.push("-shortest".into());
    assert!(worker::unpack_comparison(pack(&report,data),&job).is_err());
}

#[test]
fn private_member_inventory_stops_at_the_expected_bound_and_obeys_cancellation(){
    let root=tempfile::tempdir().unwrap();std::fs::write(root.path().join("one"),b"x").unwrap();
    runtime::require_member_names(root.path(),&["one".into()],||Ok(())).unwrap();
    std::fs::write(root.path().join("extra"),b"x").unwrap();
    assert!(runtime::require_member_names(root.path(),&["one".into()],||Ok(())).is_err());
    assert!(runtime::require_member_names(root.path(),&["one".into(),"one".into()],||Ok(())).is_err());
    assert!(runtime::require_member_names(root.path(),&["one".into(),"extra".into()],||anyhow::bail!("cancelled")).is_err());
}

#[test]
fn upstream_preview_inspection_obeys_cancellation_before_missing_artifact_access(){
    let root=tempfile::tempdir().unwrap();
    let selected=crate::mp4_delivery::preview::Pin{
        directory:root.path().join("not-created"),receipt_digest:hash(b"synthetic selected receipt")};
    let error=retained::preview(&selected,&||true).unwrap_err();
    assert!(error.to_string().contains("inspection cancelled"));
    assert!(!selected.directory.exists());
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),0);
}

#[test]
fn comparison_planning_and_execution_cancel_before_missing_inputs_are_opened(){
    let root=tempfile::tempdir().unwrap();
    let mut selected=fixture().payload.request;
    selected.preview.directory=root.path().join("missing-preview");
    for error in [plan(&selected,||true).unwrap_err(),run(&selected,||true).unwrap_err()]{
        assert!(error.to_string().contains("cancelled or deadline exhausted"));
    }
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),0);
}
#[test]
fn comparison_planning_and_execution_refuse_an_already_exhausted_shared_deadline(){
    let root=tempfile::tempdir().unwrap();
    let mut selected=fixture().payload.request;
    selected.preview.directory=root.path().join("missing-preview");
    selected.maximum_elapsed_milliseconds=1;
    let started=std::time::Instant::now().checked_sub(std::time::Duration::from_millis(2)).unwrap();
    for error in [plan_at(&selected,||false,started).unwrap_err(),run_at(&selected,||false,started).unwrap_err()]{
        assert!(error.to_string().contains("cancelled or deadline exhausted"));
    }
    assert_eq!(std::fs::read_dir(root.path()).unwrap().count(),0);
}
