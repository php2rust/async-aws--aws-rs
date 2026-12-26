//! `ListMessageMoveTasksResultEntry`.
//!
//! Upstream: async-aws/sqs src/ValueObject/ListMessageMoveTasksResultEntry.php

/// `ListMessageMoveTasksResultEntry`.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ListMessageMoveTasksResultEntry {
    /// `TaskHandle`.
    pub task_handle: Option<String>,
    /// `Status`.
    pub status: Option<String>,
    /// `SourceArn`.
    pub source_arn: Option<String>,
    /// `DestinationArn`.
    pub destination_arn: Option<String>,
    /// `MaxNumberOfMessagesPerSecond`.
    pub max_number_of_messages_per_second: Option<i64>,
    /// `ApproximateNumberOfMessagesMoved`.
    pub approximate_number_of_messages_moved: Option<i64>,
    /// `ApproximateNumberOfMessagesToMove`.
    pub approximate_number_of_messages_to_move: Option<i64>,
    /// `FailureReason`.
    pub failure_reason: Option<String>,
    /// `StartedTimestamp`.
    pub started_timestamp: Option<i64>,
}

impl ListMessageMoveTasksResultEntry {
    /// `getApproximateNumberOfMessagesMoved()`.
    #[must_use]
    pub const fn get_approximate_number_of_messages_moved(&self) -> Option<i64> {
        self.approximate_number_of_messages_moved
    }

    /// `getApproximateNumberOfMessagesToMove()`.
    #[must_use]
    pub const fn get_approximate_number_of_messages_to_move(&self) -> Option<i64> {
        self.approximate_number_of_messages_to_move
    }

    /// `getDestinationArn()`.
    #[must_use]
    pub fn get_destination_arn(&self) -> Option<&str> {
        self.destination_arn.as_deref()
    }

    /// `getFailureReason()`.
    #[must_use]
    pub fn get_failure_reason(&self) -> Option<&str> {
        self.failure_reason.as_deref()
    }

    /// `getMaxNumberOfMessagesPerSecond()`.
    #[must_use]
    pub const fn get_max_number_of_messages_per_second(&self) -> Option<i64> {
        self.max_number_of_messages_per_second
    }

    /// `getSourceArn()`.
    #[must_use]
    pub fn get_source_arn(&self) -> Option<&str> {
        self.source_arn.as_deref()
    }

    /// `getStartedTimestamp()`.
    #[must_use]
    pub const fn get_started_timestamp(&self) -> Option<i64> {
        self.started_timestamp
    }

    /// `getStatus()`.
    #[must_use]
    pub fn get_status(&self) -> Option<&str> {
        self.status.as_deref()
    }

    /// `getTaskHandle()`.
    #[must_use]
    pub fn get_task_handle(&self) -> Option<&str> {
        self.task_handle.as_deref()
    }
}
