//! zwave-js-ui service backend — Z-Wave JS UI bridge.
//!
//! Implements `ServiceBackend` so the generic `service.*` tools
//! (deploy/backup/restore/configure/status/connect/sync) drive zwave-js-ui. No
//! `#[orca_tool]`s — the only orca dep is `plugin-toolkit`. Modeled on the
//! nfs StorageBackend. See orca/docs/PLUGIN-PROGRAM.md.
#![allow(clippy::disallowed_types)]

use plugin_toolkit::service::{Runtime, ServiceBackend, ServiceCapability};

/// zwave-js-ui backend. Holds only the provider name; per-instance address/creds
/// come from the instance id and `Routes` the generic `service.*` tools hand each op.
#[derive(Debug, Clone)]
pub struct ZwaveJsUiBackend {
    provider: &'static str,
}

impl ZwaveJsUiBackend {
    pub fn new(provider: &'static str) -> Self {
        Self { provider }
    }
}

impl ServiceBackend for ZwaveJsUiBackend {
    fn provider(&self) -> &str {
        self.provider
    }

    /// Runtimes zwave-js-ui can be placed on. `service.deploy` hands the
    /// `workload_spec` to a matching deploy target — this backend never
    /// drives pct/docker itself (that mechanic lives in the deploy-target domain).
    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc]
    }

    fn capabilities(&self) -> Vec<ServiceCapability> {
        vec![
            ServiceCapability::Deploy,
            ServiceCapability::Backup,
            ServiceCapability::Restore,
            ServiceCapability::Configure,
            ServiceCapability::Status,
        ]
    }

    fn default_port(&self) -> u16 {
        8091
    }

    /// In-workload paths holding config/data. This is ALL zwave-js-ui declares for
    /// backup — the generic pluggable backup (tar for containers/LXC, PBS for
    /// Proxmox guests when available) snapshots these. No backup/restore code
    /// here; those are inherited from ServiceBackend's defaults.
    fn data_paths(&self) -> Vec<String> {
        vec!["/config".to_string()]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn declares_provider() {
        let b = ZwaveJsUiBackend::new("zwave-js-ui");
        assert_eq!(b.provider(), "zwave-js-ui");
    }
}
