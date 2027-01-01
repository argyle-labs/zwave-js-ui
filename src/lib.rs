use plugin_toolkit::service::{Runtime, ServiceBackend};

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

    fn runtimes(&self) -> Vec<Runtime> {
        vec![Runtime::Docker, Runtime::Podman, Runtime::Lxc]
    }

    fn default_port(&self) -> u16 {
        8091
    }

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
        assert_eq!(b.default_port(), 8091);
    }
}
