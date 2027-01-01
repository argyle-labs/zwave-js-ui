plugin_toolkit::instrument::bootstrap!();
use plugin_toolkit::plugin::PluginServer;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    PluginServer::named("zwave-js-ui", plugin_toolkit::plugin_version!())
        .service(zwave_js_ui::ZwaveJsUiBackend::new("zwave-js-ui"))
        .serve()
}
