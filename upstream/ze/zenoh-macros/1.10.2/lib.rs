use zenoh::key_expr::format::{ke, kedefine, keformat, kewrite};
use zenoh::key_expr::{keyexpr, nonwild_keyexpr, OwnedKeyExpr};
use zenoh_macros::{
    internal_or_unstable, internal_trait, nonwild_ke, pub_visibility_if_internal,
    rustc_version_release, unstable, unstable_doc,
};

kedefine!(pub users: "user/${name:*}");

pub fn make_path() -> zenoh::Result<OwnedKeyExpr> {
    let mut formatter = users::formatter();
    kewrite!(formatter, name = "alice")?;
    keformat!(formatter, name = "bob")
}

pub const STATIC: &keyexpr = ke!("user/alice");
pub const NONWILD: &nonwild_keyexpr = nonwild_ke!("user/alice");
pub const COMPILER: (&str, &str) = rustc_version_release!();

pub struct Data;

trait Internal {
    fn get(&self) -> u32;
}

#[internal_trait]
impl Internal for Data {
    fn get(&self) -> u32 {
        12
    }
}

#[unstable_doc]
pub fn documented() {}

#[unstable]
pub fn optional() {}

#[internal_or_unstable]
struct Gated;

#[pub_visibility_if_internal]
fn internal_access() {}

#[test]
fn caller_can_use_generated_key_and_trait_apis() {
    let _: users::Parsed<'_> = users::parse(STATIC).unwrap();
    let _: OwnedKeyExpr = make_path().unwrap();
    assert_eq!(Data.get(), 12);
    internal_access();
}

#[zenoh_macros::internal]
pub(crate) struct Local;

#[cfg(feature = "internal")]
fn use_internal_gate() {
    let _: Local = Local;
}
