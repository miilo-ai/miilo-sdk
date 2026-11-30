//! Provider-neutral intake projections. Actions retain the existing SDK protocol.
use serde::{Deserialize, Serialize};

pub const EXTENSION: &str = "io.miilo.intake";
pub const VERSION: u32 = 1;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct SourceReference {
    pub connection_id: String,
    pub external_id: String,
    pub revision: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DecisionState {
    Pending,
    Accepted,
    Deferred,
    Dismissed,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ExecutionState {
    NotStarted,
    Queued,
    Running,
    Checking,
    ReadyForReview,
    Completed,
    Blocked,
    Cancelled,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SynchronizationState {
    NotRequired,
    Pending,
    Synchronized,
    Failed,
}

/// Versioned metadata in WorkItem.extensions[EXTENSION]. This contains no credentials.
/// Unknown versions must not enable client actions. Server policy remains authoritative.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct IntakeDetails {
    pub version: u32,
    pub source: SourceReference,
    pub decision: DecisionState,
    pub execution: ExecutionState,
    pub synchronization: SynchronizationState,
    pub workflow_id: String,
    pub job_id: Option<String>,
    pub deferred_until: Option<String>,
}

impl IntakeDetails {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != VERSION {
            return Err("unsupported intake version");
        }
        if [
            &self.source.connection_id,
            &self.source.external_id,
            &self.source.revision,
            &self.workflow_id,
        ]
        .iter()
        .any(|v| v.trim().is_empty() || v.chars().count() > 512)
        {
            return Err("missing or oversized intake identity");
        }
        Ok(())
    }
}

/// Semantic identifiers; adapters determine native transitions and actual availability.
pub mod action {
    pub const ACCEPT: &str = "intake.accept";
    pub const DEFER: &str = "intake.defer";
    pub const DISMISS: &str = "intake.dismiss";
    pub const HANDLE: &str = "intake.handle";
    pub const RELEASE: &str = "intake.release";
    pub const HANDOFF: &str = "intake.handoff";
}

/// Additive context, separate from the strict v1 decision envelope. Observed
/// activity is evidence, never ownership or an execution authorization.
pub const WORK_EXTENSION: &str = "io.miilo.intake.work";
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkOwner {
    Unclaimed,
    Manual,
    Factory,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceCategory {
    Unknown,
    NotStarted,
    InProgress,
    Done,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkLink {
    pub url: String,
    pub kind: WorkLinkKind,
    pub provenance: LinkProvenance,
}
impl WorkLink {
    /// Classify a reference without fetching it or granting repository authority.
    pub fn from_url(url: &str, provenance: LinkProvenance) -> Result<Self, &'static str> {
        let path = url
            .strip_prefix("https://")
            .and_then(|v| v.split_once('/'))
            .ok_or("Work references require HTTPS")?
            .1;
        let path = path.split(['?', '#']).next().unwrap_or("");
        let parts = path.split('/').collect::<Vec<_>>();
        let kind = if parts.windows(2).any(|s| {
            matches!(s[0], "pull" | "pulls" | "merge_requests" | "pull-requests")
                && s[1].parse::<u64>().is_ok_and(|n| n > 0)
        }) {
            WorkLinkKind::PullRequest
        } else if parts
            .windows(2)
            .any(|s| matches!(s[0], "tree" | "src" | "commits") && !s[1].is_empty())
        {
            WorkLinkKind::Branch
        } else {
            return Err("Use a branch or pull-request URL");
        };
        let link = Self {
            url: url.into(),
            kind,
            provenance,
        };
        WorkContext {
            version: 1,
            owner: WorkOwner::Unclaimed,
            source_status: None,
            source_category: SourceCategory::Unknown,
            links_status: LinksStatus::NotSupported,
            links: vec![link.clone()],
        }
        .validate()?;
        Ok(link)
    }
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum WorkLinkKind {
    Branch,
    PullRequest,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinkProvenance {
    SourceLink,
    OwnerConfirmed,
}
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum LinksStatus {
    Available,
    Unavailable,
    NotSupported,
}
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct WorkContext {
    pub version: u32,
    pub owner: WorkOwner,
    pub source_status: Option<String>,
    pub source_category: SourceCategory,
    pub links_status: LinksStatus,
    pub links: Vec<WorkLink>,
}
impl WorkContext {
    pub fn validate(&self) -> Result<(), &'static str> {
        if self.version != 1
            || self.links.len() > 32
            || self.source_status.as_ref().is_some_and(|s| s.len() > 512)
        {
            return Err("unsupported or oversized work context");
        }
        for link in &self.links {
            let authority = link
                .url
                .strip_prefix("https://")
                .and_then(|s| s.split('/').next())
                .unwrap_or("");
            if link.url.len() > 2048
                || authority.is_empty()
                || authority.contains(['@', '?', '#', '\\'])
                || link
                    .url
                    .chars()
                    .any(|c| c.is_whitespace() || c.is_control() || c == '\\')
            {
                return Err("unsafe work link");
            }
        }
        Ok(())
    }
    pub fn needs_handoff(&self) -> bool {
        self.owner == WorkOwner::Manual
            || self.source_category == SourceCategory::InProgress
            || !self.links.is_empty()
            || self.links_status == LinksStatus::Unavailable
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn future_versions_are_not_actionable() {
        let mut value = IntakeDetails {
            version: VERSION,
            source: SourceReference {
                connection_id: "source-one".into(),
                external_id: "task-1".into(),
                revision: "r1".into(),
            },
            decision: DecisionState::Pending,
            execution: ExecutionState::NotStarted,
            synchronization: SynchronizationState::NotRequired,
            workflow_id: "code-review".into(),
            job_id: None,
            deferred_until: None,
        };
        assert!(value.validate().is_ok());
        value.version = 2;
        assert!(value.validate().is_err());
    }
    #[test]
    fn scopes_and_source_identity_survive_roundtrip() {
        let value = SourceReference {
            connection_id: "tenant-a-source".into(),
            external_id: "1".into(),
            revision: "a".into(),
        };
        let json = serde_json::to_string(&value).unwrap();
        assert_eq!(
            serde_json::from_str::<SourceReference>(&json).unwrap(),
            value
        );
        assert!(
            serde_json::from_str::<SourceReference>(
                r#"{"connectionId":"a","externalId":"1","revision":"a","token":"secret"}"#
            )
            .is_err()
        );
    }
}
