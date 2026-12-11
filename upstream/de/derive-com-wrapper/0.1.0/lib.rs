#![cfg(windows)]

extern crate com_wrapper;
#[macro_use]
extern crate derive_com_wrapper;
extern crate winapi;
extern crate wio;

use winapi::um::unknwnbase::IUnknown;
use wio::com::ComPtr;

#[derive(ComWrapper)]
#[com(debug)]
pub struct Named {
    pub pointer: ComPtr<IUnknown>,
}

#[derive(ComWrapper)]
pub struct Tuple(pub ComPtr<IUnknown>);
