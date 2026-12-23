/// Why the inputs give no report.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum ErrorCode {
    /// The policy or the record lists a value twice.
    ListedTwice,
    /// A row of the policy starts at a level that the policy does not list.
    UnlistedLevel,
    /// A rule cites a source that the policy does not list.
    UnlistedSource,
    /// A rule separates a role from itself.
    SameRole,
    /// The policy has no level, or the record has no item.
    Empty,
    /// A role is held for an item that the record does not list.
    UnlistedItem,
    /// An approval trail has another protocol.
    TrailProtocol,
    /// Two approval trails are for one record.
    RepeatedTrail,
}

/// Why the inputs give no report, and the value at fault.
#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
#[error("{message}")]
pub struct Error {
    code: ErrorCode,
    message: String,
}

impl Error {
    pub(crate) fn new(code: ErrorCode, message: impl Into<String>) -> Self {
        Self {
            code,
            message: message.into(),
        }
    }

    /// The kind of the cause.
    #[must_use]
    pub const fn code(&self) -> ErrorCode {
        self.code
    }
}
