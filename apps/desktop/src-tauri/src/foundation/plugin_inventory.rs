//! PP-4 Slice 5 installed-plugin inventory commands.
//!
//! Renderer requests accept only schema version, opaque IDs/cursors, and fixed
//! filter enums. Feature-enabled builds run one bounded worker with cooperative
//! cancellation and stale-generation fencing over storage and the Windows
//! read-only adapter. Default builds link no adapter and return fixed
//! unavailable/disabled envelopes. Paths, registry/environment values, file
//! identities, raw metadata, and raw OS errors never leave native code.

#[cfg(feature = "plugin-inventory")]
mod host;
mod projection;
mod request;
#[cfg(all(test, feature = "plugin-inventory"))]
mod shutdown_tests;
#[cfg(test)]
mod tests;

use super::clock::Clock;
use super::command::{CommandEnvelope, CommandRuntime};
use super::errors::{AppError, DiagnosticCode, ErrorCode};
use fruitboard_storage::Database;
use serde_json::Value;
use std::path::PathBuf;
#[cfg(feature = "plugin-inventory")]
use std::sync::RwLock;
use std::sync::{Arc, Mutex};

pub(crate) use projection::{
    AddPluginSearchFolderResponse, CancelPluginInventoryRefreshResponse,
    ClearPluginInventoryResponse, GetPluginInventoryResponse, RefreshPluginInventoryResponse,
    RemovePluginSearchFolderResponse,
};
pub(crate) use request::decode_refresh_request;

#[cfg(not(feature = "plugin-inventory"))]
fn disabled() -> AppError {
    AppError::new(
        ErrorCode::Unavailable,
        DiagnosticCode::PluginInventoryDisabled,
    )
}

#[cfg(feature = "plugin-inventory")]
fn shutdown_refused() -> AppError {
    AppError::new(
        ErrorCode::Internal,
        DiagnosticCode::PluginInventoryWorkerFailed,
    )
}

pub(crate) struct Service {
    #[cfg(feature = "plugin-inventory")]
    host: host::Host,
    #[cfg(feature = "plugin-inventory")]
    shutdown: RwLock<bool>,
    #[cfg(not(feature = "plugin-inventory"))]
    _disabled: (),
}

impl Service {
    pub(crate) fn new(database: Arc<Mutex<Database>>, clock: Arc<dyn Clock>) -> Self {
        #[cfg(feature = "plugin-inventory")]
        {
            Self {
                host: host::Host::new(database, clock),
                shutdown: RwLock::new(false),
            }
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            let _ = (database, clock);
            Self { _disabled: () }
        }
    }

    #[cfg(all(test, feature = "plugin-inventory"))]
    pub(crate) fn with_source(
        database: Arc<Mutex<Database>>,
        clock: Arc<dyn Clock>,
        source: Arc<dyn host::DiscoverySource>,
    ) -> Self {
        Self {
            host: host::Host::with_source(database, clock, source),
            shutdown: RwLock::new(false),
        }
    }

    pub(crate) fn ensure_enabled(&self) -> Result<(), AppError> {
        #[cfg(feature = "plugin-inventory")]
        {
            let shutdown = self
                .shutdown
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if *shutdown {
                return Err(shutdown_refused());
            }
            Ok(())
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            Err(disabled())
        }
    }

    pub(crate) fn get(
        &self,
        request: request::GetPluginInventoryRequest,
    ) -> Result<GetPluginInventoryResponse, AppError> {
        #[cfg(feature = "plugin-inventory")]
        {
            self.host.get(request)
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            let _ = request;
            Err(disabled())
        }
    }

    pub(crate) fn refresh(&self) -> Result<RefreshPluginInventoryResponse, AppError> {
        #[cfg(feature = "plugin-inventory")]
        {
            self.host.refresh()
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            Err(disabled())
        }
    }

    pub(crate) fn cancel(
        &self,
        request: request::CancelPluginInventoryRefreshRequest,
    ) -> Result<CancelPluginInventoryRefreshResponse, AppError> {
        #[cfg(feature = "plugin-inventory")]
        {
            self.host.cancel(request)
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            let _ = request;
            Err(disabled())
        }
    }

    pub(crate) fn clear(&self) -> Result<ClearPluginInventoryResponse, AppError> {
        #[cfg(feature = "plugin-inventory")]
        {
            let shutdown = self
                .shutdown
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if *shutdown {
                return Err(shutdown_refused());
            }
            self.host.clear()
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            Err(disabled())
        }
    }

    pub(crate) fn add_search_folder(
        &self,
        selection: Option<PathBuf>,
    ) -> Result<AddPluginSearchFolderResponse, AppError> {
        #[cfg(feature = "plugin-inventory")]
        {
            let shutdown = self
                .shutdown
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if *shutdown {
                return Err(shutdown_refused());
            }
            self.host.add_search_folder(selection)
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            let _ = selection;
            Err(disabled())
        }
    }

    pub(crate) fn remove_search_folder(
        &self,
        request: request::RemovePluginSearchFolderRequest,
    ) -> Result<RemovePluginSearchFolderResponse, AppError> {
        #[cfg(feature = "plugin-inventory")]
        {
            let shutdown = self
                .shutdown
                .read()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            if *shutdown {
                return Err(shutdown_refused());
            }
            self.host.remove_search_folder(request)
        }
        #[cfg(not(feature = "plugin-inventory"))]
        {
            let _ = request;
            Err(disabled())
        }
    }

    pub(crate) fn shutdown(&self) {
        #[cfg(feature = "plugin-inventory")]
        {
            let mut shutdown = self
                .shutdown
                .write()
                .unwrap_or_else(std::sync::PoisonError::into_inner);
            *shutdown = true;
            self.host.shutdown();
        }
    }

    #[cfg(all(test, feature = "plugin-inventory"))]
    pub(crate) fn wait_for_idle(&self, timeout: std::time::Duration) -> bool {
        self.host.wait_for_idle(timeout)
    }
}

pub(crate) fn preflight_add_plugin_search_folder(
    service: &Service,
    request: Option<Value>,
) -> Result<(), AppError> {
    request::decode_add_request(request)?;
    service.ensure_enabled()
}

pub(crate) fn handle_get_plugin_inventory(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<GetPluginInventoryResponse> {
    commands.execute("get_plugin_inventory", || {
        let request = request::decode_get_request(request)?;
        service.get(request)
    })
}

#[cfg(test)]
pub(crate) fn handle_refresh_plugin_inventory(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<RefreshPluginInventoryResponse> {
    commands.execute("refresh_plugin_inventory", || {
        request::decode_refresh_request(request)?;
        service.refresh()
    })
}

pub(crate) fn handle_cancel_plugin_inventory_refresh(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<CancelPluginInventoryRefreshResponse> {
    commands.execute("cancel_plugin_inventory_refresh", || {
        let request = request::decode_cancel_request(request)?;
        service.cancel(request)
    })
}

pub(crate) fn handle_clear_plugin_inventory(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<ClearPluginInventoryResponse> {
    commands.execute("clear_plugin_inventory", || {
        request::decode_clear_request(request)?;
        service.clear()
    })
}

pub(crate) fn handle_add_plugin_search_folder(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
    selection: Option<PathBuf>,
) -> CommandEnvelope<AddPluginSearchFolderResponse> {
    commands.execute("add_plugin_search_folder", || {
        request::decode_add_request(request)?;
        service.add_search_folder(selection)
    })
}

pub(crate) fn handle_remove_plugin_search_folder(
    commands: &CommandRuntime,
    service: &Service,
    request: Option<Value>,
) -> CommandEnvelope<RemovePluginSearchFolderResponse> {
    commands.execute("remove_plugin_search_folder", || {
        let request = request::decode_remove_request(request)?;
        service.remove_search_folder(request)
    })
}
