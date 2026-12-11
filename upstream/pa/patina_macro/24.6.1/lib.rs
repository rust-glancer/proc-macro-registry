extern crate alloc;

use patina::component::{FromHob, IntoService, component, params::Config};
use patina::error::Result;
use patina_smbios::service::SmbiosTableHeader;

#[derive(FromHob, zerocopy::FromBytes)]
#[repr(C)]
#[hob = "8BE4DF61-93CA-11D2-AA0D-00E098032B8C"]
pub struct Configuration(u32);

pub trait Observer {}

#[derive(IntoService)]
#[service(dyn Observer)]
pub struct Provider;

impl Observer for Provider {}

pub struct Example;

#[component]
impl Example {
    fn entry_point(self, _config: Config<u32>) -> Result<()> {
        Ok(())
    }
}

#[patina_macro::patina_test]
#[on(timer = 1_000_000)]
#[category(stress)]
fn firmware_case() -> Result<()> {
    Ok(())
}

#[derive(patina_macro::SmbiosRecord)]
#[smbios(record_type = 0x80)]
pub struct VendorRecord {
    pub header: SmbiosTableHeader,
    pub identifier: u32,
    #[string_pool]
    pub strings: alloc::vec::Vec<alloc::string::String>,
}
