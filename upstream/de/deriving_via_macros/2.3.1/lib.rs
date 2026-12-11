use deriving_via_macros::DerivingVia;

#[derive(DerivingVia)]
#[deriving(Display, From, Clone, Debug, Hash)]
pub struct UserId(pub u64);

#[derive(DerivingVia)]
pub struct Inner(pub u64);

#[derive(DerivingVia)]
#[deriving(Display(via: u64))]
pub struct Outer {
    pub value: Inner,
}
