use nvim_oxi_macros::OptsBuilder;

#[nvim_oxi::plugin]
fn example() -> nvim_oxi::Result<()> {
    Ok(())
}

#[derive(Clone, Default, OptsBuilder)]
struct Options {
    #[builder(mask)]
    mask: u64,
    #[builder(Into)]
    label: String,
    count: u8,
}

pub fn example_label() -> String {
    Options::builder().label("sample").count(1).build().label
}

#[cfg(feature = "harness")]
#[nvim_oxi::test(cmd = "set number")]
#[ignore]
fn editor_fixture() {
    assert_eq!(example_label(), "sample");
}
