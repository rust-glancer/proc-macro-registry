use foreign_types::{ForeignType, foreign_type as wrap};

pub struct Raw;

unsafe fn release(_: *mut Raw) {}

unsafe fn duplicate(ptr: *mut Raw) -> *mut Raw {
    ptr
}

wrap! {
    #[doc = "A shared foreign handle."]
    pub unsafe type Handle: Send + Sync {
        type CType = Raw;
        fn drop = release;
        fn clone = duplicate;
    }

    pub unsafe type Buffer<'a, T> {
        type CType = Raw;
        type PhantomData = &'a T;
        fn drop = |ptr| release(ptr);
    }
}

impl HandleRef {
    pub fn code(&self) -> u32 {
        1
    }
}

pub fn inspect(handle: &Handle) -> *mut Raw {
    let _: &HandleRef = handle;
    let _: Handle = handle.clone();
    let _: u32 = handle.code();
    handle.as_ptr()
}

pub fn borrow_buffer<'a, 'b, T>(buf: &'a mut Buffer<'b, T>) -> &'a mut BufferRef<'b, T> {
    buf.as_mut()
}

#[cfg(feature = "check-negative")]
fn no_duplicate(buffer: &Buffer<'_, u8>) {
    let _ = Buffer::clone(buffer); // expected-error E0277
}
