//! The engine of the Bonsai plugin. The binary only reads its arguments, calls this library and prints.

mod guard;
mod progress;
mod server;
mod shell;

pub use guard::guard;
pub use progress::in_progress;
pub use server::{origin, serve};

/// The line that `bonsai health` prints: the version and the platform.
///
/// ```
/// assert!(bonsai::health().starts_with("bonsai "));
/// ```
pub fn health() -> String {
    format!(
        "bonsai {} {}-{}",
        env!("CARGO_PKG_VERSION"),
        std::env::consts::OS,
        std::env::consts::ARCH
    )
}
