#[cfg_attrs::cfg_attrs]
#[configure(all(), #[doc = "Visible when this condition holds."])]
pub enum State {
    Idle,
    Active {
        #[configure(all(), #[doc = "An active count."])]
        count: u32,
    },
}

#[cfg_attrs::cfg_attrs]
#[configure(all(), #[inline])]
pub fn verify() -> State {
    State::Active { count: 1 }
}
