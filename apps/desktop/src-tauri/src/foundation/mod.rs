pub(crate) mod activity;
#[cfg(feature = "analysis-jobs")]
pub(crate) mod analysis_host;
pub(crate) mod board;
mod clock;
mod command;
mod errors;
pub(crate) mod genre;
mod identifiers;
mod jobs;
pub(crate) mod journal;
mod logging;
pub(crate) mod media_associations;
pub(crate) mod media_exports;
pub(crate) mod media_playback;
pub(crate) mod open_actions;
#[cfg(any(feature = "packaging-smoke", feature = "analysis-jobs"))]
mod packaged_parser;
#[cfg(feature = "packaging-smoke")]
pub(crate) mod packaging_smoke;
pub(crate) mod plugin_explorer;
pub(crate) mod plugin_inventory;
pub(crate) mod project_analysis;
pub(crate) mod project_details;
pub(crate) mod releases;
pub(crate) mod sample_check;
pub(crate) mod scan_console;
#[cfg(feature = "scan-console")]
pub(crate) mod scan_console_host;
#[cfg(feature = "packaging-smoke")]
pub(crate) mod shutdown_diagnostics;
pub(crate) mod tasks;
#[cfg(all(test, feature = "scan-console"))]
mod watcher_lifecycle;
#[cfg(all(feature = "scan-console", windows))]
pub(crate) mod watcher_supervisor;
#[cfg(all(test, feature = "scan-console", windows))]
mod watcher_supervisor_tests;

pub use command::{COMMAND_SCHEMA_VERSION, CommandEnvelope};
pub use errors::{ErrorCode, UserFacingError};
pub use identifiers::{IdGenerator, IdKind, OpaqueId, SystemIdGenerator};
pub use jobs::{JobProgressEvent, JobState, JobTracker, JobTransitionError};

pub(crate) use clock::{Clock, SystemClock};
pub(crate) use command::CommandRuntime;
pub(crate) use errors::{AppError, DiagnosticCode};
pub(crate) use logging::default_log_sink;

#[cfg(test)]
pub(crate) use logging::LogSink;

#[cfg(test)]
pub(crate) mod test_support;
