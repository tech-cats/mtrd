use thiserror::Error;

use crate::{LanguageError, Languages, TopologyRenderError};

use super::{Service, ServiceIdentity, ServiceTitle};

#[derive(Debug, Error, PartialEq)]
pub enum ServiceError {
    #[error(transparent)]
    Topology(#[from] TopologyRenderError),
    #[error(transparent)]
    Language(#[from] LanguageError),
    #[error("at least one service is required")]
    EmptyCatalogue,
    #[error("service ID '{0}' is empty or duplicated")]
    InvalidServiceId(String),
    #[error("service '{0}' needs at least one pattern")]
    EmptyService(String),
    #[error("service '{service}' pattern ID '{pattern}' is empty or duplicated")]
    InvalidPatternId { service: String, pattern: String },
    #[error(
        "service '{0}' needs a line or an interline title policy, with names and color only for title: service"
    )]
    InvalidTitle(String),
    #[error("service '{0}' needs a #RRGGBB color")]
    InvalidColor(String),
    #[error("service '{service}', pattern '{pattern}': {source}")]
    Pattern {
        service: String,
        pattern: String,
        #[source]
        source: PatternError,
    },
}

#[derive(Debug, Error, PartialEq)]
pub enum PatternError {
    #[error("use from/to for a line-based service or non-empty sections for an interline service")]
    InvalidSections,
    #[error("unknown line '{0}'")]
    UnknownLine(String),
    #[error("station '{station}' is not on line '{line}'")]
    OffLine { station: String, line: String },
    #[error("section ends at '{end}' but the next begins at '{start}'")]
    Disconnected { end: String, start: String },
    #[error("station '{0}' is visited more than once")]
    Repeated(String),
    #[error("no continuous traversal visits the requested stations in order without repeats")]
    NoTraversal,
    #[error("ambiguous traversal, add via stations to select a path")]
    Ambiguous,
    #[error(
        "cannot skip '{0}': skips must be unique interior stations, excluding section boundaries"
    )]
    InvalidSkip(String),
}

impl Service {
    pub(super) fn identity(
        &self,
        languages: &Languages,
    ) -> Result<Option<ServiceIdentity>, ServiceError> {
        match (&self.line, self.title, &self.names, &self.color) {
            (Some(_), None | Some(ServiceTitle::CurrentLine), None, None)
            | (None, Some(ServiceTitle::CurrentLine), None, None) => Ok(None),
            (None, Some(ServiceTitle::Service), Some(names), Some(color)) => {
                languages.validate_names("service", &self.id, names)?;
                if color.len() != 7
                    || !color.starts_with('#')
                    || !color[1..].bytes().all(|b| b.is_ascii_hexdigit())
                {
                    return Err(ServiceError::InvalidColor(self.id.clone()));
                }
                Ok(Some(ServiceIdentity {
                    names: names.clone(),
                    color: color.clone(),
                }))
            }
            _ => Err(ServiceError::InvalidTitle(self.id.clone())),
        }
    }
}
