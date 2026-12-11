use insta_fun_meta_macros::insta_fun_meta;

pub fn metadata() -> insta_fun::meta::SnapshotMetadata {
    insta_fun_meta!(label: "preview", retries: 2)
}
