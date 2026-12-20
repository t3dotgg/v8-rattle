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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::imports::{__compare, __extension, __filename, __root_directory};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::iomanip::op_shl;
use crate::lib::string::basic_string;
use crate::test_::common::copies::lib::iomanip::quoted_i8_char_traits_i8_allocator_i8;
#[cfg(feature = "unittests")]
use crate::imports::{__parent_path, __stem};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __is_pathable_char_array<_Source, _DS = _Source> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(_Source, _DS)>,
}

pub type filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_24a3b = __is_pathable_char_array<[i8; 6], *mut i8>;

pub type filesystem___is_pathable_char_array_i8_array_i8_ptr_i8_1_e906b = __is_pathable_char_array<[i8; 8], *mut i8>;

impl<_Source: Copy, _DS: Copy> __is_pathable_char_array<_Source, _DS> {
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
    pub unsafe fn __append_range_const_i8_ptr(__dest: *mut basic_string<i8>, __b: *const i8, __e: *const i8) {
        <basic_string<i8>>::append_const_i8_ptr_0(__dest, __b, __e);
    }

    #[inline]
    pub unsafe fn __append_source_i8_ptr(__dest: *mut basic_string<i8>, __s: *mut i8) {
        Self::__append_range_const_i8_ptr(__dest, __s, <__is_pathable_char_array<*mut i8>>::__range_end(__s));
    }

    #[inline]
    pub unsafe fn __append_source<const N: usize>(__dest: *mut basic_string<i8>, __s: *const [i8; N]) {
        Self::__append_range_const_i8_ptr(
            __dest,
            __s as *const i8,
            __is_pathable_char_array::<[i8; N], *mut i8>::__range_end(__s as *const i8),
        );
    }

    #[inline]
    pub unsafe fn __append_source_const_i8_ptr(__dest: *mut basic_string<i8>, __s: *const i8) {
        Self::__append_range_const_i8_ptr(__dest, __s, <__is_pathable_char_array<*const i8>>::__range_end(__s));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct path {
    pub __pn_: basic_string<i8>,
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

    /// constructors and destructor
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { <basic_string<i8>>::ctor(&raw mut (*this).__pn_); }

    #[inline]
    pub unsafe fn filesystem_ctor_path_ref_0a18a(this: *mut Self, __p: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(&raw mut (*this).__pn_, &raw const (*__p).__pn_);
    }

    #[inline]
    pub unsafe fn filesystem_ctor_path_ref_ca1c9(this: *mut Self, __p: *mut Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).__pn_, &raw mut (*__p).__pn_);
    }

    #[inline]
    pub unsafe fn ctor_string_ref(this: *mut Self, __s: *mut basic_string<i8>, p2: path_format) {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(&raw mut (*this).__pn_, __s);
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_void(this: *mut Self, __src: *mut i8, p2: path_format) {
        <basic_string<i8>>::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source_i8_ptr(&raw mut (*this).__pn_, __src);
    }

    #[inline]
    pub unsafe fn ctor_i8_array_ref<const N: usize>(this: *mut Self, __src: *const [i8; N], p2: path_format) {
        <basic_string<i8>>::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source::<N>(&raw mut (*this).__pn_, __src);
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_void(this: *mut Self, __src: *const i8, p2: path_format) {
        <basic_string<i8>>::ctor(&raw mut (*this).__pn_);
        _PathCVT_i8::__append_source_const_i8_ptr(&raw mut (*this).__pn_, __src);
    }

    // #if _LIBCPP_HAS_LOCALIZATION
    // TODO Implement locale conversions.
    // template <class _Source, class = _EnableIfPathable<_Source, void> >
    // path(const _Source& __src, const locale& __loc, format = format::auto_format);
    // template <class _InputIt>
    // path(_InputIt __first, _InputIt _last, const locale& __loc,
    // format = format::auto_format);
    // #endif

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).__pn_); }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(&raw mut (*this).__pn_, &raw mut (*__p).__pn_);
        this
    }

    #[inline]
    pub unsafe fn op_div_assign(this: *mut Self, __p: *const Self) -> *mut Self {
        if Self::is_absolute(__p) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).__pn_, &raw const (*__p).__pn_);
            return this;
        }
        if Self::has_filename(this) {
            <basic_string<i8>>::op_add_assign(&raw mut (*this).__pn_, Self::preferred_separator);
        }
        <basic_string<i8>>::op_add_assign_string_ref(&raw mut (*this).__pn_, Self::native(__p));
        this
    }
}

#[inline]
pub unsafe fn op_eq(__lhs: *const path, __rhs: *const path) -> bool {
    __compare(__lhs, <basic_string<i8>>::to_string_view(&raw const (*__rhs).__pn_)) == 0
}

#[inline]
pub unsafe fn op_div(ret: *mut path, __lhs: *const path, __rhs: *const path) {
    path::filesystem_ctor_path_ref_0a18a(ret, __lhs);
    let _result = rt::guard(ret);
    path::op_div_assign(ret, __rhs);
    core::mem::forget(_result);
}

impl path {
    /// native format observers
    #[inline]
    pub unsafe fn native(this: *const Self) -> *const basic_string<i8> { &raw const (*this).__pn_ }

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 {
        <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).__pn_)
    }

    #[inline]
    pub unsafe fn string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(ret, &raw const (*this).__pn_);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn parent_path(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), __parent_path(this), rt::zeroed!(allocator<i8>));
            Self::ctor_string_ref(ret, t_1.live(), Self::auto_format);
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn stem(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), __stem(this), rt::zeroed!(allocator<i8>));
            Self::ctor_string_ref(ret, t_1.live(), Self::auto_format);
        }
    }

    #[inline]
    pub unsafe fn extension(ret: *mut Self, this: *const Self) {
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_string_view_0(t_1.p(), __extension(this), rt::zeroed!(allocator<i8>));
            Self::ctor_string_ref(ret, t_1.live(), Self::auto_format);
        }
    }

    /// query
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        <basic_string<i8>>::__Cr_empty_const_672c8(&raw const (*this).__pn_)
    }

    #[inline]
    pub unsafe fn has_root_directory(this: *const Self) -> bool { !__root_directory(this).empty() }

    #[inline]
    pub unsafe fn has_filename(this: *const Self) -> bool { !__filename(this).empty() }

    #[inline]
    pub unsafe fn is_absolute(this: *const Self) -> bool { Self::has_root_directory(this) }

    #[inline]
    pub unsafe fn is_relative(this: *const Self) -> bool { !Self::is_absolute(this) }
}

#[inline]
pub unsafe fn op_shl_i8_char_traits_i8(__os: *mut ostream, __p: *const path) -> *mut ostream {
    op_shl::<char_traits_i8>(__os, &quoted_i8_char_traits_i8_allocator_i8(path::native(__p), b'"' as i8, 92));
    __os
}
