use st_map::StaticMap;

#[derive(StaticMap)]
pub struct BrowserData<T: Default> {
    pub chrome: T,
    pub safari: T,
}

pub fn map(flags: BrowserData<u32>) -> BrowserData<bool> {
    flags.map_value(|value| value > 1)
}

pub fn borrowed(flags: &BrowserData<bool>) -> impl Iterator<Item = (&'static str, &bool)> {
    flags.iter()
}

pub fn borrowed_mut(
    flags: &mut BrowserData<bool>,
) -> impl Iterator<Item = (&'static str, &mut bool)> {
    flags.iter_mut()
}

pub fn owned(flags: BrowserData<bool>) -> Vec<(&'static str, bool)> {
    flags.into_iter().collect()
}
