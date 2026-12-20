// From build/linux/debian_bullseye_amd64-sysroot/usr/include/x86_64-linux-gnu/bits/types/__mbstate_t.h

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __mbstate_t {
    pub __count: i32,
    pub __value: __mbstate_t_Union,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __mbstate_t_Union {
    pub __wch: u32,
}

impl __mbstate_t_Union {
    #[inline(always)]
    pub unsafe fn __wchb(&self) -> *mut [i8; 4] { &raw const self.__wch as *mut [i8; 4] }
}
