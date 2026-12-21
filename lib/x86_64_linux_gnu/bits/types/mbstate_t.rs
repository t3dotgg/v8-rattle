// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/__mbstate_t.h

use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: MbstateTUnion,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MbstateTUnion {
    pub __wch: u32,
}

impl MbstateTUnion {
    #[inline(always)]
    pub unsafe fn __wchb(&self) -> Ptr<[i8; 4]> { Ptr::new(&raw const self.__wch as *mut [i8; 4]) }
}
