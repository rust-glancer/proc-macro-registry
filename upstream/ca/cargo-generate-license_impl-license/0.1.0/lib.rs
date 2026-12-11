use cargo_generate_license_impl_license::impl_license;

pub trait License {
    fn notice(&self, year: u32, name: &str, project: &str) -> String;
}

#[impl_license("notice.txt", YEAR, PROJECT, AUTHOR)]
pub struct Notice;
