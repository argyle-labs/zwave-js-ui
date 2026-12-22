//! Dynamic (subprocess) entrypoint for the zwave-js-ui plugin.
//!
//! A single-facet `service` plugin: the [`Plugin`](plugin_toolkit::plugin::Plugin)
//! builder registers the [`ServiceBackend`] and emits all the wire dispatch, so
//! the plugin hand-writes no op strings and owns no runtime — it reaches orca
//! only through the socket.
plugin_toolkit::instrument::bootstrap!();

use plugin_toolkit::plugin::Plugin;
use zwave_js_ui::ZwaveJsUiBackend;

fn main() -> plugin_toolkit::anyhow::Result<()> {
    Plugin::named("zwave-js-ui")
        .version(env!("CARGO_PKG_VERSION"))
        .service(ZwaveJsUiBackend::new("zwave-js-ui"))
        .serve(&plugin_toolkit::tool_registry::INVENTORY_DISPATCHER)
}
