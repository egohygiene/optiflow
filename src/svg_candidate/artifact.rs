//! Separate SVG candidate artifacts; existing PNG v1 vocabulary is unchanged.
use std::fs;
use std::path::{Path, PathBuf};
use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use uuid::Uuid;
use crate::candidate_artifact::{Member, member, open_directory, read_member, require_private_root, write_new};
use super::model::{ARTIFACT_SCHEMA, Evidence, digest};

pub const CANDIDATE: &str = "candidate.svg";
pub const EVIDENCE: &str = "evidence.json";
pub const MARKER: &str = "svg-candidate-artifact-set.json";
pub const CONFIRMATION: &str = "publication-confirmation.json";
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Confirmation {
    set_id: String,
    marker_blake3: String,
    parent_sync_completed: bool,
}
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Manifest {
    pub schema: String,
    pub set_id: String,
    pub created_at: String,
    pub state: String,
    pub members: Vec<Member>,
}
#[derive(Debug, Serialize)]
pub struct Inspection {
    pub status: String,
    pub detail: String,
    pub manifest: Option<Manifest>,
}
pub fn publish(root: &Path, id: Uuid, candidate: &[u8], evidence: &Evidence, precommit: impl FnOnce() -> Result<()>) -> Result<PathBuf> {
    super::check_evidence(evidence, candidate)?;
    ensure!(evidence.set_id == id.to_string(), "SVG evidence UUID mismatch");
    let mut encoded = serde_json::to_vec_pretty(evidence)?;
    encoded.push(b'\n');
    ensure!(encoded.len() <= 1024 * 1024, "SVG evidence exceeds ceiling");
    #[cfg(any(target_os = "linux", target_os = "macos"))]
    {
        use rustix::fs::{Mode, RenameFlags, mkdirat, renameat_with};
        let dir = open_directory(root)?;
        require_private_root(&dir)?;
        let name = id.to_string();
        let staging = format!(".svg-candidate-staging-{id}");
        ensure!(absent(&root.join(&name))?, "SVG candidate namespace already exists");
        mkdirat(&dir, staging.as_str(), Mode::RUSR | Mode::WUSR | Mode::XUSR)
            .context("refusing existing SVG staging namespace")?;
        dir.sync_all()?;
        let staged = open_directory(&root.join(&staging))?;
        write_new(&staged, CANDIDATE, candidate)?;
        write_new(&staged, EVIDENCE, &encoded)?;
        let manifest = Manifest {
            schema: ARTIFACT_SCHEMA.to_owned(), set_id: name.clone(),
            created_at: crate::timestamp::now_rfc3339(), state: "committed".to_owned(),
            members: vec![member("candidate_svg", CANDIDATE, candidate), member("evidence", EVIDENCE, &encoded)],
        };
        crate::contracts::validate(crate::contracts::Contract::SvgCandidateArtifactSet, &manifest)?;
        let marker_bytes = serde_json::to_vec_pretty(&manifest)?;
        write_new(&staged, MARKER, &marker_bytes)?;
        staged.sync_all()?;
        precommit().context("SVG final source/provider binding refused; staging remains inspectable")?;
        renameat_with(&dir, staging.as_str(), &dir, name.as_str(), RenameFlags::NOREPLACE)
            .context("SVG no-replace publication refused; staging remains inspectable")?;
        sync_published_parent(&dir).context("SVG visible but parent durability is uncertain; confirmation is absent")?;
        let confirmation = Confirmation {
            set_id: id.to_string(), marker_blake3: digest(&marker_bytes), parent_sync_completed: true,
        };
        write_new(&staged, CONFIRMATION, &serde_json::to_vec(&confirmation)?)?;
        staged.sync_all().context("SVG confirmation directory sync failed")?;
        let destination = root.join(name);
        let observed = inspect(root, id)?;
        ensure!(observed.status == "committed", "SVG committed reader refused publication");
        Ok(destination)
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    { let _ = (root, id, candidate, encoded, precommit); anyhow::bail!("SVG publication requires Linux/macOS no-replace support") }
}
fn absent(path: &Path) -> Result<bool> {
    match fs::symlink_metadata(path) {
        Ok(_) => Ok(false),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok(true),
        Err(error) => Err(error.into()),
    }
}
pub fn inspect(root: &Path, id: Uuid) -> Result<Inspection> {
    let root_file = open_directory(root)?;
    require_private_root(&root_file)?;
    if !absent(&root.join(format!(".svg-provider-work-{id}")))?
        || !absent(&root.join(format!(".svg-candidate-staging-{id}")))?
    {
        return Ok(Inspection {
            status: "incomplete".to_owned(),
            detail: "owned work/staging is retained; automatic cleanup is unavailable".to_owned(),
            manifest: None,
        });
    }
    let destination = root.join(id.to_string());
    if absent(&destination)? {
        return Ok(Inspection { status: "incomplete".to_owned(), detail: "no committed SVG set".to_owned(), manifest: None });
    }
    let dir = open_directory(&destination)?;
    require_private_root(&dir)?;
    if absent(&destination.join(CONFIRMATION))? {
        return Ok(Inspection {
            status: "incomplete".to_owned(),
            detail: "SVG is visible but successful publication parent sync is unconfirmed; preserve for manual inspection".to_owned(),
            manifest: None,
        });
    }
    let names: Vec<_> = fs::read_dir(&destination)?.map(|entry| entry.map(|e| e.file_name())).collect::<std::io::Result<_>>()?;
    ensure!(names.len() == 4 && names.iter().all(|name| [CANDIDATE, EVIDENCE, MARKER, CONFIRMATION].iter().any(|allowed| name == *allowed)),
        "SVG candidate contains unexpected or missing members");
    let marker = read_member(&dir, MARKER, 16 * 1024)?;
    let confirmation: Confirmation = serde_json::from_slice(&read_member(&dir, CONFIRMATION, 4096)?)?;
    ensure!(confirmation.set_id == id.to_string() && confirmation.marker_blake3 == digest(&marker)
        && confirmation.parent_sync_completed, "SVG publication confirmation disagrees with marker");
    let marker_value: serde_json::Value = serde_json::from_slice(&marker)?;
    crate::contracts::validate(crate::contracts::Contract::SvgCandidateArtifactSet, &marker_value)?;
    let manifest: Manifest = serde_json::from_slice(&marker)?;
    crate::contracts::validate(crate::contracts::Contract::SvgCandidateArtifactSet, &manifest)?;
    ensure!(manifest.schema == ARTIFACT_SCHEMA && manifest.set_id == id.to_string()
        && manifest.state == "committed" && crate::timestamp::is_rfc3339(&manifest.created_at),
        "SVG marker identity/state/timestamp mismatch");
    let candidate = read_member(&dir, CANDIDATE, 4 * 1024 * 1024)?;
    let encoded = read_member(&dir, EVIDENCE, 1024 * 1024)?;
    ensure!(manifest.members == vec![member("candidate_svg", CANDIDATE, &candidate), member("evidence", EVIDENCE, &encoded)],
        "SVG member bytes disagree with the committed marker");
    let evidence_value: serde_json::Value = serde_json::from_slice(&encoded)?;
    crate::contracts::validate(crate::contracts::Contract::SvgCandidateEvidence, &evidence_value)?;
    let evidence: Evidence = serde_json::from_slice(&encoded)?;
    ensure!(evidence.set_id == id.to_string(), "SVG evidence set identity mismatch");
    super::check_evidence(&evidence, &candidate)?;
    Ok(Inspection {
        status: "committed".to_owned(),
        detail: format!("SVG candidate/evidence match marker; candidate BLAKE3 {}", digest(&candidate)),
        manifest: Some(manifest),
    })
}
/// Conservative recovery is read-only: a stopped provider cannot be proven
/// inactive from a directory name, and pending durability is never auto-promoted.
pub fn recover(root: &Path, id: Uuid) -> Result<Inspection> { inspect(root, id) }

fn sync_published_parent(directory: &std::fs::File) -> Result<()> {
    #[cfg(test)]
    if FAIL_PUBLICATION_SYNC.with(|flag| flag.replace(false)) {
        return Err(std::io::Error::other("injected publication parent sync failure").into());
    }
    directory.sync_all()?;
    Ok(())
}
#[cfg(test)]
std::thread_local! {
    static FAIL_PUBLICATION_SYNC: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}
#[cfg(test)]
pub(super) fn fail_publication_sync_once() {
    FAIL_PUBLICATION_SYNC.with(|flag| flag.set(true));
}
