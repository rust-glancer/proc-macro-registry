use monostate::MustBe as Exact;

pub type Enabled = Exact!(true);
pub type Disabled = Exact!(false);
pub type Empty = Exact!("");

const _: fn(Enabled) -> monostate::MustBeBool<true> = |value| value;
const _: fn(Disabled) -> monostate::MustBeBool<false> = |value| value;
