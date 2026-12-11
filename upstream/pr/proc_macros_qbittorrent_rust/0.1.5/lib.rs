#[derive(proc_macros_qbittorrent_rust::Builder)]
pub struct Options {
    pub label: Option<String>,
    pub limit: Option<u64>,
}

#[proc_macros_qbittorrent_rust::experimental]
pub fn experimental() {}

#[proc_macros_qbittorrent_rust::requires_hash]
pub fn requires_hash() {}

#[proc_macros_qbittorrent_rust::requires_mult_hashes]
pub fn requires_mult_hashes() {}

#[proc_macros_qbittorrent_rust::requires_id]
pub fn requires_id() {}
