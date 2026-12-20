// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__filesystem/path.h

use crate::imports::{__compare, __extension, __filename, __root_directory};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::string::string;
use crate::test_::common::copies::lib::iomanip::{op_shl_char_traits_i8_0, quoted_i8_char_traits_i8_allocator_i8};
#[cfg(feature = "unittests")]
use crate::imports::{__parent_path, __stem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __is_pathable_char_array_i8_ptr_i8_ptr_i8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_24a3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_e906b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __is_pathable_char_array_const_i8_ptr_const_i8_ptr_i8_1 {
    pub _empty: u8,
}

impl __is_pathable_char_array_i8_ptr_i8_ptr_i8_1 {
    #[inline]
    pub unsafe fn __range_begin(__b: *const i8) -> *const i8 { __b }
}

impl filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_24a3b {
    #[inline]
    pub unsafe fn __range_begin(__b: *const i8) -> *const i8 { __b }
}

impl filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_e906b {
    #[inline]
    pub unsafe fn __range_begin(__b: *const i8) -> *const i8 { __b }
}

impl __is_pathable_char_array_const_i8_ptr_const_i8_ptr_i8_1 {
    #[inline]
    pub unsafe fn __range_begin(__b: *const i8) -> *const i8 { __b }
}

impl __is_pathable_char_array_i8_ptr_i8_ptr_i8_1 {
    #[inline]
    pub unsafe fn __range_end(__b: *const i8) -> *const i8 {
        let sentinel: i8 = 0;
        let mut e = __b;
        while *e != sentinel {
            e = e.add(1);
        }
        e
    }
}

impl filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_24a3b {
    #[inline]
    pub unsafe fn __range_end(__b: *const i8) -> *const i8 {
        let sentinel: i8 = 0;
        let mut e = __b;
        while *e != sentinel {
            e = e.add(1);
        }
        e
    }
}

impl filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_e906b {
    #[inline]
    pub unsafe fn __range_end(__b: *const i8) -> *const i8 {
        let sentinel: i8 = 0;
        let mut e = __b;
        while *e != sentinel {
            e = e.add(1);
        }
        e
    }
}

impl __is_pathable_char_array_const_i8_ptr_const_i8_ptr_i8_1 {
    #[inline]
    pub unsafe fn __range_end(__b: *const i8) -> *const i8 {
        let sentinel: i8 = 0;
        let mut e = __b;
        while *e != sentinel {
            e = e.add(1);
        }
        e
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _PathCVT_i8 {
    pub _empty: u8,
}

impl _PathCVT_i8 {
    #[inline]
    pub unsafe fn __append_range_const_i8_ptr(__dest: *mut string, __b: *const i8, __e: *const i8) {
        string::append_const_i8_ptr_0(__dest, __b, __e);
    }

    #[inline]
    pub unsafe fn __append_source_i8_ptr(__dest: *mut string, __s: *mut i8) {
        Self::__append_range_const_i8_ptr(
            __dest,
            __is_pathable_char_array_i8_ptr_i8_ptr_i8_1::__range_begin(__s),
            __is_pathable_char_array_i8_ptr_i8_ptr_i8_1::__range_end(__s),
        );
    }

    #[inline]
    pub unsafe fn filesystem___append_source_i8_array_string_ref_i8_array_ref_282_43b2e(
        __dest: *mut string,
        __s: *const [i8; 6],
    ) {
        Self::__append_range_const_i8_ptr(
            __dest,
            filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_24a3b::__range_begin(__s as *const i8),
            filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_24a3b::__range_end(__s as *const i8),
        );
    }

    #[inline]
    pub unsafe fn filesystem___append_source_i8_array_string_ref_i8_array_ref_282_f951c(
        __dest: *mut string,
        __s: *const [i8; 8],
    ) {
        Self::__append_range_const_i8_ptr(
            __dest,
            filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_e906b::__range_begin(__s as *const i8),
            filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_e906b::__range_end(__s as *const i8),
        );
    }

    #[inline]
    pub unsafe fn __append_source_const_i8_ptr(__dest: *mut string, __s: *const i8) {
        Self::__append_range_const_i8_ptr(
            __dest,
            __is_pathable_char_array_const_i8_ptr_const_i8_ptr_i8_1::__range_begin(__s),
            __is_pathable_char_array_const_i8_ptr_const_i8_ptr_i8_1::__range_end(__s),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct path {
    pub __pn_: string,
}

impl rt::Destroy for path {
    #[inline(always)]
    unsafe fn destroy(this: *mut path) { path::dtor(this) }
}

impl path {
    pub const preferred_separator: i8 = b'/' as i8;
}

pub type path_format = u8;
impl path {
    pub const auto_format: path_format = 0;
    pub const native_format: path_format = 1;
    pub const generic_format: path_format = 2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { string::ctor(&raw mut (*this).__pn_); }

    #[inline]
    pub unsafe fn filesystem_ctor_path_ref_0a18a(this: *mut Self, __p: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).__pn_, &raw const (*__p).__pn_);
    }

    #[inline]
    pub unsafe fn filesystem_ctor_path_ref_ca1c9(this: *mut Self, __p: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__pn_, &raw mut (*__p).__pn_);
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, __s: *mut string, p2: path_format) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).__pn_, __s);
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_void(this: *mut Self, __src: *const *mut i8, p2: path_format) {
        string::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source_i8_ptr(&raw mut (*this).__pn_, *__src);
    }

    #[inline]
    pub unsafe fn filesystem_ctor_i8_array_void_i8_array_ref_format_406_ea4eb(
        this: *mut Self,
        __src: *const [i8; 6],
        p2: path_format,
    ) {
        string::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::filesystem___append_source_i8_array_string_ref_i8_array_ref_282_43b2e(
            &raw mut (*this).__pn_,
            __src,
        );
    }

    #[inline]
    pub unsafe fn filesystem_ctor_i8_array_void_i8_array_ref_format_406_2740c(
        this: *mut Self,
        __src: *const [i8; 8],
        p2: path_format,
    ) {
        string::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::filesystem___append_source_i8_array_string_ref_i8_array_ref_282_f951c(
            &raw mut (*this).__pn_,
            __src,
        );
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_void(this: *mut Self, __src: *const *const i8, p2: path_format) {
        string::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source_const_i8_ptr(&raw mut (*this).__pn_, *__src);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).__pn_); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).__pn_, &raw mut (*__p).__pn_);
        this
    }

    #[inline]
    pub unsafe fn op_div_assign(this: *mut Self, __p: *const Self) -> *mut Self {
        if Self::is_absolute(__p) {
            string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).__pn_, &raw const (*__p).__pn_);
            return this;
        }
        if Self::has_filename(this) {
            string::op_add_assign(&raw mut (*this).__pn_, Self::preferred_separator);
        }
        string::op_add_assign_string_ref(&raw mut (*this).__pn_, Self::native(__p));
        this
    }
}

#[inline]
pub unsafe fn op_eq(__lhs: *const path, __rhs: *const path) -> bool {
    __compare(__lhs, string::to_string_view(&raw const (*__rhs).__pn_)) == 0
}

#[inline]
pub unsafe fn op_div(ret: *mut path, __lhs: *const path, __rhs: *const path) {
    path::filesystem_ctor_path_ref_0a18a(ret, __lhs);
    let ___result = rt::guard(ret);
    path::op_div_assign(ret, __rhs);
    ___result.forget();
}

impl path {
    // native format observers
    #[inline]
    pub unsafe fn native(this: *const Self) -> *const string { &raw const (*this).__pn_ }

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { string::c_str(&raw const (*this).__pn_) }

    #[inline]
    pub unsafe fn string(ret: *mut string, this: *const Self) {
        string::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).__pn_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parent_path(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), __parent_path(this), rt::zeroed!(allocator_i8));
            Self::ctor_string_ref(ret, t_1.live(), Self::auto_format);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn stem(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), __stem(this), rt::zeroed!(allocator_i8));
            Self::ctor_string_ref(ret, t_1.live(), Self::auto_format);
        }
    }

    #[inline]
    pub unsafe fn extension(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, string);
            string::ctor_string_view_0(t_1.p(), __extension(this), rt::zeroed!(allocator_i8));
            Self::ctor_string_ref(ret, t_1.live(), Self::auto_format);
        }
    }

    // query
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { string::empty(&raw const (*this).__pn_) }

    #[inline]
    pub unsafe fn has_root_directory(this: *const Self) -> bool { !__root_directory(this).__Cr_empty_const_13357() }

    #[inline]
    pub unsafe fn has_filename(this: *const Self) -> bool { !__filename(this).__Cr_empty_const_13357() }

    #[inline]
    pub unsafe fn is_absolute(this: *const Self) -> bool { Self::has_root_directory(this) }

    #[inline]
    pub unsafe fn is_relative(this: *const Self) -> bool { !Self::is_absolute(this) }
}

#[inline]
pub unsafe fn op_shl_i8_char_traits_i8(__os: *mut ostream, __p: *const path) -> *mut ostream {
    op_shl_char_traits_i8_0(__os, &quoted_i8_char_traits_i8_allocator_i8(path::native(__p), b'"' as i8, 92));
    __os
}
