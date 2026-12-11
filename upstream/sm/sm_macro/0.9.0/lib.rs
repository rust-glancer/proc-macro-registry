sm::sm! {
    Turnstile {
        InitialStates { Locked }

        Push { Locked => Unlocked }
    }
}

pub fn unlock() -> bool {
    let machine = Turnstile::Machine::new(Turnstile::Locked);
    let variant = machine.transition(Turnstile::Push).as_enum();
    matches!(variant, Turnstile::Variant::UnlockedByPush(_))
}
