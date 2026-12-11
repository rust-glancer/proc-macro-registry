use ext_trait::extension;

#[extension(pub trait CountExt)]
impl u32 {
    #[inline]
    fn tick(&self) -> u32 {
        *self + 1
    }
}

#[extension(pub(crate) trait ResultExt)]
impl<T, E> Result<T, E> {
    fn success(self) -> Option<T> {
        self.ok()
    }
}

pub fn run() -> Option<u32> {
    Ok::<_, ()>(1_u32.tick()).success()
}

#[extension(pub trait CloneOption)]
impl<T: Clone> Option<T> {
    fn duplicate(&self) -> Self {
        self.clone()
    }
}

pub fn duplicate(value: &Option<String>) -> Option<String> {
    value.duplicate()
}
