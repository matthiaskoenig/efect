/// An error of an EFECT analysis.
#[derive(Debug, thiserror::Error)]
pub enum Error {
    /// The data do not fit: a shape, a count or a name.
    #[error("invalid data: {0}")]
    Invalid(String),
    /// A report does not parse or is not consistent.
    #[error("invalid EFECT report: {0}")]
    Report(String),
    /// The source of a sample failed.
    #[error("the sample source failed: {0}")]
    Source(String),
}

impl Error {
    pub(crate) fn invalid(message: impl Into<String>) -> Self {
        Self::Invalid(message.into())
    }

    pub(crate) fn report(message: impl Into<String>) -> Self {
        Self::Report(message.into())
    }
}
