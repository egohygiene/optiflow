//! Fixed transformed-source traces and review PNGs inside the existing guard.
use super::*;
use crate::mp4_delivery::preview::WorkerSettings;
pub(crate) const FLAG: &str = "__optiflow-mp4-comparison-worker-v1";
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(rename_all="snake_case")]
pub(crate) enum InputRole { OriginalSource, PreviewCandidate }
#[derive(Debug,Clone,Copy,PartialEq,Eq,Serialize,Deserialize)]
#[serde(tag="kind",rename_all="snake_case",deny_unknown_fields)]
pub(crate) enum Output { FrameHash, Png { ordinal:u64 } }
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Job {
    pub schema:String,pub admission:super::Job,pub settings:WorkerSettings,
    pub input_role:InputRole,pub output:Output,
}
impl Job {
    pub(crate) fn validate(&self)->Result<()> {
        self.admission.validate()?;
        ensure!(self.schema=="optiflow.mp4-preview-comparison-worker.v1"
            &&self.admission.operation==Operation::DecodeVideo,
            "fixed comparison decode job required");
        let s=&self.settings;let m=&self.admission.media;let zero=container::Time::new(0,1)?;
        s.geometry.validate()?;
        ensure!((1..=1800).contains(&s.window.frame_count)
            &&(1..=30_000).contains(&s.window.duration_milliseconds)
            &&s.window.duration==container::Time::new(i128::from(s.window.duration_milliseconds),1000)?
            &&s.window.duration==container::Time::new(
                i128::from(s.window.frame_period.numerator).checked_mul(i128::from(s.window.frame_count))
                    .context("comparison frame clock overflow")?,s.window.frame_period.denominator)?,
            "comparison window clock/cardinality differs");
        match self.input_role {
            InputRole::OriginalSource=>s.validate(m)?,
            InputRole::PreviewCandidate=>{
                ensure!(u32::from(m.video.width)==s.geometry.payload.canvas.width
                    &&u32::from(m.video.height)==s.geometry.payload.canvas.height
                    &&u64::from(m.video.sample_count)==s.window.frame_count
                    &&m.video.frame_period==Some(s.window.frame_period)
                    &&m.video.presentation_start==zero&&m.video.edit_start==zero
                    &&m.video.presentation_end==s.window.duration&&m.video.edit_duration==s.window.duration,
                    "candidate review raster/window differs");
            }
        }
        match self.output {
            Output::FrameHash=>ensure!(self.input_role==InputRole::OriginalSource,
                "candidate full decode uses the existing complete-decode owner"),
            Output::Png{ordinal}=>ensure!(ordinal<s.window.frame_count,
                "review frame is outside selected preview"),
        }
        self.output_limit()?;Ok(())
    }
    pub(crate) fn output_limit(&self)->Result<usize>{
        let bytes=match self.output {
            Output::FrameHash=>self.settings.window.frame_count.checked_mul(256)
                .and_then(|v|v.checked_add(65_536)).context("reference trace bound overflow")?,
            Output::Png{..}=>u64::from(self.settings.geometry.payload.canvas.width)
                .checked_mul(u64::from(self.settings.geometry.payload.canvas.height))
                .and_then(|v|v.checked_mul(4)).and_then(|v|v.checked_add(65_536))
                .context("review raster bound overflow")?,
        };
        ensure!(bytes<=OUTPUT_BYTES,"comparison capture exceeds owner bound");
        Ok(usize::try_from(bytes)?)
    }
    pub(crate) fn label(&self)->&'static str{
        match(self.input_role,self.output){
            (_,Output::FrameHash)=>"transformed_reference_decode",
            (InputRole::OriginalSource,_)=>"transformed_reference_png",
            (InputRole::PreviewCandidate,_)=>"preview_candidate_png",
        }
    }
    pub(crate) fn arguments(&self)->Result<Vec<String>>{
        self.validate()?;
        let mut args=["-hide_banner","-nostdin","-loglevel","error","-xerror",
            "-err_detect","explode","-threads","1","-filter_threads","1","-noautorotate"]
            .into_iter().map(str::to_owned).collect::<Vec<_>>();
        if self.input_role==InputRole::OriginalSource{
            let ms=self.settings.window.start_milliseconds;
            args.extend(["-copyts".into(),"-accurate_seek".into(),"-ss".into(),format!("{}.{:03}",ms/1000,ms%1000)]);
        }
        args.extend(["-i".into(),planning::INPUT_FILE.into(),"-map".into(),"0:v:0".into(),
            "-an".into(),"-sn".into(),"-dn".into()]);
        let prefix=if self.input_role==InputRole::OriginalSource{
            self.settings.geometry.payload.ffmpeg_filter.as_str()
        }else{"null"};
        let selected=format!("{prefix},trim=end_frame={}",self.settings.window.frame_count);
        let filter=if self.output==Output::FrameHash{selected}else{format!("{selected},setpts=PTS-STARTPTS")};
        match self.output{
            Output::FrameHash=>{
                args.extend(["-vf".into(),filter,"-c:v".into(),"rawvideo".into(),
                    "-pix_fmt".into(),"+yuv420p".into(),"-fps_mode:v".into(),"passthrough".into(),
                    "-enc_time_base:v".into(),format!("1/{}",self.admission.media.video.timescale),
                    "-frames:v".into(),self.settings.window.frame_count.to_string(),
                    "-f".into(),"framehash".into(),"-hash".into(),"sha256".into(),"-".into()]);
            },
            Output::Png{ordinal}=>{
                // Both review images use the same explicit SDR display conversion.
                let display=format!("{filter},select=eq(n\\,{ordinal}),scale=in_range=limited:out_range=full:in_color_matrix=bt709:out_color_matrix=bt709,format=pix_fmts=rgb24");
                args.extend(["-vf".into(),display,"-frames:v".into(),"1".into(),"-c:v".into(),"png".into(),
                    "-pix_fmt".into(),"+rgb24".into(),"-threads:v".into(),"1".into(),
                    "-fps_mode:v".into(),"passthrough".into(),"-map_metadata".into(),"-1".into(),
                    "-f".into(),"image2pipe".into(),"-".into()]);
            }
        }Ok(args)
    }
}
pub(super) fn internal_worker(args:&[OsString])->Option<std::process::ExitCode>{
    if args.get(1).is_none_or(|v|v!=FLAG){return None;}
    let result=(||->Result<()>{
        ensure!(args.len()==3,"one closed comparison worker job required");
        let raw=args[2].to_str().context("comparison job requires UTF8")?;
        ensure!(raw.len()<=REPORT_BYTES,"comparison job exceeds bound");
        let job:Job=serde_json::from_str(raw)?;job.validate()?;
        super::operate_selected(&job.admission,None,Some(&job))
    })();
    Some(if result.is_ok(){std::process::ExitCode::SUCCESS}else{
        let _=writeln!(std::io::stderr(),"comparison worker refused; retain parent attempt");
        std::process::ExitCode::FAILURE
    })
}
pub(crate) fn unpack(bytes:Vec<u8>,job:&Job)->Result<(Report,Vec<u8>)>{
    job.validate()?;
    let(report,data)=super::unpack_for(bytes,&job.admission,digest(job)?)?;
    ensure!(data.len()<=job.output_limit()?&&report.children.len()==1
        &&report.children[0].argv==job.arguments()?
        &&report.children[0].tool.as_str()==job.admission.ffmpeg.path.to_string_lossy().as_ref()
        &&report.children[0].stdout_digest==hash(&data)
        &&report.children[0].stdout_bytes==data.len() as u64
        &&report.pass_log_digests.is_empty(),"comparison child/capture differs");
    Ok((report,data))
}
