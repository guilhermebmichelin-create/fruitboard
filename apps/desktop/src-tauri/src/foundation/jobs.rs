use super::identifiers::OpaqueId;
use serde::Serialize;
use std::fmt::{Display, Formatter};

/// Largest integer a JavaScript client can represent exactly in JSON.
const MAX_SAFE_PROGRESS_UNITS: u64 = 9_007_199_254_740_991;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum JobState {
    Queued,
    Running,
    CancellationRequested,
    Cancelled,
    Completed,
    Failed,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum JobTransitionError {
    InvalidTransition { from: JobState, to: JobState },
    InvalidProgress,
    ProgressOutOfRange,
}

impl Display for JobTransitionError {
    fn fmt(&self, formatter: &mut Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::InvalidTransition { from, to } => {
                write!(formatter, "job cannot move from {from:?} to {to:?}")
            }
            Self::InvalidProgress => formatter.write_str("job progress exceeds its total"),
            Self::ProgressOutOfRange => {
                formatter.write_str("job progress exceeds the safe integer range")
            }
        }
    }
}

impl std::error::Error for JobTransitionError {}

#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct JobProgressEvent {
    pub job_id: OpaqueId,
    pub correlation_id: OpaqueId,
    pub state: JobState,
    pub completed_units: u64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub total_units: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct JobTracker {
    job_id: OpaqueId,
    correlation_id: OpaqueId,
    state: JobState,
}

impl JobTracker {
    pub fn new(job_id: OpaqueId, correlation_id: OpaqueId) -> Self {
        Self {
            job_id,
            correlation_id,
            state: JobState::Queued,
        }
    }

    pub fn state(&self) -> JobState {
        self.state
    }

    pub fn start(&mut self) -> Result<(), JobTransitionError> {
        self.transition(&[JobState::Queued], JobState::Running)
    }

    pub fn request_cancellation(&mut self) -> Result<(), JobTransitionError> {
        if self.state == JobState::CancellationRequested {
            return Ok(());
        }
        self.transition(
            &[JobState::Queued, JobState::Running],
            JobState::CancellationRequested,
        )
    }

    pub fn acknowledge_cancellation(&mut self) -> Result<(), JobTransitionError> {
        self.transition(&[JobState::CancellationRequested], JobState::Cancelled)
    }

    pub fn complete(&mut self) -> Result<(), JobTransitionError> {
        self.transition(&[JobState::Running], JobState::Completed)
    }

    pub fn fail(&mut self) -> Result<(), JobTransitionError> {
        self.transition(&[JobState::Queued, JobState::Running], JobState::Failed)
    }

    pub fn progress(
        &self,
        completed_units: u64,
        total_units: Option<u64>,
    ) -> Result<JobProgressEvent, JobTransitionError> {
        if completed_units > MAX_SAFE_PROGRESS_UNITS
            || total_units.is_some_and(|total| total > MAX_SAFE_PROGRESS_UNITS)
        {
            return Err(JobTransitionError::ProgressOutOfRange);
        }
        if total_units.is_some_and(|total| completed_units > total) {
            return Err(JobTransitionError::InvalidProgress);
        }

        Ok(JobProgressEvent {
            job_id: self.job_id.clone(),
            correlation_id: self.correlation_id.clone(),
            state: self.state,
            completed_units,
            total_units,
        })
    }

    fn transition(
        &mut self,
        allowed_from: &[JobState],
        to: JobState,
    ) -> Result<(), JobTransitionError> {
        if !allowed_from.contains(&self.state) {
            return Err(JobTransitionError::InvalidTransition {
                from: self.state,
                to,
            });
        }
        self.state = to;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::foundation::identifiers::{IdGenerator, IdKind};
    use crate::foundation::test_support::FakeIdGenerator;
    use serde_json::json;

    fn tracker() -> JobTracker {
        let ids = FakeIdGenerator::new(1);
        JobTracker::new(ids.next_id(IdKind::Job), ids.next_id(IdKind::Correlation))
    }

    fn assert_transition_rejected(
        job: &mut JobTracker,
        to: JobState,
        transition: fn(&mut JobTracker) -> Result<(), JobTransitionError>,
    ) {
        let from = job.state();
        assert_eq!(
            transition(job),
            Err(JobTransitionError::InvalidTransition { from, to })
        );
        assert_eq!(job.state(), from);
    }

    fn assert_terminal_transitions_rejected(job: &mut JobTracker) {
        assert_transition_rejected(job, JobState::Running, JobTracker::start);
        assert_transition_rejected(
            job,
            JobState::CancellationRequested,
            JobTracker::request_cancellation,
        );
        assert_transition_rejected(
            job,
            JobState::Cancelled,
            JobTracker::acknowledge_cancellation,
        );
        assert_transition_rejected(job, JobState::Completed, JobTracker::complete);
        assert_transition_rejected(job, JobState::Failed, JobTracker::fail);
    }

    #[test]
    fn follows_the_cooperative_cancellation_states() {
        let mut job = tracker();

        assert_eq!(job.state(), JobState::Queued);
        job.start().expect("queued job should start");
        assert_eq!(job.state(), JobState::Running);
        job.request_cancellation()
            .expect("running job should accept cancellation");
        assert_eq!(job.state(), JobState::CancellationRequested);
        job.request_cancellation()
            .expect("duplicate cancellation should be idempotent");
        job.acknowledge_cancellation()
            .expect("worker should acknowledge cancellation");
        assert_eq!(job.state(), JobState::Cancelled);
    }

    #[test]
    fn terminal_jobs_reject_cancellation_and_other_transitions() {
        let mut job = tracker();
        job.start().expect("queued job should start");
        job.complete().expect("running job should complete");

        assert_eq!(job.state(), JobState::Completed);
        assert_eq!(
            job.request_cancellation(),
            Err(JobTransitionError::InvalidTransition {
                from: JobState::Completed,
                to: JobState::CancellationRequested,
            })
        );
        assert!(job.fail().is_err());
    }

    #[test]
    fn serializes_only_coarse_progress_without_product_payloads() {
        let mut job = tracker();
        job.start().expect("queued job should start");
        let event = job
            .progress(2, Some(5))
            .expect("bounded progress should be valid");

        assert_eq!(
            serde_json::to_value(event).expect("progress should serialize"),
            json!({
                "jobId": "job_00000000000000000000000000000001",
                "correlationId": "correlation_00000000000000000000000000000002",
                "state": "running",
                "completedUnits": 2,
                "totalUnits": 5,
            })
        );
        assert_eq!(
            job.progress(6, Some(5)),
            Err(JobTransitionError::InvalidProgress)
        );
    }

    #[test]
    fn queued_job_accepts_cancellation_before_start_and_requires_acknowledgement() {
        let mut job = tracker();
        job.request_cancellation()
            .expect("queued job should accept cancellation");
        assert_eq!(job.state(), JobState::CancellationRequested);
        assert_transition_rejected(&mut job, JobState::Running, JobTracker::start);
        assert_transition_rejected(&mut job, JobState::Completed, JobTracker::complete);
        assert_transition_rejected(&mut job, JobState::Failed, JobTracker::fail);

        job.request_cancellation()
            .expect("duplicate cancellation should stay idempotent");
        job.acknowledge_cancellation()
            .expect("requested cancellation should be acknowledged");
        assert_eq!(job.state(), JobState::Cancelled);
        assert_terminal_transitions_rejected(&mut job);
    }

    #[test]
    fn failure_is_allowed_from_queued_or_running_but_not_after_cancellation_request() {
        let mut queued = tracker();
        assert_transition_rejected(&mut queued, JobState::Completed, JobTracker::complete);
        assert_transition_rejected(
            &mut queued,
            JobState::Cancelled,
            JobTracker::acknowledge_cancellation,
        );
        queued.fail().expect("queued job should fail");
        assert_eq!(queued.state(), JobState::Failed);
        assert_terminal_transitions_rejected(&mut queued);

        let mut running = tracker();
        running.start().expect("queued job should start");
        assert_transition_rejected(&mut running, JobState::Running, JobTracker::start);
        assert_transition_rejected(
            &mut running,
            JobState::Cancelled,
            JobTracker::acknowledge_cancellation,
        );
        running.fail().expect("running job should fail");
        assert_eq!(running.state(), JobState::Failed);
        assert_terminal_transitions_rejected(&mut running);

        let mut cancelling = tracker();
        cancelling
            .request_cancellation()
            .expect("queued job should accept cancellation");
        assert_transition_rejected(&mut cancelling, JobState::Failed, JobTracker::fail);
    }

    #[test]
    fn completed_jobs_reject_every_mutating_transition() {
        let mut job = tracker();
        job.start().expect("queued job should start");
        job.complete().expect("running job should complete");
        assert_eq!(job.state(), JobState::Completed);
        assert_terminal_transitions_rejected(&mut job);
    }

    #[test]
    fn progress_accepts_boundaries_and_omits_an_absent_total() {
        let mut job = tracker();
        let mut event = job
            .progress(0, None)
            .expect("open-ended progress should be valid");
        assert_eq!(event.state, JobState::Queued);
        assert!(event.total_units.is_none());
        assert_eq!(
            serde_json::to_value(&event).expect("progress should serialize"),
            json!({
                "jobId": "job_00000000000000000000000000000001",
                "correlationId": "correlation_00000000000000000000000000000002",
                "state": "queued",
                "completedUnits": 0,
            })
        );

        event = job
            .progress(0, Some(0))
            .expect("zero completed units out of zero should be valid");
        assert_eq!(
            serde_json::to_value(&event).expect("progress should serialize")["totalUnits"],
            0
        );

        event = job
            .progress(MAX_SAFE_PROGRESS_UNITS, Some(MAX_SAFE_PROGRESS_UNITS))
            .expect("maximum safe progress units matching the total should be valid");
        assert_eq!(event.completed_units, MAX_SAFE_PROGRESS_UNITS);
        assert_eq!(event.total_units, Some(MAX_SAFE_PROGRESS_UNITS));

        job.start().expect("queued job should start");
        job.complete().expect("running job should complete");
        let terminal = job
            .progress(5, Some(5))
            .expect("progress query should remain read-only after completion");
        assert_eq!(terminal.state, JobState::Completed);
        assert_eq!(job.state(), JobState::Completed);
        assert_eq!(
            job.progress(1, Some(0)),
            Err(JobTransitionError::InvalidProgress)
        );
    }

    #[test]
    fn serializes_every_job_state_as_snake_case() {
        for (state, expected) in [
            (JobState::Queued, "queued"),
            (JobState::Running, "running"),
            (JobState::CancellationRequested, "cancellation_requested"),
            (JobState::Cancelled, "cancelled"),
            (JobState::Completed, "completed"),
            (JobState::Failed, "failed"),
        ] {
            assert_eq!(
                serde_json::to_value(state).expect("job state should serialize"),
                json!(expected)
            );
        }
    }

    #[test]
    fn transition_errors_expose_fixed_plain_text_messages() {
        let invalid = JobTransitionError::InvalidTransition {
            from: JobState::Queued,
            to: JobState::Completed,
        };
        assert_eq!(
            invalid.to_string(),
            "job cannot move from Queued to Completed"
        );
        assert_eq!(
            JobTransitionError::InvalidProgress.to_string(),
            "job progress exceeds its total"
        );
        assert_eq!(
            JobTransitionError::ProgressOutOfRange.to_string(),
            "job progress exceeds the safe integer range"
        );
        fn assert_error<E: std::error::Error>() {}
        assert_error::<JobTransitionError>();
    }

    #[test]
    fn progress_rejects_values_beyond_the_safe_json_integer_range() {
        let job = tracker();
        let max_safe = 9_007_199_254_740_991u64;
        assert_eq!(max_safe, MAX_SAFE_PROGRESS_UNITS);
        for (completed, total) in [
            (max_safe + 1, None),
            (max_safe + 1, Some(max_safe + 1)),
            (0, Some(max_safe + 1)),
            (u64::MAX, None),
            (u64::MAX, Some(u64::MAX)),
        ] {
            assert_eq!(
                job.progress(completed, total),
                Err(JobTransitionError::ProgressOutOfRange),
                "completed={completed} total={total:?} must reject"
            );
        }
        assert!(job.progress(max_safe, None).is_ok());
        assert!(job.progress(max_safe, Some(max_safe)).is_ok());
        assert!(job.progress(0, Some(0)).is_ok());
    }
}
