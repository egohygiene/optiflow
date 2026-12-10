//! Explicit preview job over the unchanged worker transport/resource owner.
use anyhow::{ensure,Context,Result};
use serde::{Deserialize,Serialize};
use std::{ffi::OsString,io::Write};
use super::{Job as BaseJob,Operation,Report};
use crate::mp4_delivery::{digest,preview::{WorkerSettings,encoder_argv}};
pub(crate) const FLAG:&str="__optiflow-mp4-preview-worker-v1";
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct Job {
    pub schema:String,pub admission:BaseJob,pub settings:WorkerSettings,
}
impl Job {
    pub(crate) fn validate(&self)->Result<()> {
        ensure!(self.schema=="optiflow.mp4-preview-worker-job.v1"
            && self.admission.operation==Operation::Encode,"explicit preview encode job required");
        self.admission.validate()?;
        self.settings.validate(&self.admission.media)?;
        encoder_argv(&self.admission.media,&self.admission.control,&self.settings)?;
        Ok(())
    }
    pub(crate) fn arguments(&self)->Result<Vec<String>> {
        self.validate()?;encoder_argv(&self.admission.media,&self.admission.control,&self.settings)
    }
}
pub(super) fn internal_worker(args:&[OsString])->Option<std::process::ExitCode> {
    if args.get(1).is_none_or(|v|v!=FLAG){return None;}
    let result=(||->Result<()> {
        ensure!(args.len()==3,"one closed preview worker job required");
        let text=args[2].to_str().context("preview worker job UTF8 required")?;
        ensure!(text.len()<=super::REPORT_BYTES,"preview worker job exceeds bound");
        let job:Job=serde_json::from_str(text)?;job.validate()?;
        super::operate_bound(&job.admission,Some(&job))
    })();
    Some(if result.is_ok(){std::process::ExitCode::SUCCESS}else{
        let _=writeln!(std::io::stderr(),"preview worker refused; retain parent attempt");
        std::process::ExitCode::FAILURE
    })
}
pub(crate) fn unpack(bytes:Vec<u8>,job:&Job)->Result<(Report,Vec<u8>)> {
    job.validate()?;
    let (report,data)=super::unpack_for(bytes,&job.admission,digest(job)?)?;
    ensure!(report.children.len()==1 && report.children[0].argv==job.arguments()?
        && report.children[0].tool.as_str()==job.admission.ffmpeg.path.to_string_lossy().as_ref(),
        "preview worker arguments/tool differ from fixed operation");
    Ok((report,data))
}
