use std::fmt;

/// A format this crate can't use, or Thai text it can't read as a date.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    message: String,
}

impl Error {
    pub(crate) fn format(format: &str, reason: &str) -> Self {
        Self {
            message: format!("can't format with `{format}`: {reason}"),
        }
    }

    pub(crate) fn parse(format: &str, input: &str, reason: &str) -> Self {
        Self {
            message: format!("can't read `{input}` with the format `{format}`: {reason}"),
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for Error {}
