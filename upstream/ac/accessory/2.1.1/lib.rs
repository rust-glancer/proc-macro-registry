#[derive(accessory::Accessors)]
pub struct Record<T> {
    #[access(get, get_mut, set)]
    value: T,
}

#[derive(accessory::Accessors)]
#[access(get, get_mut, set, defaults(get(prefix(read)), set(owned)))]
pub struct Settings {
    #[access(
        get(prefix(""), cp, vis(pub(crate))),
        get_mut(skip),
        set(suffix(later))
    )]
    count: u32,
    #[access(skip)]
    _secret: String,
}

#[derive(accessory::Accessors)]
pub struct Labels {
    #[access(get(as_ref, ty(&str)))]
    label: String,
}

pub fn check(settings: Settings, labels: &Labels) -> (u32, &str) {
    (settings.set_count_later(12).count(), labels.label())
}
