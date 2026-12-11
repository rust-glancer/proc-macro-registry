pub struct Panel;
pub struct Label;

mod shared {
    use super::{Label, Panel};
    despatma::visitor!(Panel, Label);
}

mod mutable {
    use super::{Label, Panel};
    despatma::visitor_mut!(Panel, Label);
}
