use osmosis_macro::str16_local;

pub fn boot_label() {
    str16_local!(label = "boot");
    let _ = label;
}
