//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__locale_dir/ctype.h

use crate::lib::__locale_dir::locale::locale_facet;

#[inline]
pub unsafe fn __libcpp_isascii(__c: i32) -> bool { (__c & !0x7F) == 0 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ctype_i8 {
    pub base: locale_facet,
    pub __tab_: *const u16,
    pub __del_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ctype_i8_vtable {
    pub destroy: unsafe extern "C" fn(*mut ctype_i8),
    pub delete: unsafe extern "C" fn(*mut ctype_i8),
    pub __on_zero_shared: unsafe extern "C" fn(*mut ctype_i8),
    pub do_toupper: unsafe extern "C" fn(*const ctype_i8, i8) -> i8,
    pub do_toupper_2: unsafe extern "C" fn(*const ctype_i8, *mut i8, *const i8) -> *const i8,
    pub do_tolower: unsafe extern "C" fn(*const ctype_i8, i8) -> i8,
    pub do_tolower_2: unsafe extern "C" fn(*const ctype_i8, *mut i8, *const i8) -> *const i8,
    pub do_widen: unsafe extern "C" fn(*const ctype_i8, i8) -> i8,
    pub do_widen_2: unsafe extern "C" fn(*const ctype_i8, *const i8, *const i8, *mut i8) -> *const i8,
    pub do_narrow: unsafe extern "C" fn(*const ctype_i8, i8, i8) -> i8,
    pub do_narrow_2: unsafe extern "C" fn(*const ctype_i8, *const i8, *const i8, i8, *mut i8) -> *const i8,
}

impl ctype_i8 {
    #[inline]
    pub unsafe fn is(this: *const Self, __m: u16, __c: i8) -> bool {
        if __libcpp_isascii(__c as i32) { (*(*this).__tab_.offset(__c as isize) & __m) != 0 } else { false }
    }

    #[inline]
    pub unsafe fn tolower(this: *const Self, __c: i8) -> i8 {
        ((**(this as *const *const ctype_i8_vtable)).do_tolower)(this, __c)
    }

    #[inline]
    pub unsafe fn tolower_i8_ptr(this: *const Self, __low: *mut i8, __high: *const i8) -> *const i8 {
        ((**(this as *const *const ctype_i8_vtable)).do_tolower_2)(this, __low, __high)
    }

    #[inline]
    pub unsafe fn widen(this: *const Self, __c: i8) -> i8 {
        ((**(this as *const *const ctype_i8_vtable)).do_widen)(this, __c)
    }
}
