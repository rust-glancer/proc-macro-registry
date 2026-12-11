#![cfg(windows)]

use com_impl::{Refcount, VTable};
use winapi::ctypes::c_void;
use winapi::shared::winerror::{E_FAIL, E_NOTIMPL, HRESULT};
use winapi::um::objidlbase::{ISequentialStream, ISequentialStreamVtbl};

#[repr(C)]
#[derive(com_impl::ComImpl)]
#[interfaces(ISequentialStream)]
pub struct Stream<T: Copy> {
    table: VTable<ISequentialStreamVtbl>,
    count: Refcount,
    value: T,
}

impl<T: Copy> Stream<T> {
    pub fn allocate(value: T) -> *mut Self {
        Self::create_raw(value)
    }
}

#[derive_com_impl::com_impl]
unsafe impl<T> ISequentialStream for Stream<T>
where
    T: Copy,
{
    #[com_name = "Read"]
    #[panic(result = "E_FAIL")]
    unsafe fn read_bytes(
        &mut self,
        _buffer: *mut c_void,
        _length: u32,
        _read: *mut u32,
    ) -> HRESULT {
        let _ = self.value;
        E_NOTIMPL
    }

    #[com_name = "Write"]
    unsafe fn write_bytes(
        &mut self,
        _buffer: *const c_void,
        _length: u32,
        _written: *mut u32,
    ) -> HRESULT {
        E_NOTIMPL
    }
}
