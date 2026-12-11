use multiversion::target::{
    TargetFeatures, match_target, match_target_impl, selected_target, target_cfg, target_cfg_attr,
    target_cfg_attr_impl, target_cfg_f, target_cfg_f_impl, target_cfg_impl,
};
use multiversion::{inherit_target, multiversion, target};

#[target("aarch64")]
pub fn arm_path() {}

#[multiversion(targets("aarch64+neon"), dispatcher = "static")]
pub fn feature_state() -> (TargetFeatures, bool) {
    #[inherit_target]
    fn helper() -> bool {
        true
    }

    #[target_cfg(target_arch = "aarch64")]
    #[target_cfg_attr(unix, allow(dead_code))]
    fn arm_only() {}

    let needs_arm = target_cfg_f!(target_arch = "aarch64");
    let matched = match_target!("aarch64" => helper(), _ => false);
    (selected_target!(), needs_arm && matched)
}

#[target_cfg_impl(target_features = "", all())]
#[target_cfg_attr_impl(target_features = "", any(), allow(dead_code))]
pub fn baseline() -> bool {
    target_cfg_f_impl!(target_features = "", all()) && match_target_impl!("" _ => true)
}
