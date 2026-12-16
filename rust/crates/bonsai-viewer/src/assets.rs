//! Static assets embedded in the binary (no external files at runtime).

pub const INDEX_HTML: &str = include_str!("assets/index.html");
pub const APP_JS: &str = include_str!("assets/app.js");
pub const APP_CSS: &str = include_str!("assets/app.css");
/// Vendored DAG layout library (`@dagrejs/dagre` 1.1.4, MIT — see
/// `assets/vendor/LICENSE-dagre.txt`). Served from the viewer's own origin so
/// there is no CDN fetch and the CSP stays `script-src 'self'`.
pub const DAGRE_JS: &str = include_str!("assets/vendor/dagre.min.js");
