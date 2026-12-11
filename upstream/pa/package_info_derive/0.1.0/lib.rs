use package_info::PackageInfo;
use package_info_derive::PackageInfo as DerivePackageInfo;

#[derive(DerivePackageInfo)]
pub struct Build;

#[derive(DerivePackageInfo)]
pub enum Tagged<T>
where
    T: Copy,
{
    Value(T),
}

pub fn build_and_version() -> (Option<String>, Option<String>) {
    (Build::name(), Tagged::<u8>::version())
}
