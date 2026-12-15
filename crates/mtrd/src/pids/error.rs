use thiserror::Error;

#[derive(Debug, Error)]
pub enum PidsRenderError {
    #[error(transparent)]
    Service(#[from] crate::ServiceError),
    #[error("unknown service '{0}'")]
    UnknownService(String),
    #[error("service '{service}' has no pattern '{pattern}'")]
    UnknownPattern { service: String, pattern: String },
    #[error("a route needs at least two stops")]
    ShortRoute,
    #[error("width and height must be positive and visible-stations must be at least 2")]
    Dimensions,
    #[error("invalid color '{0}', expected #RRGGBB")]
    Color(String),
    #[error("{0} must contain nonempty single-line text")]
    Text(&'static str),
    #[error("pattern does not stop at '{0}'")]
    UnknownNext(String),
    #[error("too many visible stations for the route diagram, reduce visible-stations")]
    Crowded,
    #[error("text does not fit: '{0}'")]
    TextOverflow(String),
}
