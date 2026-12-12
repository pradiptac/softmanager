//! Release lifecycle rules (portable).

use thiserror::Error;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseStatus {
    Draft,
    Published,
    Yanked,
    Archived,
}

impl ReleaseStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Draft => "draft",
            Self::Published => "published",
            Self::Yanked => "yanked",
            Self::Archived => "archived",
        }
    }

    pub fn parse(raw: &str) -> Option<Self> {
        match raw {
            "draft" => Some(Self::Draft),
            "published" => Some(Self::Published),
            "yanked" => Some(Self::Yanked),
            "archived" => Some(Self::Archived),
            _ => None,
        }
    }
}

#[derive(Debug, Error, PartialEq, Eq)]
pub enum ReleaseError {
    #[error("illegal transition")]
    IllegalTransition,
    #[error("release has no files")]
    NoFiles,
    #[error("manifest missing or unsigned")]
    NotValidated,
    #[error("published artifacts are immutable")]
    Immutable,
    #[error("not published")]
    NotPublished,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ReleaseAction {
    Validate,
    Publish,
    Disable,
    Rollback,
}

pub fn can_mutate_files(status: ReleaseStatus) -> bool {
    matches!(status, ReleaseStatus::Draft)
}

pub fn assert_can_attach_file(status: ReleaseStatus) -> Result<(), ReleaseError> {
    if can_mutate_files(status) {
        Ok(())
    } else {
        Err(ReleaseError::Immutable)
    }
}

pub fn assert_can_validate(status: ReleaseStatus, file_count: usize) -> Result<(), ReleaseError> {
    if status != ReleaseStatus::Draft {
        return Err(ReleaseError::IllegalTransition);
    }
    if file_count == 0 {
        return Err(ReleaseError::NoFiles);
    }
    Ok(())
}

pub fn apply_action(
    status: ReleaseStatus,
    action: ReleaseAction,
    validated: bool,
) -> Result<ReleaseStatus, ReleaseError> {
    match (status, action) {
        (ReleaseStatus::Draft, ReleaseAction::Validate) => {
            if !validated {
                // caller must have signed; this branch means "already validated flag"
            }
            Ok(ReleaseStatus::Draft)
        }
        (ReleaseStatus::Draft, ReleaseAction::Publish) => {
            if !validated {
                return Err(ReleaseError::NotValidated);
            }
            Ok(ReleaseStatus::Published)
        }
        (ReleaseStatus::Published, ReleaseAction::Disable) => Ok(ReleaseStatus::Yanked),
        (ReleaseStatus::Published | ReleaseStatus::Yanked, ReleaseAction::Rollback) => {
            Ok(ReleaseStatus::Archived)
        }
        _ => Err(ReleaseError::IllegalTransition),
    }
}

pub fn client_visible(status: ReleaseStatus) -> bool {
    matches!(status, ReleaseStatus::Published)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn publish_requires_validation() {
        assert_eq!(
            apply_action(ReleaseStatus::Draft, ReleaseAction::Publish, false),
            Err(ReleaseError::NotValidated)
        );
        assert_eq!(
            apply_action(ReleaseStatus::Draft, ReleaseAction::Publish, true),
            Ok(ReleaseStatus::Published)
        );
    }

    #[test]
    fn published_files_immutable() {
        assert!(assert_can_attach_file(ReleaseStatus::Published).is_err());
        assert!(assert_can_attach_file(ReleaseStatus::Draft).is_ok());
    }

    #[test]
    fn disable_and_rollback() {
        assert_eq!(
            apply_action(ReleaseStatus::Published, ReleaseAction::Disable, true),
            Ok(ReleaseStatus::Yanked)
        );
        assert_eq!(
            apply_action(ReleaseStatus::Yanked, ReleaseAction::Rollback, true),
            Ok(ReleaseStatus::Archived)
        );
        assert!(!client_visible(ReleaseStatus::Yanked));
        assert!(client_visible(ReleaseStatus::Published));
    }

    #[test]
    fn validate_needs_files() {
        assert_eq!(
            assert_can_validate(ReleaseStatus::Draft, 0),
            Err(ReleaseError::NoFiles)
        );
        assert!(assert_can_validate(ReleaseStatus::Draft, 1).is_ok());
    }
}
