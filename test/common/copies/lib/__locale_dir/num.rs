//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/num.h

use crate::lib::__iterator::istreambuf_iterator::istreambuf_iterator_i8;
use crate::lib::__locale_dir::locale::locale_facet;
use crate::lib::ios::ios_base;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct num_get_i8 {
    pub base: locale_facet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct num_get_i8_vtable {
    pub destroy: unsafe extern "C" fn(*mut num_get_i8),
    pub delete: unsafe extern "C" fn(*mut num_get_i8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut num_get_i8),
    pub do_get: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut bool) -> usize,
    pub do_get_2: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut isize) -> usize,
    pub do_get_3: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut i64) -> usize,
    pub do_get_4: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut u16) -> usize,
    pub do_get_5: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut u32) -> usize,
    pub do_get_6: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut usize) -> usize,
    pub do_get_7: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut u64) -> usize,
    pub do_get_8: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut f32) -> usize,
    pub do_get_9: unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut f64) -> usize,
    pub do_get_10:
        unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut rt::f80) -> usize,
    pub do_get_11:
        unsafe extern "C" fn(*const num_get_i8, usize, usize, *mut ios_base, *mut u32, *mut *mut rt::c_void) -> usize,
}

impl num_get_i8 {
    #[inline]
    pub unsafe fn get_usize_ref(
        this: *const Self,
        __b: istreambuf_iterator_i8,
        __e: istreambuf_iterator_i8,
        __iob: *mut ios_base,
        __err: *mut u32,
        __v: *mut usize,
    ) -> istreambuf_iterator_i8 {
        rt::same_bytes(((**(this as *const *const num_get_i8_vtable)).do_get_6)(
            this,
            rt::same_bytes(__b),
            rt::same_bytes(__e),
            __iob,
            __err,
            __v,
        ))
    }
}
