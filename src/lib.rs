//! zwave-js-ui service backend — Z-Wave JS UI bridge.
//!
//! Implements `ServiceBackend` so the generic `service.*` tools
//! (deploy/backup/restore/configure/status/connect/sync) drive zwave-js-ui. No
//! `#[orca_tool]`s — the only orca dep is `plugin-toolkit`. Modeled on the
//! nfs StorageBackend. See orca/docs/PLUGIN-PROGRAM.md.
#![allow(clippy::disallowed_types)]

use plugin_toolkit::service::{
    BoxFuture, Mount, Routes, Runtime, ServiceBackend, ServiceCapability, ServiceError,
    ServiceStatus, WorkloadSpec,
};

pub const ZWAVE_JS_UI_IMAGE: &str = "zwavejs/zwave-js-ui:11.25.2@sha256:ac4874a3cbea61c0c60002a8fd8ae05104cc8eb2eae91aa05bd184972aa06853";
pub const PORT: u16 = 8091;
pub const WS_PORT: u16 = 3000;
pub const STORE_DIR: &str = "/usr/src/app/store";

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
    /// `workload_spec` below to a matching deploy target — this backend never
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
        PORT
    }

    /// In-workload paths holding config/data. This is ALL zwave-js-ui declares for
    /// backup — the generic pluggable backup (tar for containers/LXC, PBS for
    /// Proxmox guests when available) snapshots these. No backup/restore code
    /// here; those are inherited from ServiceBackend's defaults.
    fn data_paths(&self) -> Vec<String> {
        vec![STORE_DIR.to_string()]
    }

    fn workload_spec<'a>(
        &'a self,
        runtime: Runtime,
        instance: &'a str,
        routes: &'a Routes,
    ) -> BoxFuture<'a, Result<WorkloadSpec, ServiceError>> {
        Box::pin(async move {
            match runtime {
                Runtime::Docker | Runtime::Podman => Ok(WorkloadSpec {
                    name: instance.to_string(),
                    image: Some(ZWAVE_JS_UI_IMAGE.to_string()),
                    env: Vec::new(),
                    mounts: vec![Mount::volume(format!("{instance}-store"), STORE_DIR)],
                    ports: vec![
                        format!("{}:{PORT}", routes.publish_port(PORT)),
                        format!("{WS_PORT}:{WS_PORT}"),
                    ],
                    loopback_publish: false,
                }),
                Runtime::Lxc | Runtime::Vm => Err(ServiceError::unimplemented(
                    "zwave-js-ui.workload_spec (lxc/vm)",
                )),
            }
        })
    }

    fn configure<'a>(
        &'a self,
        _instance: &'a str,
        _routes: &'a Routes,
        _config: &'a str,
    ) -> BoxFuture<'a, Result<(), ServiceError>> {
        // TODO: apply zwave-js-ui-specific config idempotently.
        Box::pin(async move { Err(ServiceError::unimplemented("zwave-js-ui.configure")) })
    }

    fn status<'a>(
        &'a self,
        _instance: &'a str,
        _routes: &'a Routes,
    ) -> BoxFuture<'a, Result<ServiceStatus, ServiceError>> {
        // TODO: real health/diagnostics.
        Box::pin(async move { Err(ServiceError::unimplemented("zwave-js-ui.status")) })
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

    #[tokio::test]
    async fn workload_spec_pins_image_ports_and_mounts() {
        let b = ZwaveJsUiBackend::new("zwave-js-ui");
        let spec = b
            .workload_spec(Runtime::Docker, "zwave-js-ui", &Routes::new())
            .await
            .unwrap();
        assert_eq!(spec.name, "zwave-js-ui");
        assert_eq!(spec.image.as_deref(), Some(ZWAVE_JS_UI_IMAGE));
        assert!(ZWAVE_JS_UI_IMAGE.contains("@sha256:"));
        assert_eq!(spec.ports, vec!["8091:8091", "3000:3000"]);
        let targets: Vec<&str> = spec.mounts.iter().map(|m| m.target.as_str()).collect();
        assert_eq!(targets, vec!["/usr/src/app/store"]);
        for m in &spec.mounts {
            assert_eq!(format!("{:?}", m.kind), "Volume", "{m:?}");
            assert_eq!(m.validation_error(), None);
        }
        let sources: Vec<&str> = spec.mounts.iter().map(|m| m.source.as_str()).collect();
        assert_eq!(sources, vec!["zwave-js-ui-store"]);
        assert_eq!(b.data_paths(), vec!["/usr/src/app/store"]);
    }

    #[tokio::test]
    async fn workload_spec_lxc_and_vm_are_not_yet_implemented() {
        let b = ZwaveJsUiBackend::new("zwave-js-ui");
        for runtime in [Runtime::Lxc, Runtime::Vm] {
            assert!(b
                .workload_spec(runtime, "zwave-js-ui", &Routes::new())
                .await
                .is_err());
        }
    }
}
