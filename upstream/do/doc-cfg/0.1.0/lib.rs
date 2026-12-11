#![cfg_attr(feature = "unstable-doc-cfg", feature(doc_cfg))]

use doc_cfg::doc_cfg;

#[doc_cfg(any(unix, windows))]
pub fn list() -> &'static str {
    "available"
}

#[doc_cfg(unix)]
#[doc(cfg(feature = "portable"))]
pub struct Socket;

#[doc_cfg(any(unix, windows))]
#[doc(cfg(feature = "signature"))]
#[doc(cfg(feature = "message"))]
pub mod service {}

#[cfg(any(unix, windows))]
pub fn exercise() -> &'static str {
    list()
}
