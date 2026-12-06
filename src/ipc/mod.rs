//! Local IPC between the tray service (daemon) and the window (UI): JSON lines over
//! loopback TCP. The daemon publishes `{port, token}` in `daemon.json`; every request must
//! carry the token so other local processes/web pages cannot drive the app.

pub mod client;
pub mod protocol;
pub mod server;
