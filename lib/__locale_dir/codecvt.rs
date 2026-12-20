//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/codecvt.h

use crate::lib::__locale_dir::locale::locale_facet;
use crate::lib::x86_64_linux_gnu::bits::types::__mbstate_t::__mbstate_t;

// codecvt_base

#[repr(C)]
#[derive(Clone, Copy)]
pub struct codecvt_base {
    pub _empty: u8,
}

pub type codecvt_base_result = u32;
impl codecvt_base {
    pub const ok: codecvt_base_result = 0;
    pub const partial: codecvt_base_result = 1;
    pub const error: codecvt_base_result = 2;
    pub const noconv: codecvt_base_result = 3;
}

// template <> class codecvt<char, char, mbstate_t>

#[repr(C)]
#[derive(Clone, Copy)]
pub struct codecvt_i8_i8___mbstate_t {
    pub base: locale_facet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct codecvt_i8_i8___mbstate_t_vtable {
    pub destroy: unsafe extern "C" fn(*mut codecvt_i8_i8___mbstate_t),
    pub delete: unsafe extern "C" fn(*mut codecvt_i8_i8___mbstate_t),
    pub __on_zero_shared: unsafe extern "C" fn(*mut codecvt_i8_i8___mbstate_t),
    pub do_out: unsafe extern "C" fn(
        *const codecvt_i8_i8___mbstate_t,
        *mut __mbstate_t,
        *const i8,
        *const i8,
        *mut *const i8,
        *mut i8,
        *mut i8,
        *mut *mut i8,
    ) -> codecvt_base_result,
    pub do_in: unsafe extern "C" fn(
        *const codecvt_i8_i8___mbstate_t,
        *mut __mbstate_t,
        *const i8,
        *const i8,
        *mut *const i8,
        *mut i8,
        *mut i8,
        *mut *mut i8,
    ) -> codecvt_base_result,
    pub do_unshift: unsafe extern "C" fn(
        *const codecvt_i8_i8___mbstate_t,
        *mut __mbstate_t,
        *mut i8,
        *mut i8,
        *mut *mut i8,
    ) -> codecvt_base_result,
    pub do_encoding: unsafe extern "C" fn(*const codecvt_i8_i8___mbstate_t) -> i32,
    pub do_always_noconv: unsafe extern "C" fn(*const codecvt_i8_i8___mbstate_t) -> bool,
    pub do_length:
        unsafe extern "C" fn(*const codecvt_i8_i8___mbstate_t, *mut __mbstate_t, *const i8, *const i8, usize) -> i32,
    pub do_max_length: unsafe extern "C" fn(*const codecvt_i8_i8___mbstate_t) -> i32,
}

impl codecvt_i8_i8___mbstate_t {
    #[inline]
    pub unsafe fn always_noconv(this: *const Self) -> bool {
        ((**(this as *const *const codecvt_i8_i8___mbstate_t_vtable)).do_always_noconv)(this)
    }
}
