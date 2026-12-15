//! Separate reviewed disposal over the existing retained-PNG native transaction.
//! Public commit keeps the existing unconditional qualification gate.
use super::{*,transaction::{self,ReplacementEvent}};
use crate::{contracts::{self,Contract},signals::SignalState};
pub const PREVIEW_SCHEMA:&str="optiflow.png-finalization-preview.v1";
pub const AUTHORIZATION_SCHEMA:&str="optiflow.png-finalization-authorization.v1";
const NOTICE:&str="permanent_retained_png_original_removal; operator_backup_responsibility";
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PreviewBody{
    pub plan_fingerprint:String,pub replacement_authorization_id:String,
    pub committed_event_blake3:String,pub retained_original:FileBinding,pub published:FileBinding,
    pub producer_version:String,pub irreversible_notice:String,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Preview{pub schema:String,pub fingerprint:String,pub body:PreviewBody}
impl Preview{
    pub fn validate(&self)->Result<()>{
        contracts::validate(Contract::PngFinalizationPreview,self)?;
        ensure!(self.schema==PREVIEW_SCHEMA&&self.fingerprint==hash(&self.body)?
            &&self.body.producer_version==env!("CARGO_PKG_VERSION")&&self.body.irreversible_notice==NOTICE
            &&pin(&self.body.plan_fingerprint)&&pin(&self.body.replacement_authorization_id)&&pin(&self.body.committed_event_blake3),
            "exact native retained-PNG preview required");
        Ok(())
    }
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        ensure!(bytes.len()<=65_536,"PNG finalization preview exceeds64KiB");
        let p:Self=serde_json::from_slice(bytes)?;p.validate()?;Ok(p)
    }
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AuthorizationBody{
    pub authority:String,pub preview_fingerprint:String,pub plan_fingerprint:String,
    pub replacement_authorization_id:String,pub approved_by:String,pub approved_at:String,
}
#[derive(Debug,Clone,Serialize,Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Authorization{pub schema:String,pub authorization_id:String,pub body:AuthorizationBody}
impl Authorization{
    pub fn from_json_slice(bytes:&[u8])->Result<Self>{
        ensure!(bytes.len()<=16_384,"PNG finalization authority exceeds16KiB");
        let a:Self=serde_json::from_slice(bytes)?;
        contracts::validate(Contract::PngFinalizationAuthorization,&a)?;
        ensure!(a.schema==AUTHORIZATION_SCHEMA&&a.authorization_id==hash(&a.body)?
            &&a.body.authority=="irreversible_retained_png_original_disposal"
            &&!a.body.approved_by.trim().is_empty()&&a.body.approved_by.len()<=256
            &&!a.body.approved_by.chars().any(char::is_control)&&crate::timestamp::is_rfc3339(&a.body.approved_at),
            "separate native irreversible PNG authorization required");
        Ok(a)
    }
}
pub fn authorize(preview:&Preview,fingerprint:&str,approved_by:String)->Result<Authorization>{
    preview.validate()?;
    ensure!(preview.fingerprint==fingerprint&&!approved_by.trim().is_empty()&&approved_by.len()<=256
        &&!approved_by.chars().any(char::is_control),"reviewed exact PNG finalization fingerprint/operator required");
    let body=AuthorizationBody{authority:"irreversible_retained_png_original_disposal".into(),
        preview_fingerprint:preview.fingerprint.clone(),plan_fingerprint:preview.body.plan_fingerprint.clone(),
        replacement_authorization_id:preview.body.replacement_authorization_id.clone(),
        approved_by,approved_at:crate::timestamp::now_rfc3339()};
    let value=Authorization{schema:AUTHORIZATION_SCHEMA.into(),authorization_id:hash(&body)?,body};
    Authorization::from_json_slice(&serde_json::to_vec(&value)?)
}
pub fn preview(plan:&ReplacementPlan,approval:&Approval,policy:&str,signals:&SignalState)->Result<Preview>{
    approval.validate(plan)?;
    ensure!(policy==plan.body.evidence_policy_fingerprint,"current PNG evidence policy differs");
    #[cfg(target_os="linux")]
    {
        let events=transaction::status(plan)?;
        let event=events.last().context("no committed PNG replacement")?;
        ensure!(event.phase=="committed"&&event.authorization_id==approval.authorization_id
            &&event.video_action.is_none()&&event.original_disposal_authorization.is_none(),
            "only the exact retained PNG replacement may be reviewed for disposal");
        let retained=event.retained.clone().context("retained original absent")?;
        let published=event.published.clone().context("published replacement absent")?;
        transaction::moved_matches(&retained,&plan.body.source)?;
        ensure!(published.path==plan.body.source.path&&published.blake3==plan.body.candidate.blake3
            &&published.size_bytes==plan.body.candidate.size_bytes
            &&diag(fs::native_path(&retained.path))?==diag(fs::native_path(&plan.body.retention.path))?.join(&plan.fingerprint).join("original"),
            "retained original or current replacement mapping differs");
        check_current_file(&retained,plan.body.limits.maximum_file_bytes,signals)?;
        check_current_file(&published,plan.body.limits.maximum_file_bytes,signals)?;
        let body=PreviewBody{plan_fingerprint:plan.fingerprint.clone(),replacement_authorization_id:approval.authorization_id.clone(),
            committed_event_blake3:hash(event)?,retained_original:retained,published,
            producer_version:env!("CARGO_PKG_VERSION").into(),irreversible_notice:NOTICE.into()};
        let result=Preview{schema:PREVIEW_SCHEMA.into(),fingerprint:hash(&body)?,body};result.validate()?;Ok(result)
    }
    #[cfg(not(target_os="linux"))]
    {let _=signals;anyhow::bail!("retained PNG disposal observation requires the existing Linux property backend")}
}
pub fn commit(plan:&ReplacementPlan,approval:&Approval,selected:&Preview,authorization:&Authorization,
    policy:&str,signals:&SignalState)->Result<ReplacementEvent>{
    // Intentionally before any writable journal/namespace access. No JSON,
    // workflow integration or batch refactor weakens this qualification gate.
    transaction::require_qualification()?;
    approval.validate(plan)?;selected.validate()?;
    let authorization=Authorization::from_json_slice(&serde_json::to_vec(authorization)?)?;
    ensure!(policy==plan.body.evidence_policy_fingerprint&&selected.body.plan_fingerprint==plan.fingerprint
        &&selected.body.replacement_authorization_id==approval.authorization_id
        &&authorization.body.preview_fingerprint==selected.fingerprint
        &&authorization.body.plan_fingerprint==plan.fingerprint
        &&authorization.body.replacement_authorization_id==approval.authorization_id,
        "exact current retained-PNG plan/preview/separate authority required");
    #[cfg(target_os="linux")]
    {
        let current=preview(plan,approval,policy,signals)?;
        ensure!(current.fingerprint==selected.fingerprint,"PNG retained-copy preview became stale");
        discard_bound(plan,approval,&authorization.authorization_id,Some(&selected.body.committed_event_blake3),signals)
    }
    #[cfg(not(target_os="linux"))]
    {let _=signals;anyhow::bail!("PNG original disposal property backend is unavailable")}
}
#[cfg(target_os="linux")]
fn check_current_file(expected:&FileBinding,maximum:u64,signals:&SignalState)->Result<()>{
    let actual=diag(fs::snapshot(&diag(fs::native_path(&expected.path))?,signals,maximum))?;
    ensure!(hash(expected)?==hash(&actual)?,"retained or published PNG changed; preserve native evidence");Ok(())
}
/// Shared existing batch disposal mechanics. Callers must already validate their
/// distinct exact typed irreversible authority. One native journal lock owns it.
#[cfg(target_os="linux")]
pub(in crate::execution) fn discard_bound(plan:&ReplacementPlan,single:&Approval,disposal_authorization:&str,
    expected_event:Option<&str>,signals:&SignalState)->Result<ReplacementEvent>{
    use super::super::journal::Journal;
    use rustix::fs::{AtFlags,unlinkat};
    single.validate(plan)?;
    ensure!(pin(disposal_authorization),"exact original-disposal authorization digest required");
    let mut journal = diag(Journal::open_replacement(&plan.body.state))?;
    let events = diag(journal.replacement_events(&plan.fingerprint))?;
    let mut e = events
        .last()
        .cloned()
        .context("committed replacement absent")?;
    if let Some(expected)=expected_event {
        ensure!(hash(&e)?==expected,"retained-copy preview changed before exclusive discard");
    }
    ensure!(
        e.phase == "committed" && e.authorization_id == single.authorization_id,
        "only committed exact replacement may discard"
    );
    check_current_file(
        e.published.as_ref().context("published binding absent")?,
        plan.body.limits.maximum_file_bytes,
        signals,
    )?;
    check_current_file(
        e.retained
            .as_ref()
            .context("retained original binding absent")?,
        plan.body.limits.maximum_file_bytes,
        signals,
    )?;
    let root = diag(fs::check_directory(&plan.body.retention))?;
    let path = diag(fs::native_path(&plan.body.retention.path))?.join(&plan.fingerprint);
    let namespace = artifact::open_directory(&path)?;
    artifact::require_private_root(&namespace)?;
    ensure!(
        std::fs::read_dir(&path)?
            .take(2)
            .collect::<std::io::Result<Vec<_>>>()?
            .len()
            == 1,
        "original namespace contains unexpected work"
    );
    e.sequence += 1;
    e.phase = "discard_pending".into();
    e.original_disposal_authorization = Some(disposal_authorization.to_owned());
    diag(journal.append_replacement(&e, plan.body.limits.journal_budget_bytes))?;
    ensure!(
        !signals.is_cancelled(),
        "discard cancelled; uncertain intent is never replayed"
    );
    unlinkat(&namespace, "original", AtFlags::empty())?;
    diag(fs::sync_directory(&namespace))?;
    e.sequence += 1;
    e.phase = "discarded".into();
    diag(journal.append_replacement(&e, plan.body.limits.journal_budget_bytes))?;
    e.sequence += 1;
    e.phase = "cleanup_pending".into();
    diag(journal.append_replacement(&e, plan.body.limits.journal_budget_bytes))?;
    ensure!(std::fs::read_dir(&path)?.next().is_none(),"retained namespace has unexpected members");
    unlinkat(&root, plan.fingerprint.as_str(), AtFlags::REMOVEDIR)?;
    diag(fs::sync_directory(&root))?;
    e.sequence += 1;
    e.phase = "cleaned".into();
    diag(journal.append_replacement(&e, plan.body.limits.journal_budget_bytes))?;
    Ok(e)
}

#[cfg(test)]
mod tests;
