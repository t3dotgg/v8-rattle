// Copyright (C) 1991-2020 Free Software Foundation, Inc.
// This file is part of the GNU C Library.
//
// The GNU C Library is free software; you can redistribute it and/or
// modify it under the terms of the GNU Lesser General Public
// License as published by the Free Software Foundation; either
// version 2.1 of the License, or (at your option) any later version.
//
// The GNU C Library is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE.  See the GNU
// Lesser General Public License for more details.
//
// You should have received a copy of the GNU Lesser General Public
// License along with the GNU C Library; if not, see
// <https://www.gnu.org/licenses/>.
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From build/linux/debian_bullseye_amd64-sysroot/usr/include/string.h, third_party/libc++/src/include/string

use crate::copies::lib::__iterator::distance::{distance___wrap_iter_i8_ptr, distance_const_i8_ptr, distance_i8_ptr};
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__iterator::istreambuf_iterator::{istreambuf_iterator_i8, op_eq_i8_char_traits_i8};
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i32_ptr, __wrap_iter_const_i8_ptr, __wrap_iter_i32_ptr, __wrap_iter_i8_ptr, op_sub_i32_ptr,
    op_sub_i8_ptr, op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref,
};
use crate::lib::__memory::allocate_at_least::{
    __allocate_at_least_allocator_i32, __allocate_at_least_allocator_i8, __allocation_result_i32_ptr,
    __allocation_result_i8_ptr,
};
use crate::lib::__memory::allocator::{allocator_i32, allocator_i8};
use crate::lib::__memory::allocator_traits::{allocator_traits_allocator_i32, allocator_traits_allocator_i8};
use crate::lib::__memory::pointer_traits::{
    __Cr___to_address_const_i8_i8_ptr_141_4d832, __to_address___wrap_iter_i8_ptr_0, __to_address_const_i32,
    __to_address_i32, __to_address_i8, pointer_traits_const_i32_ptr, pointer_traits_const_i8_ptr,
    pointer_traits_i32_ptr, pointer_traits_i8_ptr,
};
use crate::lib::__string::char_traits::{
    __char_traits_base_i32_u32_4294967295, __do_string_hash_const_i8_ptr, __str_find_first_not_of_i32_usize_5821,
    __str_find_first_not_of_i8_usize_7c14, __str_find_first_of_i32_usize_95a8, __str_find_first_of_i8_usize_d8af,
    __str_find_i32_usize_5cdc, __str_find_i32_usize_638e, __str_find_i8_usize_dccf, __str_find_i8_usize_ff0a,
    __str_find_last_not_of_i32_usize_52ed, __str_find_last_not_of_i8_usize_838a, __str_find_last_of_i32_usize_9eeb,
    __str_find_last_of_i8_usize_29d4, __str_rfind_i32_usize_4eea, __str_rfind_i32_usize_8905,
    __str_rfind_i8_usize_b88c, __str_rfind_i8_usize_d1f7, char_traits_i32, char_traits_i8,
};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::lib::__utility::exception_guard::{
    __Cr___exception_guard_exceptions_Lambda_2dd36, __Cr___exception_guard_exceptions_Lambda_59876,
    __Cr___exception_guard_exceptions_Lambda_84fe2, __Cr___exception_guard_exceptions_Lambda_966c8,
    __Cr___exception_guard_exceptions_Lambda_e156b, __Cr___make_exception_guard_Lambda_Lambda_135_79eb4,
    __Cr___make_exception_guard_Lambda_Lambda_135_a8394, __Cr___make_exception_guard_Lambda_Lambda_135_bcb91,
    __Cr___make_exception_guard_Lambda_Lambda_135_d09b4, __Cr___make_exception_guard_Lambda_Lambda_135_e52f9,
};
use crate::lib::__utility::is_pointer_in_range::{__is_pointer_in_range_i32_i32_0, __is_pointer_in_range_i8_i8_0};
use crate::lib::__utility::no_destroy::__uninitialized_tag;
use crate::lib::__utility::scope_guard::{
    __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_401f7,
    __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_deee6,
    __Cr___scope_guard___annotate_new_size_b3044, __Cr___scope_guard___annotate_new_size_e0b5f,
};
use crate::lib::__utility::swap::swap___rep;
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_f58eb, __Cr___throw_out_of_range_i8_ptr_10fbe};
use crate::lib::string_view::{
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf, string_view, string_view___assume_valid,
    wstring_view, wstring_view___assume_valid,
};
#[cfg(feature = "testing")]
use crate::imports::strstr;
#[cfg(feature = "v8")]
use crate::imports::{strchr, strrchr};

#[inline(always)]
pub unsafe fn memchr_void_ptr_i32_usize_de366(__s: *mut rt::c_void, __c: i32, __n: usize) -> *mut rt::c_void {
    rt::memchr(__s, __c, __n)
}

#[inline(always)]
pub unsafe fn memchr_void_ptr_i32_usize_a01e3(__s: *const rt::c_void, __c: i32, __n: usize) -> *const rt::c_void {
    rt::memchr(__s, __c, __n)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strchr_i8_ptr_i32_64851(__s: *mut i8, __c: i32) -> *mut i8 { strchr(__s, __c) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strchr_i8_ptr_i32_83a14(__s: *const i8, __c: i32) -> *const i8 { strchr(__s, __c) }

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn strrchr_i8_ptr_i32_53531(__s: *mut i8, __c: i32) -> *mut i8 { strrchr(__s, __c) }

#[cfg(feature = "testing")]
#[inline(always)]
pub unsafe fn strrchr_i8_ptr_i32_beb3e(__s: *const i8, __c: i32) -> *const i8 { strrchr(__s, __c) }

#[cfg(feature = "tests")]
#[inline(always)]
pub unsafe fn strstr_i8_ptr_i8_ptr_f5909(__haystack: *mut i8, __needle: *const i8) -> *mut i8 {
    strstr(__haystack, __needle)
}

#[cfg(feature = "testing")]
#[inline(always)]
pub unsafe fn strstr_i8_ptr_i8_ptr_28cc0(__haystack: *const i8, __needle: *const i8) -> *const i8 {
    strstr(__haystack, __needle)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __uninitialized_size_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __init_with_sentinel_tag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __padding_3 {
    pub __padding_: [i8; 3],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string {
    pub __rep_: string___rep,
}

impl rt::Destroy for string {
    #[inline(always)]
    unsafe fn destroy(this: *mut string) { string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring {
    pub __rep_: wstring___rep,
}

impl rt::Destroy for wstring {
    #[inline(always)]
    unsafe fn destroy(this: *mut wstring) { wstring::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___long {
    pub __data_: *mut i8,
    pub __size_: usize,
    pub bits: u64,
}

impl string___long {
    #[inline(always)]
    pub unsafe fn __cap_(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 63) as usize }

    #[inline(always)]
    pub unsafe fn set___cap_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 0, 63, value as u64) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> usize { rt::bits_get(&raw const self.bits, 63, 1) as usize }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 63, 1, value as u64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring___long {
    pub __data_: *mut i32,
    pub __size_: usize,
    pub bits: u64,
}

impl wstring___long {
    #[inline(always)]
    pub unsafe fn __cap_(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 63) as usize }

    #[inline(always)]
    pub unsafe fn set___cap_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 0, 63, value as u64) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> usize { rt::bits_get(&raw const self.bits, 63, 1) as usize }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 63, 1, value as u64) }
}

impl string___long {
    #[inline]
    pub unsafe fn new(__alloc: __allocation_result_i8_ptr, __size: usize) -> Self {
        let mut this = Self { __data_: __alloc.ptr, __size_: __size, bits: 0 };
        this.set___cap_(__alloc.count);
        this.set___is_long_(true as usize);
        this
    }
}

impl wstring___long {
    #[inline]
    pub unsafe fn new(__alloc: __allocation_result_i32_ptr, __size: usize) -> Self {
        let mut this = Self { __data_: __alloc.ptr, __size_: __size, bits: 0 };
        this.set___cap_(__alloc.count);
        this.set___is_long_(true as usize);
        this
    }
}

pub type string_Enum = u32;
impl string {
    pub const __min_cap: string_Enum = if (size_of::<string___long>() - 1) / size_of::<i8>() > 2 {
        ((size_of::<string___long>() - 1) / size_of::<i8>()) as u32
    } else {
        2
    };
}

pub type wstring_Enum = u32;
impl wstring {
    pub const __min_cap: wstring_Enum = if (size_of::<wstring___long>() - 1) / size_of::<i32>() > 2 {
        ((size_of::<wstring___long>() - 1) / size_of::<i32>()) as u32
    } else {
        2
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___short {
    pub __data_: [i8; 23],
    pub bits: u8,
}

impl string___short {
    #[inline(always)]
    pub unsafe fn __size_(&self) -> u8 { rt::bits_get(&raw const self.bits, 0, 7) as u8 }

    #[inline(always)]
    pub unsafe fn set___size_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 7, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring___short {
    pub __data_: [i32; 5],
    pub __padding_: __padding_3,
    pub bits: u8,
}

impl wstring___short {
    #[inline(always)]
    pub unsafe fn __size_(&self) -> u8 { rt::bits_get(&raw const self.bits, 0, 7) as u8 }

    #[inline(always)]
    pub unsafe fn set___size_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 7, 1, value as u8) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___rep {
    pub __l: string___long,
}

impl string___rep {
    #[inline(always)]
    pub unsafe fn __s(&self) -> *mut string___short { &raw const *self as *mut string___short }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring___rep {
    pub __l: wstring___long,
}

impl wstring___rep {
    #[inline(always)]
    pub unsafe fn __s(&self) -> *mut wstring___short { &raw const *self as *mut wstring___short }
}

impl string___rep {
    #[inline]
    pub unsafe fn new___short(__r: string___short) -> Self {
        let mut this = Self { __l: rt::room!(string___long) };
        *this.__s() = __r;
        this
    }
}

impl wstring___rep {
    #[inline]
    pub unsafe fn new___short(__r: wstring___short) -> Self {
        let mut this = Self { __l: rt::room!(wstring___long) };
        *this.__s() = __r;
        this
    }
}

impl string___rep {
    #[inline]
    pub unsafe fn new(__r: string___long) -> Self { Self { __l: __r } }
}

impl wstring___rep {
    #[inline]
    pub unsafe fn new(__r: wstring___long) -> Self { Self { __l: __r } }
}

impl string___rep {
    #[inline]
    pub unsafe fn new___uninitialized_tag(p1: __uninitialized_tag) -> Self { Self { __l: rt::room!(string___long) } }
}

impl wstring___rep {
    #[inline]
    pub unsafe fn new___uninitialized_tag(p1: __uninitialized_tag) -> Self { Self { __l: rt::room!(wstring___long) } }
}

// annotate the string with its size() at scope exit. The string has to be in a valid state at that point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___annotate_new_size {
    pub __str_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring___annotate_new_size {
    pub __str_: *mut wstring,
}

impl string___annotate_new_size {
    #[inline]
    pub unsafe fn new(__str: *mut string) -> Self { Self { __str_: __str } }
}

impl wstring___annotate_new_size {
    #[inline]
    pub unsafe fn new(__str: *mut wstring) -> Self { Self { __str_: __str } }
}

impl string___annotate_new_size {
    #[inline]
    pub unsafe fn call(this: *mut Self) { string::__annotate_new((*this).__str_, string::size((*this).__str_)); }
}

impl wstring___annotate_new_size {
    #[inline]
    pub unsafe fn call(this: *mut Self) { wstring::__annotate_new((*this).__str_, wstring::size((*this).__str_)); }
}

impl string {
    #[inline]
    pub unsafe fn ctor___uninitialized_size_tag(
        this: *mut Self,
        p1: __uninitialized_size_tag,
        __size: usize,
        __a: allocator_i8,
    ) {
        Self::__init_internal_buffer(this, __size);
    }

    #[inline]
    pub unsafe fn __make_iterator(this: *mut Self, __p: *mut i8) -> __wrap_iter_i8_ptr {
        __wrap_iter_i8_ptr::__Cr_new_i8_ptr_219a2(__p)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __make_iterator(this: *mut Self, __p: *mut i32) -> __wrap_iter_i32_ptr {
        __wrap_iter_i32_ptr::new(__p)
    }
}

impl string {
    #[inline]
    pub unsafe fn __make_const_iterator(this: *const Self, __p: *const i8) -> __wrap_iter_const_i8_ptr {
        __wrap_iter_const_i8_ptr::__Cr_new_i8_ptr_703d8(__p)
    }

    pub const npos: usize = usize::MAX;
}

impl wstring {
    pub const npos: usize = usize::MAX;
}

impl string {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
    }

    #[inline]
    pub unsafe fn ctor_allocator_i8_ref(this: *mut Self, __a: allocator_i8) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_366d5(this: *mut Self, __str: *const Self) {
        _ = allocator_traits_allocator_i8::__Cr_select_on_container_copy_construction_allocator_i8_0_allocator_i8_ref_396_6293e(*(__str as *const allocator_i8));
        if !Self::__is_long(__str) {
            (*this).__rep_ = (*__str).__rep_;
            Self::__annotate_new(this, Self::__get_short_size(this));
        } else {
            Self::__init_copy_ctor_external(
                this,
                __Cr___to_address_const_i8_i8_ptr_141_4d832(Self::__get_long_pointer_const(__str)),
                Self::__get_long_size(__str),
            );
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_c350e(this: *mut Self, __str: *mut Self) {
        (*this).__rep_ = (*__str).__rep_;
        (*__str).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(__str, 0);
        if !Self::__is_long(this) {
            Self::__annotate_new(this, Self::size(this));
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __str: *mut Self) {
        (*this).__rep_ = (*__str).__rep_;
        (*__str).__rep_ = rt::zeroed!(wstring___rep);
        Self::__annotate_new(__str, 0);
        if !Self::__is_long(this) {
            Self::__annotate_new(this, Self::size(this));
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn ctor_0(this: *mut Self, __s: *const i8, __a: allocator_i8) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init_i8_ptr(this, __s, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s));
    }

    #[inline]
    pub unsafe fn ctor_0_usize(this: *mut Self, __n: usize, __c: i8, __a: allocator_i8) {
        rt::ok!(Self::__init(this, __n, __c));
    }
}

impl wstring {
    #[inline]
    pub unsafe fn ctor_0_usize(this: *mut Self, __n: usize, __c: i32, __a: allocator_i32) {
        Self::__init(this, __n, __c);
    }
}

impl string {
    #[inline]
    pub unsafe fn ctor_string_ref_usize_usize_allocator_i8_ref(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
        __a: allocator_i8,
    ) {
        let str_sz = Self::size(__str);
        if __pos > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::__init_i8_ptr(this, Self::data_const(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }
}

impl wstring {
    #[inline]
    pub unsafe fn ctor_usize(this: *mut Self, __str: *const Self, __pos: usize, __n: usize, __a: allocator_i32) {
        let str_sz = Self::size(__str);
        if __pos > str_sz {
            Self::__throw_out_of_range();
        }
        Self::__init_i32_ptr(this, Self::data_const(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }
}

impl string {
    #[inline]
    pub unsafe fn ctor_string_view_0(this: *mut Self, __t: string_view, __a: allocator_i8) {
        let sv = __t;
        Self::__init_i8_ptr(this, sv.__Cr_data_const_9698f(), sv.__Cr_size_const_0a016());
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_0(this: *mut Self, __first: *mut i8, __last: *mut i8, __a: allocator_i8) {
        Self::__init_i8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_0(this: *mut Self, __first: *const i8, __last: *const i8, __a: allocator_i8) {
        rt::ok!(Self::__init_const_i8_ptr_0(this, __first, __last));
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
        __a: allocator_i8,
    ) {
        Self::__init___wrap_iter_i8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_istreambuf_iterator_i8_0(
        this: *mut Self,
        __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
        __a: allocator_i8,
    ) {
        Self::__init_istreambuf_iterator_i8_0(this, __first, __last);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn ctor_i8_ptr_0(this: *mut Self, __first: *mut i8, __last: *mut i8, __a: allocator_i32) {
        Self::__init_i8_ptr_0(this, __first, __last);
    }
}

impl string {
    // TODO(boomanaiden154): Once we mark this in destructors as dead on return,
    // we can use a normal call to __reset_internal_buffer and remove the extra
    // __rep constructor.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__reset_internal_buffer(this, string___rep::new___uninitialized_tag(rt::zeroed!(__uninitialized_tag)));
    }
}

impl wstring {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::__reset_internal_buffer(this, wstring___rep::new___uninitialized_tag(rt::zeroed!(__uninitialized_tag)));
    }
}

impl string {
    #[inline]
    pub unsafe fn to_string_view(this: *const Self) -> string_view {
        string_view::__Cr_new___assume_valid_i8_ptr_usize_0fdd8(
            rt::zeroed!(string_view___assume_valid),
            Self::data_const(this),
            Self::size(this),
        )
    }
}

impl wstring {
    #[inline]
    pub unsafe fn to_wstring_view(this: *const Self) -> wstring_view {
        wstring_view::new(rt::zeroed!(wstring_view___assume_valid), Self::data_const(this), Self::size(this))
    }
}

impl string {
    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_7549b(this: *mut Self, __str: *mut Self) -> *mut Self {
        Self::__move_assign(this, __str, rt::zeroed!(true_type));
        this
    }

    #[inline]
    pub unsafe fn op_assign_i8_ptr(this: *mut Self, __s: *const i8) -> *mut Self { Self::assign(this, __s) }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i8_ptr {
        Self::__make_iterator(this, Self::__get_pointer(this))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter_i32_ptr {
        Self::__make_iterator(this, Self::__get_pointer(this))
    }
}

impl string {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> __wrap_iter_const_i8_ptr {
        Self::__make_const_iterator(this, Self::__get_pointer_const(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_i8_ptr {
        Self::__make_iterator(this, Self::__get_pointer(this).add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_i8_ptr {
        Self::__make_const_iterator(this, Self::__get_pointer_const(this).add(Self::size(this)))
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::__is_long(this) { Self::__get_long_size(this) } else { Self::__get_short_size(this) }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::__is_long(this) { Self::__get_long_size(this) } else { Self::__get_short_size(this) }
    }
}

impl string {
    #[inline]
    pub unsafe fn length(this: *const Self) -> usize { Self::size(this) }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        let m = allocator_traits_allocator_i8::__Cr_max_size_allocator_i8_0_allocator_i8_ref_385_660fe(
            *(this as *const allocator_i8),
        );
        if m <= usize::MAX / 2 {
            let res: usize = m.wrapping_sub(16);
            // When the __endian_factor == 2, our string representation assumes that the capacity
            // (including the null terminator) is always even, so we have to make sure the lowest bit isn't set when the
            // string grows to max_size()
            // We have to allocate space for the null terminator, but max_size() doesn't include it.
            res.wrapping_sub(1)
        } else {
            let uses_lsb: bool = false;
            if uses_lsb { m.wrapping_sub(16).wrapping_sub(1) } else { (m / 2).wrapping_sub(16).wrapping_sub(1) }
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        let m = allocator_traits_allocator_i32::max_size_allocator_i32_0(*(this as *const allocator_i32));
        if m <= usize::MAX / 2 {
            let res: usize = m.wrapping_sub(16);
            // When the __endian_factor == 2, our string representation assumes that the capacity
            // (including the null terminator) is always even, so we have to make sure the lowest bit isn't set when the
            // string grows to max_size()
            // We have to allocate space for the null terminator, but max_size() doesn't include it.
            res.wrapping_sub(1)
        } else {
            let uses_lsb: bool = false;
            if uses_lsb { m.wrapping_sub(16).wrapping_sub(1) } else { (m / 2).wrapping_sub(16).wrapping_sub(1) }
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        (if Self::__is_long(this) { Self::__get_long_cap(this) } else { Self::__min_cap as usize }).wrapping_sub(1)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        (if Self::__is_long(this) { Self::__get_long_cap(this) } else { Self::__min_cap as usize }).wrapping_sub(1)
    }
}

impl string {
    #[inline]
    pub unsafe fn resize(this: *mut Self, __n: usize) { Self::resize_i8(this, __n, 0); }
}

impl wstring {
    #[inline]
    pub unsafe fn resize(this: *mut Self, __n: usize) { Self::resize_i32(this, __n, 0); }
}

impl string {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { Self::size(this) == 0 }

    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __pos: usize) -> *const i8 {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1268: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::data_const(this).add(__pos)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn op_index_const(this: *const Self, __pos: usize) -> *const i32 {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1268: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::data_const(this).add(__pos)
    }
}

impl string {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __pos: usize) -> *mut i8 {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1277: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__get_pointer(this).add(__pos)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, __pos: usize) -> *mut i32 {
        rt::check!(
            __pos <= Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1277: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__get_pointer(this).add(__pos)
    }
}

impl string {
    #[inline]
    pub unsafe fn op_add_assign_string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::append_string_ref(this, __str)
    }

    #[inline]
    pub unsafe fn op_add_assign_i8_ptr(this: *mut Self, __s: *const i8) -> *mut Self { Self::append(this, __s) }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __c: i8) -> *mut Self {
        Self::push_back(this, __c);
        this
    }

    #[inline]
    pub unsafe fn append_string_ref(this: *mut Self, __str: *const Self) -> *mut Self {
        Self::append_i8_ptr_usize(this, Self::data_const(__str), Self::size(__str))
    }

    #[inline]
    pub unsafe fn append_const_i8_ptr_0(this: *mut Self, __first: *const i8, __last: *const i8) -> *mut Self {
        let sz = Self::size(this);
        let cap = Self::capacity(this);
        let n = distance_const_i8_ptr(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first) {
            if cap.wrapping_sub(sz) < n {
                rt::ok!(Self::__grow_by_without_replace(this, cap, sz.wrapping_add(n).wrapping_sub(cap), sz, sz, 0, 0));
            }
            Self::__annotate_increase(this, n);
            let end = Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(
                __first,
                __last,
                Self::__data(this).add(sz),
            );
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
            Self::__set_size(this, sz.wrapping_add(n));
            this
        } else {
            let mut temp = rt::room!(Self);
            rt::ok!(Self::ctor_const_i8_ptr_0(&raw mut temp, __first, __last, *(this as *mut allocator_i8)));
            let ___temp = rt::guard(&raw mut temp);
            rt::ok!(Self::append_i8_ptr_usize(this, Self::data_const(&raw const temp), Self::size(&raw const temp)))
        }
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1410: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
            )
        );
        Self::__get_pointer(this).add(Self::size(this)).sub(1)
    }

    #[inline]
    pub unsafe fn replace_usize_usize_string_ref(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
    ) -> *mut Self {
        Self::replace_usize_usize_i8_ptr_usize(this, __pos1, __n1, Self::data_const(__str), Self::size(__str))
    }

    #[inline]
    pub unsafe fn substr(ret: *mut Self, this: *const Self, __pos: usize, __n: usize) {
        rt::ok!(Self::ctor_string_ref_usize_usize_allocator_i8_ref(ret, this, __pos, __n, rt::zeroed!(allocator_i8)));
    }

    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i8 { Self::data_const(this) }
}

impl wstring {
    #[inline]
    pub unsafe fn c_str(this: *const Self) -> *const i32 { Self::data_const(this) }
}

impl string {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i8 {
        __Cr___to_address_const_i8_i8_ptr_141_4d832(Self::__get_pointer_const(this))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn data_const(this: *const Self) -> *const i32 {
        __to_address_const_i32(Self::__get_pointer_const(this))
    }
}

impl string {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i8 { __to_address_i8(Self::__get_pointer(this)) }
}

impl wstring {
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut i32 { __to_address_i32(Self::__get_pointer(this)) }
}

impl string {
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut i8 { __to_address_i8(Self::__get_pointer(this)) }
}

impl wstring {
    #[inline]
    pub unsafe fn __data(this: *mut Self) -> *mut i32 { __to_address_i32(Self::__get_pointer(this)) }
}

impl string {
    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> allocator_i8 { *(this as *const allocator_i8) }

    #[inline]
    pub unsafe fn find_string_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::find_i8_ptr_usize_usize_const(this, Self::data_const(__str), __pos, Self::size(__str))
    }

    #[inline]
    pub unsafe fn find_i8_ptr_usize_usize_const(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        __str_find_i8_usize_dccf(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn find_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        __str_find_i32_usize_638e(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn find_i8_ptr_usize_const(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1764: libc++ Hardening assertion __s != nullptr failed: string::find(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::find_i8_ptr_usize_usize_const(this, __s, __pos, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

    #[inline]
    pub unsafe fn find(this: *const Self, __c: i8, __pos: usize) -> usize {
        __str_find_i8_usize_ff0a(Self::data_const(this), Self::size(this), __c, __pos)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn find(this: *const Self, __c: i32, __pos: usize) -> usize {
        __str_find_i32_usize_5cdc(Self::data_const(this), Self::size(this), __c, __pos)
    }
}

impl string {
    #[inline]
    pub unsafe fn rfind_i8_ptr_usize_usize_const(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i8_usize_d1f7(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn rfind_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i32_usize_8905(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn rfind_i8_ptr_usize_const(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1795: libc++ Hardening assertion __s != nullptr failed: string::rfind(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::rfind_i8_ptr_usize_usize_const(this, __s, __pos, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

    #[inline]
    pub unsafe fn rfind(this: *const Self, __c: i8, __pos: usize) -> usize {
        __str_rfind_i8_usize_b88c(Self::data_const(this), Self::size(this), __c, __pos)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn rfind(this: *const Self, __c: i32, __pos: usize) -> usize {
        __str_rfind_i32_usize_4eea(Self::data_const(this), Self::size(this), __c, __pos)
    }
}

impl string {
    #[inline]
    pub unsafe fn find_first_of_usize(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1821: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr()));
        __str_find_first_of_i8_usize_d8af(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn find_first_of(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1821: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr()));
        __str_find_first_of_i32_usize_95a8(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn find_first_of(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1827: libc++ Hardening assertion __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr()));
        Self::find_first_of_usize(this, __s, __pos, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

    #[inline]
    pub unsafe fn find_last_of_i8_ptr_usize_usize_const(
        this: *const Self,
        __s: *const i8,
        __pos: usize,
        __n: usize,
    ) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1853: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_of(): received nullptr\n".as_ptr()));
        __str_find_last_of_i8_usize_29d4(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn find_last_of(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1853: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_of(): received nullptr\n".as_ptr()));
        __str_find_last_of_i32_usize_9eeb(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn find_first_not_of_usize(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        __str_find_first_not_of_i8_usize_7c14(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn find_first_not_of(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        __str_find_first_not_of_i32_usize_5821(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn find_first_not_of(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1891: libc++ Hardening assertion __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        Self::find_first_not_of_usize(this, __s, __pos, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

    #[inline]
    pub unsafe fn find_last_not_of_i8_ptr(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1917: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_not_of(): received nullptr\n".as_ptr()));
        __str_find_last_not_of_i8_usize_838a(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn find_last_not_of(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1917: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_not_of(): received nullptr\n".as_ptr()));
        __str_find_last_not_of_i32_usize_52ed(Self::data_const(this), Self::size(this), __s, __pos, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn compare_usize_usize_string_ref_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
    ) -> i32 {
        Self::compare_usize_usize_i8_ptr_usize_const(this, __pos1, __n1, Self::data_const(__str), Self::size(__str))
    }

    #[inline]
    pub unsafe fn compare_usize_usize_string_ref_usize_usize_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        Self::compare_string_view_0_usize(this, __pos1, __n1, Self::to_string_view(__str), __pos2, __n2)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn compare_usize_usize_wstring_ref_usize_usize_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        Self::compare_wstring_view_0(this, __pos1, __n1, Self::to_wstring_view(__str), __pos2, __n2)
    }
}

impl string {
    #[inline]
    pub unsafe fn compare_string_view_0_usize(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __t: string_view,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        string_view::__Cr_compare_string_view_const_96d59(
            &Self::to_string_view(this).__Cr_substr_usize_usize_const_e5c3a(__pos1, __n1),
            sv.__Cr_substr_usize_usize_const_e5c3a(__pos2, __n2),
        )
    }
}

impl wstring {
    #[inline]
    pub unsafe fn compare_wstring_view_0(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __t: wstring_view,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        wstring_view::compare(&Self::to_wstring_view(this).substr(__pos1, __n1), sv.substr(__pos2, __n2))
    }
}

impl string {
    #[inline]
    pub unsafe fn compare(this: *const Self, __s: *const i8) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1983: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_usize_i8_ptr_usize_const(
            this,
            0,
            usize::MAX,
            __s,
            char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s),
        )
    }
}

impl wstring {
    #[inline]
    pub unsafe fn compare(this: *const Self, __s: *const i32) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1983: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_usize_i32_ptr_usize_const(
            this,
            0,
            usize::MAX,
            __s,
            char_traits_i32::__Cr_length_i32_ptr_27660(__s),
        )
    }
}

impl string {
    #[inline]
    pub unsafe fn compare_usize_usize_i8_ptr_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i8,
    ) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1989: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_usize_i8_ptr_usize_const(
            this,
            __pos1,
            __n1,
            __s,
            char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s),
        )
    }
}

impl wstring {
    #[inline]
    pub unsafe fn compare_usize_usize_i32_ptr_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i32,
    ) -> i32 {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1989: libc++ Hardening assertion __s != nullptr failed: string::compare(): received nullptr\n"
                    .as_ptr()
            )
        );
        Self::compare_usize_usize_i32_ptr_usize_const(
            this,
            __pos1,
            __n1,
            __s,
            char_traits_i32::__Cr_length_i32_ptr_27660(__s),
        )
    }
}

impl string {
    #[inline]
    pub unsafe fn starts_with_string_view(this: *const Self, __sv: string_view) -> bool {
        string_view::__Cr_new___assume_valid_i8_ptr_usize_0fdd8(
            rt::zeroed!(string_view___assume_valid),
            Self::data_const(this),
            Self::size(this),
        )
        .__Cr_starts_with_string_view_const_2b1d5(__sv)
    }

    #[inline]
    pub unsafe fn starts_with(this: *const Self, __s: *const i8) -> bool {
        Self::starts_with_string_view(this, string_view::__Cr_new_i8_ptr_5b92d(__s))
    }

    #[inline]
    pub unsafe fn __is_long(this: *const Self) -> bool {
        let o_1 = (*this).__rep_.__s();
        (*o_1).__is_long_() != 0
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __is_long(this: *const Self) -> bool {
        let o_1 = (*this).__rep_.__s();
        (*o_1).__is_long_() != 0
    }
}

impl string {
    #[inline]
    pub unsafe fn __fits_in_sso(__sz: usize) -> bool { __sz < Self::__min_cap as usize }
}

impl wstring {
    #[inline]
    pub unsafe fn __fits_in_sso(__sz: usize) -> bool { __sz < Self::__min_cap as usize }
}

impl string {
    // Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i8_ptr_i8_ptr(
        __first: *mut i8,
        __last: *mut i8,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
            __dest,
            __to_address_i8(__first),
            rt::ptr_diff(__last, __first) as usize,
        );
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(
        __first: *const i8,
        __last: *const i8,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
            __dest,
            __Cr___to_address_const_i8_i8_ptr_141_4d832(__first),
            rt::ptr_diff(__last, __first) as usize,
        );
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_ba2e(
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
            __dest,
            __to_address___wrap_iter_i8_ptr_0(__first),
            op_sub_i8_ptr(__last, __first) as usize,
        );
        __dest.offset(op_sub_i8_ptr(__last, __first))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i8_ptr_i8_ptr(
        mut __first: *mut i8,
        __last: *mut i8,
        mut __dest: *mut i32,
    ) -> *mut i32 {
        while __first != __last {
            __char_traits_base_i32_u32_4294967295::assign(__dest, *__first as i32);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }
}

impl string {
    #[inline]
    pub unsafe fn __set_short_size(this: *mut Self, __s: usize) {
        let o_1 = (*this).__rep_.__s();
        (*o_1).set___size_(__s as u8);
        let o_2 = (*this).__rep_.__s();
        (*o_2).set___is_long_(false as u8);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __set_short_size(this: *mut Self, __s: usize) {
        let o_1 = (*this).__rep_.__s();
        (*o_1).set___size_(__s as u8);
        let o_2 = (*this).__rep_.__s();
        (*o_2).set___is_long_(false as u8);
    }
}

impl string {
    #[inline]
    pub unsafe fn __get_short_size(this: *const Self) -> usize {
        let o_1 = (*this).__rep_.__s();
        (*o_1).__size_() as usize
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_short_size(this: *const Self) -> usize {
        let o_1 = (*this).__rep_.__s();
        (*o_1).__size_() as usize
    }
}

impl string {
    #[inline]
    pub unsafe fn __set_long_size(this: *mut Self, __s: usize) { (*this).__rep_.__l.__size_ = __s; }
}

impl wstring {
    #[inline]
    pub unsafe fn __set_long_size(this: *mut Self, __s: usize) { (*this).__rep_.__l.__size_ = __s; }
}

impl string {
    #[inline]
    pub unsafe fn __get_long_size(this: *const Self) -> usize { (*this).__rep_.__l.__size_ }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_long_size(this: *const Self) -> usize { (*this).__rep_.__l.__size_ }
}

impl string {
    #[inline]
    pub unsafe fn __set_size(this: *mut Self, __s: usize) {
        if Self::__is_long(this) {
            Self::__set_long_size(this, __s);
        } else {
            Self::__set_short_size(this, __s);
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __set_size(this: *mut Self, __s: usize) {
        if Self::__is_long(this) {
            Self::__set_long_size(this, __s);
        } else {
            Self::__set_short_size(this, __s);
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn __get_long_cap(this: *const Self) -> usize { (*this).__rep_.__l.__cap_() }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_long_cap(this: *const Self) -> usize { (*this).__rep_.__l.__cap_() }
}

impl string {
    #[inline]
    pub unsafe fn __get_long_pointer(this: *mut Self) -> *mut i8 { (*this).__rep_.__l.__data_ }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_long_pointer(this: *mut Self) -> *mut i32 { (*this).__rep_.__l.__data_ }
}

impl string {
    #[inline]
    pub unsafe fn __get_long_pointer_const(this: *const Self) -> *const i8 { (*this).__rep_.__l.__data_ }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_long_pointer_const(this: *const Self) -> *const i32 { (*this).__rep_.__l.__data_ }
}

impl string {
    #[inline]
    pub unsafe fn __get_short_pointer(this: *mut Self) -> *mut i8 {
        pointer_traits_i8_ptr::pointer_to(&raw mut (*(*this).__rep_.__s()).__data_[0])
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_short_pointer(this: *mut Self) -> *mut i32 {
        pointer_traits_i32_ptr::pointer_to(&raw mut (*(*this).__rep_.__s()).__data_[0])
    }
}

impl string {
    #[inline]
    pub unsafe fn __get_short_pointer_const(this: *const Self) -> *const i8 {
        pointer_traits_const_i8_ptr::pointer_to(&raw const (*(*this).__rep_.__s()).__data_[0])
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_short_pointer_const(this: *const Self) -> *const i32 {
        pointer_traits_const_i32_ptr::pointer_to(&raw const (*(*this).__rep_.__s()).__data_[0])
    }
}

impl string {
    #[inline]
    pub unsafe fn __get_pointer(this: *mut Self) -> *mut i8 {
        if Self::__is_long(this) { Self::__get_long_pointer(this) } else { Self::__get_short_pointer(this) }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_pointer(this: *mut Self) -> *mut i32 {
        if Self::__is_long(this) { Self::__get_long_pointer(this) } else { Self::__get_short_pointer(this) }
    }
}

impl string {
    #[inline]
    pub unsafe fn __get_pointer_const(this: *const Self) -> *const i8 {
        if Self::__is_long(this) { Self::__get_long_pointer_const(this) } else { Self::__get_short_pointer_const(this) }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_pointer_const(this: *const Self) -> *const i32 {
        if Self::__is_long(this) { Self::__get_long_pointer_const(this) } else { Self::__get_short_pointer_const(this) }
    }
}

impl string {
    #[inline]
    pub unsafe fn __allocate_long_buffer_usize(
        __alloc: *mut allocator_i8,
        __size: usize,
        __min_capacity: usize,
    ) -> string___long {
        let buffer = rt::ok!(__allocate_at_least_allocator_i8(__alloc, Self::__align_allocation_size(__min_capacity)));
        string___long::new(buffer, __size)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __allocate_long_buffer_usize(
        __alloc: *mut allocator_i32,
        __size: usize,
        __min_capacity: usize,
    ) -> wstring___long {
        let buffer = __allocate_at_least_allocator_i32(__alloc, Self::__align_allocation_size(__min_capacity));
        wstring___long::new(buffer, __size)
    }
}

impl string {
    #[inline]
    pub unsafe fn __allocate_long_buffer(__alloc: *mut allocator_i8, __size: usize) -> string___long {
        rt::ok!(Self::__allocate_long_buffer_usize(__alloc, __size, __size))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __allocate_long_buffer(__alloc: *mut allocator_i32, __size: usize) -> wstring___long {
        Self::__allocate_long_buffer_usize(__alloc, __size, __size)
    }
}

impl string {
    #[inline]
    pub unsafe fn __reset_internal_buffer(this: *mut Self, __new_rep: string___rep) {
        Self::__annotate_delete(this);
        if Self::__is_long(this) {
            allocator_traits_allocator_i8::__Cr_deallocate_allocator_i8_ref_i8_ptr_usize_50dc2(
                this as *mut allocator_i8,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep_ = __new_rep;
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __reset_internal_buffer(this: *mut Self, __new_rep: wstring___rep) {
        Self::__annotate_delete(this);
        if Self::__is_long(this) {
            allocator_traits_allocator_i32::deallocate(
                this as *mut allocator_i32,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep_ = __new_rep;
    }
}

impl string {
    #[inline]
    pub unsafe fn __init_internal_buffer(this: *mut Self, __size: usize) -> *mut i8 {
        if __size > Self::max_size(this) {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        if Self::__fits_in_sso(__size) {
            Self::__set_short_size(this, __size);
            Self::__annotate_new(this, __size);
            Self::__get_short_pointer(this)
        } else {
            (*this).__rep_.__l = rt::ok!(Self::__allocate_long_buffer(this as *mut allocator_i8, __size));
            Self::__annotate_new(this, __size);
            Self::__get_long_pointer(this)
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __init_internal_buffer(this: *mut Self, __size: usize) -> *mut i32 {
        if __size > Self::max_size(this) {
            Self::__throw_length_error();
        }
        if Self::__fits_in_sso(__size) {
            Self::__set_short_size(this, __size);
            Self::__annotate_new(this, __size);
            Self::__get_short_pointer(this)
        } else {
            (*this).__rep_.__l = Self::__allocate_long_buffer(this as *mut allocator_i32, __size);
            Self::__annotate_new(this, __size);
            Self::__get_long_pointer(this)
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn __annotate_contiguous_container(
        this: *const Self,
        __old_mid: *const rt::c_void,
        __new_mid: *const rt::c_void,
    ) {
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __annotate_contiguous_container(
        this: *const Self,
        __old_mid: *const rt::c_void,
        __new_mid: *const rt::c_void,
    ) {
    }
}

impl string {
    #[inline]
    pub unsafe fn __annotate_new(this: *const Self, __current_size: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::capacity(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(__current_size).add(1) as *const rt::c_void,
        );
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __annotate_new(this: *const Self, __current_size: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::capacity(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(__current_size).add(1) as *const rt::c_void,
        );
    }
}

impl string {
    #[inline]
    pub unsafe fn __annotate_delete(this: *const Self) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::capacity(this)).add(1) as *const rt::c_void,
        );
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __annotate_delete(this: *const Self) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::capacity(this)).add(1) as *const rt::c_void,
        );
    }
}

impl string {
    #[inline]
    pub unsafe fn __annotate_increase(this: *const Self, __n: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::size(this)).add(1).add(__n) as *const rt::c_void,
        );
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __annotate_increase(this: *const Self, __n: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::size(this)).add(1).add(__n) as *const rt::c_void,
        );
    }
}

impl string {
    #[inline]
    pub unsafe fn __annotate_shrink(this: *const Self, __old_size: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(__old_size).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
        );
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __annotate_shrink(this: *const Self, __old_size: usize) {
        Self::__annotate_contiguous_container(
            this,
            Self::data_const(this).add(__old_size).add(1) as *const rt::c_void,
            Self::data_const(this).add(Self::size(this)).add(1) as *const rt::c_void,
        );
    }
}

// Disable ASan annotations and enable them again when going out of scope. It is assumed that the string is in a valid
// state at that point, so `size()` can be called safely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___annotation_guard {
    pub __str_: *mut string,
}

impl rt::Destroy for string___annotation_guard {
    #[inline(always)]
    unsafe fn destroy(this: *mut string___annotation_guard) { string___annotation_guard::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring___annotation_guard {
    pub __str_: *mut wstring,
}

impl rt::Destroy for wstring___annotation_guard {
    #[inline(always)]
    unsafe fn destroy(this: *mut wstring___annotation_guard) { wstring___annotation_guard::dtor(this) }
}

impl string___annotation_guard {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __str: *mut string) {
        (*this).__str_ = __str;
        string::__annotate_delete((*this).__str_);
    }
}

impl wstring___annotation_guard {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __str: *mut wstring) {
        (*this).__str_ = __str;
        wstring::__annotate_delete((*this).__str_);
    }
}

impl string___annotation_guard {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__annotate_new((*this).__str_, string::size((*this).__str_)); }
}

impl wstring___annotation_guard {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { wstring::__annotate_new((*this).__str_, wstring::size((*this).__str_)); }
}

impl string {
    #[inline]
    pub unsafe fn __align_it_16(__s: usize) -> usize { __s.wrapping_add(16 - 1) & !(16 - 1) }
}

impl wstring {
    #[inline]
    pub unsafe fn __align_it_4(__s: usize) -> usize { __s.wrapping_add(4 - 1) & !(4 - 1) }
}

impl string {
    #[inline]
    pub unsafe fn __align_allocation_size(__size: usize) -> usize {
        let mut guess = Self::__align_it_16(__size.wrapping_add(1));
        if guess == (Self::__min_cap as i32 + 1) as usize {
            guess = guess.wrapping_add(1);
        }
        guess
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __align_allocation_size(__size: usize) -> usize {
        let mut guess = Self::__align_it_4(__size.wrapping_add(1));
        if guess == (Self::__min_cap as i32 + 1) as usize {
            guess = guess.wrapping_add(1);
        }
        guess
    }
}

impl string {
    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(this: *mut Self, __required_capacity: usize) -> usize {
        let max_size = Self::max_size(this);
        if __required_capacity > max_size {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        let current_cap = Self::capacity(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __get_amortized_growth_capacity(this: *mut Self, __required_capacity: usize) -> usize {
        let max_size = Self::max_size(this);
        if __required_capacity > max_size {
            Self::__throw_length_error();
        }
        let current_cap = Self::capacity(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }
}

impl string {
    #[inline]
    pub unsafe fn __erase_to_end(this: *mut Self, __pos: usize) {
        Self::__null_terminate_at(this, Self::__data(this), __pos);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __erase_to_end(this: *mut Self, __pos: usize) {
        Self::__null_terminate_at(this, Self::__data(this), __pos);
    }
}

impl string {
    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __str: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __str, rt::zeroed!(true_type));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: true_type) {}

    #[inline]
    pub unsafe fn __null_terminate_at(this: *mut Self, __p: *mut i8, __newsz: usize) -> *mut Self {
        let old_size = Self::size(this);
        if __newsz > old_size {
            Self::__annotate_increase(this, __newsz.wrapping_sub(old_size));
        }
        Self::__set_size(this, __newsz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(__p.add(__newsz), 0);
        if old_size > __newsz {
            Self::__annotate_shrink(this, old_size);
        }
        this
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __null_terminate_at(this: *mut Self, __p: *mut i32, __newsz: usize) -> *mut Self {
        let old_size = Self::size(this);
        if __newsz > old_size {
            Self::__annotate_increase(this, __newsz.wrapping_sub(old_size));
        }
        Self::__set_size(this, __newsz);
        __char_traits_base_i32_u32_4294967295::assign(__p.add(__newsz), 0);
        if old_size > __newsz {
            Self::__annotate_shrink(this, old_size);
        }
        this
    }
}

impl string {
    #[inline]
    pub unsafe fn __addr_in_range_i8(this: *const Self, __v: *const i8) -> bool {
        __is_pointer_in_range_i8_i8_0(Self::data_const(this), Self::data_const(this).add(Self::size(this)).add(1), __v)
    }

    #[inline]
    pub unsafe fn __throw_length_error() {
        {
            __Cr___throw_length_error_i8_ptr_f58eb(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! {
        {
            __Cr___throw_length_error_i8_ptr_f58eb(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn __throw_out_of_range() {
        {
            __Cr___throw_out_of_range_i8_ptr_10fbe(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! {
        {
            __Cr___throw_out_of_range_i8_ptr_10fbe(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn __init_i8_ptr(this: *mut Self, __s: *const i8, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__to_address_i8(p), __s, __sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__sz), 0);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __init_i32_ptr(this: *mut Self, __s: *const i32, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        __char_traits_base_i32_u32_4294967295::copy(__to_address_i32(p), __s, __sz);
        __char_traits_base_i32_u32_4294967295::assign(p.add(__sz), 0);
    }
}

impl string {
    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const i8, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__to_address_i8(p), __s, __sz.wrapping_add(1));
    }
}

impl wstring {
    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const i32, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        __char_traits_base_i32_u32_4294967295::copy(__to_address_i32(p), __s, __sz.wrapping_add(1));
    }
}

impl string {
    #[inline]
    pub unsafe fn __init(this: *mut Self, __n: usize, __c: i8) {
        let p = rt::ok!(Self::__init_internal_buffer(this, __n));
        char_traits_i8::assign_i8_ptr(__to_address_i8(p), __n, __c);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__n), 0);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __init(this: *mut Self, __n: usize, __c: i32) {
        let p = Self::__init_internal_buffer(this, __n);
        __char_traits_base_i32_u32_4294967295::assign_i32_ptr(__to_address_i32(p), __n, __c);
        __char_traits_base_i32_u32_4294967295::assign(p.add(__n), 0);
    }
}

impl string {
    #[inline]
    pub unsafe fn __init_istreambuf_iterator_i8_0(
        this: *mut Self,
        __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
    ) {
        Self::__init_with_sentinel_eccc(this, __first, __last);
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_eccc(
        this: *mut Self,
        mut __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
    ) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
        let mut guard = rt::room!(__Cr___exception_guard_exceptions_Lambda_2dd36);
        __Cr___make_exception_guard_Lambda_Lambda_135_a8394(
            &raw mut guard,
            string___init_with_sentinel_eccc_Lambda { this_: this },
        );
        let ___guard = rt::guard(&raw mut guard);
        while !op_eq_i8_char_traits_i8(&raw const __first, &raw const __last) {
            Self::push_back(this, istreambuf_iterator_i8::__Cr_op_deref_const_b0b2d(&raw const __first));
            istreambuf_iterator_i8::__Cr_op_inc_29aa3(&raw mut __first);
        }
        __Cr___exception_guard_exceptions_Lambda_2dd36::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_sentinel_eccc_Lambda {
    pub this_: *mut string,
}

impl string___init_with_sentinel_eccc_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        string::__reset_internal_buffer((*this).this_, string___rep::new___short(rt::zeroed!(string___short)));
    }
}

impl string {
    #[inline]
    pub unsafe fn __init_i8_ptr_0(this: *mut Self, __first: *mut i8, __last: *mut i8) {
        let sz = distance_i8_ptr(__first, __last) as usize;
        Self::__init_with_size_i8_ptr_i8_ptr(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_const_i8_ptr_0(this: *mut Self, __first: *const i8, __last: *const i8) {
        let sz = distance_const_i8_ptr(__first, __last) as usize;
        rt::ok!(Self::__init_with_size_const_i8_ptr_const_i8_ptr(this, __first, __last, sz));
    }

    #[inline]
    pub unsafe fn __init___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
    ) {
        let sz = distance___wrap_iter_i8_ptr(__first, __last) as usize;
        Self::__init_with_size_b135(this, __first, __last, sz);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __init_i8_ptr_0(this: *mut Self, __first: *mut i8, __last: *mut i8) {
        let sz = distance_i8_ptr(__first, __last) as usize;
        Self::__init_with_size_i8_ptr_i8_ptr(this, __first, __last, sz);
    }
}

impl string {
    #[inline]
    pub unsafe fn __init_with_size_i8_ptr_i8_ptr(this: *mut Self, __first: *mut i8, __last: *mut i8, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_exceptions_Lambda_e156b);
        __Cr___make_exception_guard_Lambda_Lambda_135_e52f9(
            &raw mut guard,
            string___init_with_size_i8_ptr_i8_ptr_Lambda { this_: this },
        );
        let ___guard = rt::guard(&raw mut guard);
        let end = Self::__copy_non_overlapping_range_i8_ptr_i8_ptr(__first, __last, __to_address_i8(p));
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
        __Cr___exception_guard_exceptions_Lambda_e156b::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_const_i8_ptr_const_i8_ptr(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __sz: usize,
    ) {
        let p = rt::ok!(Self::__init_internal_buffer(this, __sz));
        let mut guard = rt::room!(__Cr___exception_guard_exceptions_Lambda_84fe2);
        __Cr___make_exception_guard_Lambda_Lambda_135_d09b4(
            &raw mut guard,
            string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda { this_: this },
        );
        let ___guard = rt::guard(&raw mut guard);
        let end = Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(__first, __last, __to_address_i8(p));
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
        __Cr___exception_guard_exceptions_Lambda_84fe2::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_b135(
        this: *mut Self,
        __first: __wrap_iter_i8_ptr,
        __last: __wrap_iter_i8_ptr,
        __sz: usize,
    ) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_exceptions_Lambda_59876);
        __Cr___make_exception_guard_Lambda_Lambda_135_bcb91(
            &raw mut guard,
            string___init_with_size_b135_Lambda { this_: this },
        );
        let ___guard = rt::guard(&raw mut guard);
        let end = Self::__copy_non_overlapping_range_ba2e(__first, __last, __to_address_i8(p));
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
        __Cr___exception_guard_exceptions_Lambda_59876::__complete(&raw mut guard);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __init_with_size_i8_ptr_i8_ptr(this: *mut Self, __first: *mut i8, __last: *mut i8, __sz: usize) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_exceptions_Lambda_966c8);
        __Cr___make_exception_guard_Lambda_Lambda_135_79eb4(
            &raw mut guard,
            wstring___init_with_size_i8_ptr_i8_ptr_Lambda { this_: this },
        );
        let ___guard = rt::guard(&raw mut guard);
        let end = Self::__copy_non_overlapping_range_i8_ptr_i8_ptr(__first, __last, __to_address_i32(p));
        __char_traits_base_i32_u32_4294967295::assign(end, 0);
        __Cr___exception_guard_exceptions_Lambda_966c8::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct wstring___init_with_size_i8_ptr_i8_ptr_Lambda {
    pub this_: *mut wstring,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_size_i8_ptr_i8_ptr_Lambda {
    pub this_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_size_b135_Lambda {
    pub this_: *mut string,
}

impl string___init_with_size_i8_ptr_i8_ptr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        string::__reset_internal_buffer((*this).this_, string___rep::new___short(rt::zeroed!(string___short)));
    }
}

impl string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        string::__reset_internal_buffer((*this).this_, string___rep::new___short(rt::zeroed!(string___short)));
    }
}

impl string___init_with_size_b135_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        string::__reset_internal_buffer((*this).this_, string___rep::new___short(rt::zeroed!(string___short)));
    }
}

impl wstring___init_with_size_i8_ptr_i8_ptr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        wstring::__reset_internal_buffer((*this).this_, wstring___rep::new___short(rt::zeroed!(wstring___short)));
    }
}

impl string {
    #[inline]
    pub unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const i8,
    ) {
        let mut buffer = rt::ok!(Self::__allocate_long_buffer_usize(
            this as *mut allocator_i8,
            0,
            rt::ok!(Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p = Self::__data(this);
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_e0b5f);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_401f7(
            &raw mut guard,
            string___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        if __n_copy != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__to_address_i8(buffer.__data_), old_p, __n_copy);
        }
        if __n_add != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
                __to_address_i8(buffer.__data_).add(__n_copy),
                __p_new_stuff,
                __n_add,
            );
        }
        let sec_cp_sz: usize = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
                __to_address_i8(buffer.__data_).add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size_ = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(buffer.__data_.add(buffer.__size_), 0);
        Self::__reset_internal_buffer(this, string___rep::new(buffer));
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __grow_by_and_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const i32,
    ) {
        let mut buffer = Self::__allocate_long_buffer_usize(
            this as *mut allocator_i32,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__data(this);
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_b3044);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_deee6(
            &raw mut guard,
            wstring___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        if __n_copy != 0 {
            __char_traits_base_i32_u32_4294967295::copy(__to_address_i32(buffer.__data_), old_p, __n_copy);
        }
        if __n_add != 0 {
            __char_traits_base_i32_u32_4294967295::copy(
                __to_address_i32(buffer.__data_).add(__n_copy),
                __p_new_stuff,
                __n_add,
            );
        }
        let sec_cp_sz: usize = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base_i32_u32_4294967295::copy(
                __to_address_i32(buffer.__data_).add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size_ = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        __char_traits_base_i32_u32_4294967295::assign(buffer.__data_.add(buffer.__size_), 0);
        Self::__reset_internal_buffer(this, wstring___rep::new(buffer));
    }
}

impl string {
    // __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    // may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    // not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer = rt::ok!(Self::__allocate_long_buffer_usize(
            this as *mut allocator_i8,
            0,
            rt::ok!(Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p = Self::__data(this);
        if __n_copy != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__to_address_i8(buffer.__data_), old_p, __n_copy);
        }
        let sec_cp_sz: usize = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
                __to_address_i8(buffer.__data_).add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size_ = usize::MAX;
        Self::__reset_internal_buffer(this, string___rep::new(buffer));
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __grow_by(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer = Self::__allocate_long_buffer_usize(
            this as *mut allocator_i32,
            0,
            Self::__get_amortized_growth_capacity(this, __old_cap.wrapping_add(__delta_cap)),
        );
        let old_p = Self::__data(this);
        if __n_copy != 0 {
            __char_traits_base_i32_u32_4294967295::copy(__to_address_i32(buffer.__data_), old_p, __n_copy);
        }
        let sec_cp_sz: usize = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base_i32_u32_4294967295::copy(
                __to_address_i32(buffer.__data_).add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size_ = usize::MAX;
        Self::__reset_internal_buffer(this, wstring___rep::new(buffer));
    }
}

impl string {
    #[inline]
    pub unsafe fn __grow_by_without_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_e0b5f);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_401f7(
            &raw mut guard,
            string___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        rt::ok!(Self::__grow_by(this, __old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add));
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }
}

impl wstring {
    #[inline]
    pub unsafe fn __grow_by_without_replace(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_b3044);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_deee6(
            &raw mut guard,
            wstring___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        Self::__grow_by(this, __old_cap, __delta_cap, __old_sz, __n_copy, __n_del, __n_add);
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }
}

impl string {
    #[inline(never)]
    pub unsafe fn __assign_no_alias_0(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap = Self::__get_long_cap(this);
        let size = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_e0b5f);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_401f7(
            &raw mut guard,
            string___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        let p: *mut i8 = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__to_address_i8(p), __s, __n);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_1(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap: usize = 23;
        let size = Self::__get_short_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_e0b5f);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_401f7(
            &raw mut guard,
            string___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        let p: *mut i8 = Self::__get_short_pointer(this);
        Self::__set_short_size(this, __n);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__to_address_i8(p), __s, __n);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__n), 0);
        this
    }
}

impl wstring {
    #[inline(never)]
    pub unsafe fn __assign_no_alias_0(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap = Self::__get_long_cap(this);
        let size = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_b3044);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_deee6(
            &raw mut guard,
            wstring___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        let p: *mut i32 = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        __char_traits_base_i32_u32_4294967295::copy(__to_address_i32(p), __s, __n);
        __char_traits_base_i32_u32_4294967295::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_1(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap: usize = 5;
        let size = Self::__get_short_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace(
                this,
                cap.wrapping_sub(1),
                __n.wrapping_sub(cap).wrapping_add(1),
                size,
                0,
                size,
                __n,
                __s,
            );
            return this;
        }
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_b3044);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_deee6(
            &raw mut guard,
            wstring___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        let p: *mut i32 = Self::__get_short_pointer(this);
        Self::__set_short_size(this, __n);
        __char_traits_base_i32_u32_4294967295::copy(__to_address_i32(p), __s, __n);
        __char_traits_base_i32_u32_4294967295::assign(p.add(__n), 0);
        this
    }
}

impl string {
    #[inline(never)]
    pub unsafe fn __assign_external_usize(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap = Self::capacity(this);
        let size = Self::size(this);
        if cap >= __n {
            if __n > size {
                Self::__annotate_increase(this, __n.wrapping_sub(size));
            }
            let p = Self::__data(this);
            char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p, __s, __n);
            Self::__null_terminate_at(this, p, __n)
        } else {
            Self::__grow_by_and_replace(this, cap, __n.wrapping_sub(cap), size, 0, size, __n, __s);
            this
        }
    }
}

impl wstring {
    #[inline(never)]
    pub unsafe fn __assign_external_usize(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap = Self::capacity(this);
        let size = Self::size(this);
        if cap >= __n {
            if __n > size {
                Self::__annotate_increase(this, __n.wrapping_sub(size));
            }
            let p = Self::__data(this);
            __char_traits_base_i32_u32_4294967295::move_(p, __s, __n);
            Self::__null_terminate_at(this, p, __n)
        } else {
            Self::__grow_by_and_replace(this, cap, __n.wrapping_sub(cap), size, 0, size, __n, __s);
            this
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn assign_i8_ptr_usize(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2771: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::assign received nullptr\n".as_ptr()));
        Self::__assign_external_usize(this, __s, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn assign_i32_ptr(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2771: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::assign received nullptr\n".as_ptr()));
        Self::__assign_external_usize(this, __s, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn assign_usize_i8(this: *mut Self, __n: usize, __c: i8) -> *mut Self {
        let cap = Self::capacity(this);
        let old_size = Self::size(this);
        if cap < __n {
            Self::__grow_by_without_replace(this, cap, __n.wrapping_sub(cap), old_size, 0, old_size, 0);
            Self::__annotate_increase(this, __n);
        } else if __n > old_size {
            Self::__annotate_increase(this, __n.wrapping_sub(old_size));
        }
        let p = Self::__data(this);
        char_traits_i8::assign_i8_ptr(p, __n, __c);
        Self::__null_terminate_at(this, p, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __n: usize, __c: i32) -> *mut Self {
        let cap = Self::capacity(this);
        let old_size = Self::size(this);
        if cap < __n {
            Self::__grow_by_without_replace(this, cap, __n.wrapping_sub(cap), old_size, 0, old_size, 0);
            Self::__annotate_increase(this, __n);
        } else if __n > old_size {
            Self::__annotate_increase(this, __n.wrapping_sub(old_size));
        }
        let p = Self::__data(this);
        __char_traits_base_i32_u32_4294967295::assign_i32_ptr(p, __n, __c);
        Self::__null_terminate_at(this, p, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __c: i8) -> *mut Self {
        let old_size = Self::size(this);
        if old_size == 0 {
            Self::__annotate_increase(this, 1);
        }
        let mut p = std::ptr::null_mut::<i8>();
        if Self::__is_long(this) {
            p = Self::__get_long_pointer(this);
            Self::__set_long_size(this, 1);
        } else {
            p = Self::__get_short_pointer(this);
            Self::__set_short_size(this, 1);
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, __c);
        p = p.add(1);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, 0);
        if old_size > 1 {
            Self::__annotate_shrink(this, old_size);
        }
        this
    }
}

impl wstring {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __c: i32) -> *mut Self {
        let old_size = Self::size(this);
        if old_size == 0 {
            Self::__annotate_increase(this, 1);
        }
        let mut p = std::ptr::null_mut::<i32>();
        if Self::__is_long(this) {
            p = Self::__get_long_pointer(this);
            Self::__set_long_size(this, 1);
        } else {
            p = Self::__get_short_pointer(this);
            Self::__set_short_size(this, 1);
        }
        __char_traits_base_i32_u32_4294967295::assign(p, __c);
        p = p.add(1);
        __char_traits_base_i32_u32_4294967295::assign(p, 0);
        if old_size > 1 {
            Self::__annotate_shrink(this, old_size);
        }
        this
    }
}

impl string {
    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_d0e05(this: *mut Self, __str: *const Self) -> *mut Self {
        if this as *const Self == __str {
            return this;
        }
        if Self::__is_long(this) {
            return Self::__assign_no_alias_0(this, Self::data_const(__str), Self::size(__str));
        }
        if Self::__is_long(__str) {
            return Self::__assign_no_alias_1(this, Self::data_const(__str), Self::size(__str));
        }
        Self::__annotate_delete(this);
        let mut guard = rt::room!(__Cr___scope_guard___annotate_new_size_e0b5f);
        __Cr___make_scope_guard___annotate_new_size___annotate_new_size_49_401f7(
            &raw mut guard,
            string___annotate_new_size::new(this),
        );
        let ___guard = rt::guard(&raw mut guard);
        (*this).__rep_ = (*__str).__rep_;
        this
    }

    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: true_type) {
        Self::__annotate_delete(this);
        if Self::__is_long(this) {
            Self::__reset_internal_buffer(this, string___rep::new___short(rt::zeroed!(string___short)));
        }
        let str_old_size = Self::size(__str);
        let str_was_short: bool = !Self::__is_long(__str);
        Self::__move_assign_alloc(this, __str);
        (*this).__rep_ = (*__str).__rep_;
        Self::__set_short_size(__str, 0);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(Self::__get_short_pointer(__str).add(0), 0);
        if str_was_short && this != __str {
            Self::__annotate_shrink(__str, str_old_size);
        } else {
            // ASan annotations: was long, so object memory is unpoisoned as new.
            // Or is same as *this, and __annotate_delete() was called.
            Self::__annotate_new(__str, 0);
        }
        // ASan annotations: Guard against `std::string s; s = std::move(s);`
        // You can find more here: https://en.cppreference.com/w/cpp/utility/move
        // Quote: "Unless otherwise specified, all standard library objects that have been moved
        // from are placed in a "valid but unspecified state", meaning the object's class
        // invariants hold (so functions without preconditions, such as the assignment operator,
        // can be safely used on the object after it was moved from):"
        // Quote: "v = std::move(v); // the value of v is unspecified"
        if !Self::__is_long(this) && __str != this {
            // If it is long string, delete was never called on original __str's buffer.
            Self::__annotate_new(this, Self::__get_short_size(this));
        }
    }

    #[inline]
    pub unsafe fn assign_string_ref_usize_usize(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
    ) -> *mut Self {
        let sz = Self::size(__str);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::assign_i8_ptr_usize(this, Self::data_const(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn assign_wstring_ref(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz = Self::size(__str);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        Self::assign_i32_ptr(this, Self::data_const(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }
}

impl string {
    #[inline(never)]
    pub unsafe fn __assign_external(this: *mut Self, __s: *const i8) -> *mut Self {
        Self::__assign_external_usize(this, __s, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }
}

impl wstring {
    #[inline(never)]
    pub unsafe fn __assign_external(this: *mut Self, __s: *const i32) -> *mut Self {
        Self::__assign_external_usize(this, __s, char_traits_i32::__Cr_length_i32_ptr_27660(__s))
    }
}

impl string {
    #[inline]
    pub unsafe fn assign(this: *mut Self, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:2955: libc++ Hardening assertion __s != nullptr failed: string::assign received nullptr\n"
                    .as_ptr()
            )
        );
        let len = char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s);
        Self::__assign_external(this, __s)
    }

    #[inline]
    pub unsafe fn append_i8_ptr_usize(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap = Self::capacity(this);
        let mut sz = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            rt::ok!(Self::__grow_by_and_replace(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                sz,
                0,
                __n,
                __s
            ));
            return this;
        }
        if __n == 0 {
            return this;
        }
        Self::__annotate_increase(this, __n);
        let p = Self::__data(this);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }
}

impl wstring {
    #[inline]
    pub unsafe fn append_i32_ptr_usize(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap = Self::capacity(this);
        let mut sz = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        Self::__annotate_increase(this, __n);
        let p = Self::__data(this);
        __char_traits_base_i32_u32_4294967295::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base_i32_u32_4294967295::assign(p.add(sz), 0);
        this
    }
}

impl string {
    #[inline]
    pub unsafe fn append_usize_i8(this: *mut Self, __n: usize, __c: i8) -> *mut Self {
        if __n == 0 {
            return this;
        }
        let cap = Self::capacity(this);
        let mut sz = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, 0);
        }
        Self::__annotate_increase(this, __n);
        let p = Self::__data(this);
        char_traits_i8::assign_i8_ptr(__to_address_i8(p).add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }
}

impl wstring {
    #[inline]
    pub unsafe fn append_usize_i32(this: *mut Self, __n: usize, __c: i32) -> *mut Self {
        if __n == 0 {
            return this;
        }
        let cap = Self::capacity(this);
        let mut sz = Self::size(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, 0);
        }
        Self::__annotate_increase(this, __n);
        let p = Self::__data(this);
        __char_traits_base_i32_u32_4294967295::assign_i32_ptr(__to_address_i32(p).add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base_i32_u32_4294967295::assign(p.add(sz), 0);
        this
    }
}

impl string {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i8) {
        let mut is_short: bool = !Self::__is_long(this);
        let mut cap: usize = 0;
        let mut sz: usize = 0;
        if is_short {
            cap = (Self::__min_cap as i32 - 1) as usize;
            sz = Self::__get_short_size(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__grow_by_without_replace(this, cap, 1, sz, sz, 0, 0);
            is_short = false;
        }
        Self::__annotate_increase(this, 1);
        let mut p = std::ptr::null_mut::<i8>();
        if is_short {
            p = Self::__get_short_pointer(this).add(sz);
            Self::__set_short_size(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, __c);
        p = p.add(1);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, 0);
    }
}

impl wstring {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i32) {
        let mut is_short: bool = !Self::__is_long(this);
        let mut cap: usize = 0;
        let mut sz: usize = 0;
        if is_short {
            cap = (Self::__min_cap as i32 - 1) as usize;
            sz = Self::__get_short_size(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__grow_by_without_replace(this, cap, 1, sz, sz, 0, 0);
            is_short = false;
        }
        Self::__annotate_increase(this, 1);
        let mut p = std::ptr::null_mut::<i32>();
        if is_short {
            p = Self::__get_short_pointer(this).add(sz);
            Self::__set_short_size(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        __char_traits_base_i32_u32_4294967295::assign(p, __c);
        p = p.add(1);
        __char_traits_base_i32_u32_4294967295::assign(p, 0);
    }
}

impl string {
    #[inline]
    pub unsafe fn append_string_ref_usize_usize(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
    ) -> *mut Self {
        let sz = Self::size(__str);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::append_i8_ptr_usize(this, Self::data_const(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn append_wstring_ref(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz = Self::size(__str);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        Self::append_i32_ptr_usize(this, Self::data_const(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }
}

impl string {
    #[inline]
    pub unsafe fn append(this: *mut Self, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr()
            )
        );
        Self::append_i8_ptr_usize(this, __s, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn append(this: *mut Self, __s: *const i32) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3045: libc++ Hardening assertion __s != nullptr failed: string::append received nullptr\n"
                    .as_ptr()
            )
        );
        Self::append_i32_ptr_usize(this, __s, char_traits_i32::__Cr_length_i32_ptr_27660(__s))
    }
}

impl string {
    #[inline]
    pub unsafe fn insert_usize_i8_ptr_usize(
        this: *mut Self,
        __pos: usize,
        mut __s: *const i8,
        __n: usize,
    ) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr()));
        let mut sz = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let cap = Self::capacity(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        Self::__annotate_increase(this, __n);
        let p = Self::__data(this);
        let n_move: usize = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range_i8_i8_0(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }
}

impl wstring {
    #[inline]
    pub unsafe fn insert_usize_i32_ptr_usize(
        this: *mut Self,
        __pos: usize,
        mut __s: *const i32,
        __n: usize,
    ) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr()));
        let mut sz = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        let cap = Self::capacity(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        Self::__annotate_increase(this, __n);
        let p = Self::__data(this);
        let n_move: usize = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range_i32_i32_0(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            __char_traits_base_i32_u32_4294967295::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        __char_traits_base_i32_u32_4294967295::move_(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base_i32_u32_4294967295::assign(p.add(sz), 0);
        this
    }
}

impl string {
    #[inline]
    pub unsafe fn insert_usize_usize_i8(this: *mut Self, __pos: usize, __n: usize, __c: i8) -> *mut Self {
        let mut sz = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        if __n == 0 {
            return this;
        }
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap.wrapping_sub(sz) >= __n {
            Self::__annotate_increase(this, __n);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(__pos);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n);
            p = __to_address_i8(Self::__get_long_pointer(this));
        }
        char_traits_i8::assign_i8_ptr(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }
}

impl wstring {
    #[inline]
    pub unsafe fn insert_usize_usize_i32(this: *mut Self, __pos: usize, __n: usize, __c: i32) -> *mut Self {
        let mut sz = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        if __n == 0 {
            return this;
        }
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i32>();
        if cap.wrapping_sub(sz) >= __n {
            Self::__annotate_increase(this, __n);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(__pos);
            if n_move != 0 {
                __char_traits_base_i32_u32_4294967295::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n);
            p = __to_address_i32(Self::__get_long_pointer(this));
        }
        __char_traits_base_i32_u32_4294967295::assign_i32_ptr(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        __char_traits_base_i32_u32_4294967295::assign(p.add(sz), 0);
        this
    }
}

impl string {
    #[inline]
    pub unsafe fn insert_usize_string_ref_usize_usize(
        this: *mut Self,
        __pos1: usize,
        __str: *const Self,
        __pos2: usize,
        __n: usize,
    ) -> *mut Self {
        let str_sz = Self::size(__str);
        if __pos2 > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::insert_usize_i8_ptr_usize(
            this,
            __pos1,
            Self::data_const(__str).add(__pos2),
            __n.min(str_sz.wrapping_sub(__pos2)),
        )
    }
}

impl wstring {
    #[inline]
    pub unsafe fn insert_wstring_ref(
        this: *mut Self,
        __pos1: usize,
        __str: *const Self,
        __pos2: usize,
        __n: usize,
    ) -> *mut Self {
        let str_sz = Self::size(__str);
        if __pos2 > str_sz {
            Self::__throw_out_of_range();
        }
        Self::insert_usize_i32_ptr_usize(
            this,
            __pos1,
            Self::data_const(__str).add(__pos2),
            __n.min(str_sz.wrapping_sub(__pos2)),
        )
    }
}

impl string {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __pos: usize, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3149: libc++ Hardening assertion __s != nullptr failed: string::insert received nullptr\n"
                    .as_ptr()
            )
        );
        Self::insert_usize_i8_ptr_usize(this, __pos, __s, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __pos: usize, __s: *const i32) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3149: libc++ Hardening assertion __s != nullptr failed: string::insert received nullptr\n"
                    .as_ptr()
            )
        );
        Self::insert_usize_i32_ptr_usize(this, __pos, __s, char_traits_i32::__Cr_length_i32_ptr_27660(__s))
    }
}

impl string {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __c: i8,
    ) -> __wrap_iter_i8_ptr {
        let a_2 = Self::begin(this);
        let ip = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__pos, a_2) as usize;
        let mut sz = Self::size(this);
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap == sz {
            Self::__grow_by_without_replace(this, cap, 1, sz, ip, 0, 1);
            p = __to_address_i8(Self::__get_long_pointer(this));
        } else {
            Self::__annotate_increase(this, 1);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        Self::__set_size(this, sz);
        Self::begin(this).__Cr_op_add_isize_const_1e180(ip as isize)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn insert___wrap_iter_const_i32_ptr(
        this: *mut Self,
        __pos: __wrap_iter_const_i32_ptr,
        __c: i32,
    ) -> __wrap_iter_i32_ptr {
        let a_2 = Self::begin(this);
        let ip = op_sub_i32_ptr(__pos, a_2) as usize;
        let mut sz = Self::size(this);
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i32>();
        if cap == sz {
            Self::__grow_by_without_replace(this, cap, 1, sz, ip, 0, 1);
            p = __to_address_i32(Self::__get_long_pointer(this));
        } else {
            Self::__annotate_increase(this, 1);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(ip);
            if n_move != 0 {
                __char_traits_base_i32_u32_4294967295::move_(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        __char_traits_base_i32_u32_4294967295::assign(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        __char_traits_base_i32_u32_4294967295::assign(p.add(sz), 0);
        Self::__set_size(this, sz);
        Self::begin(this).op_add(ip as isize)
    }
}

impl string {
    #[inline]
    pub unsafe fn replace_usize_usize_i8_ptr_usize(
        this: *mut Self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: *const i8,
        mut __n2: usize,
    ) -> *mut Self {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr()));
        let sz = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap = Self::capacity(this);
        if cap.wrapping_sub(sz).wrapping_add(__n1) < __n2 {
            Self::__grow_by_and_replace(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
                __s,
            );
            return this;
        }
        let p = Self::__data(this);
        if __n1 != __n2 {
            if __n2 > __n1 {
                Self::__annotate_increase(this, __n2.wrapping_sub(__n1));
            }
            let n_move: usize = sz.wrapping_sub(__pos).wrapping_sub(__n1);
            if n_move != 0 {
                if __n1 > __n2 {
                    char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos), __s, __n2);
                    char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(
                        p.add(__pos).add(__n2),
                        p.add(__pos).add(__n1),
                        n_move,
                    );
                    return Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)));
                }
                if __is_pointer_in_range_i8_i8_0(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) as *const i8 <= __s {
                        __s = __s.add(__n2.wrapping_sub(__n1));
                    } else {
                        char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos), __s, __n1);
                        __pos = __pos.wrapping_add(__n1);
                        __s = __s.add(__n2);
                        __n2 = __n2.wrapping_sub(__n1);
                        __n1 = 0;
                    }
                }
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(
                    p.add(__pos).add(__n2),
                    p.add(__pos).add(__n1),
                    n_move,
                );
            }
        }
        char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos), __s, __n2);
        Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn replace_usize_usize_i32_ptr_usize(
        this: *mut Self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: *const i32,
        mut __n2: usize,
    ) -> *mut Self {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr()));
        let sz = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap = Self::capacity(this);
        if cap.wrapping_sub(sz).wrapping_add(__n1) < __n2 {
            Self::__grow_by_and_replace(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
                __s,
            );
            return this;
        }
        let p = Self::__data(this);
        if __n1 != __n2 {
            if __n2 > __n1 {
                Self::__annotate_increase(this, __n2.wrapping_sub(__n1));
            }
            let n_move: usize = sz.wrapping_sub(__pos).wrapping_sub(__n1);
            if n_move != 0 {
                if __n1 > __n2 {
                    __char_traits_base_i32_u32_4294967295::move_(p.add(__pos), __s, __n2);
                    __char_traits_base_i32_u32_4294967295::move_(
                        p.add(__pos).add(__n2),
                        p.add(__pos).add(__n1),
                        n_move,
                    );
                    return Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)));
                }
                if __is_pointer_in_range_i32_i32_0(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) as *const i32 <= __s {
                        __s = __s.add(__n2.wrapping_sub(__n1));
                    } else {
                        __char_traits_base_i32_u32_4294967295::move_(p.add(__pos), __s, __n1);
                        __pos = __pos.wrapping_add(__n1);
                        __s = __s.add(__n2);
                        __n2 = __n2.wrapping_sub(__n1);
                        __n1 = 0;
                    }
                }
                __char_traits_base_i32_u32_4294967295::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
            }
        }
        __char_traits_base_i32_u32_4294967295::move_(p.add(__pos), __s, __n2);
        Self::__null_terminate_at(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)))
    }
}

impl string {
    #[inline]
    pub unsafe fn replace_usize_usize_usize_i8(
        this: *mut Self,
        __pos: usize,
        mut __n1: usize,
        __n2: usize,
        __c: i8,
    ) -> *mut Self {
        let sz = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = Self::__data(this);
            if __n1 != __n2 {
                if __n2 > __n1 {
                    Self::__annotate_increase(this, __n2.wrapping_sub(__n1));
                }
                let n_move: usize = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(
                        p.add(__pos).add(__n2),
                        p.add(__pos).add(__n1),
                        n_move,
                    );
                }
            }
        } else {
            Self::__grow_by_without_replace(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = __to_address_i8(Self::__get_long_pointer(this));
        }
        char_traits_i8::assign_i8_ptr(p.add(__pos), __n2, __c);
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn replace_usize_usize_usize_i32(
        this: *mut Self,
        __pos: usize,
        mut __n1: usize,
        __n2: usize,
        __c: i32,
    ) -> *mut Self {
        let sz = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i32>();
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = Self::__data(this);
            if __n1 != __n2 {
                if __n2 > __n1 {
                    Self::__annotate_increase(this, __n2.wrapping_sub(__n1));
                }
                let n_move: usize = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    __char_traits_base_i32_u32_4294967295::move_(
                        p.add(__pos).add(__n2),
                        p.add(__pos).add(__n1),
                        n_move,
                    );
                }
            }
        } else {
            Self::__grow_by_without_replace(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = __to_address_i32(Self::__get_long_pointer(this));
        }
        __char_traits_base_i32_u32_4294967295::assign_i32_ptr(p.add(__pos), __n2, __c);
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }
}

impl string {
    #[inline]
    pub unsafe fn replace_usize_usize_string_ref_usize_usize(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> *mut Self {
        let str_sz = Self::size(__str);
        if __pos2 > str_sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::replace_usize_usize_i8_ptr_usize(
            this,
            __pos1,
            __n1,
            Self::data_const(__str).add(__pos2),
            __n2.min(str_sz.wrapping_sub(__pos2)),
        )
    }
}

impl wstring {
    #[inline]
    pub unsafe fn replace_wstring_ref(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> *mut Self {
        let str_sz = Self::size(__str);
        if __pos2 > str_sz {
            Self::__throw_out_of_range();
        }
        Self::replace_usize_usize_i32_ptr_usize(
            this,
            __pos1,
            __n1,
            Self::data_const(__str).add(__pos2),
            __n2.min(str_sz.wrapping_sub(__pos2)),
        )
    }
}

impl string {
    #[inline]
    pub unsafe fn replace(this: *mut Self, __pos: usize, __n1: usize, __s: *const i8) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3262: libc++ Hardening assertion __s != nullptr failed: string::replace received nullptr\n"
                    .as_ptr()
            )
        );
        Self::replace_usize_usize_i8_ptr_usize(this, __pos, __n1, __s, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }
}

impl wstring {
    #[inline]
    pub unsafe fn replace(this: *mut Self, __pos: usize, __n1: usize, __s: *const i32) -> *mut Self {
        rt::check!(
            !__s.is_null(),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:3262: libc++ Hardening assertion __s != nullptr failed: string::replace received nullptr\n"
                    .as_ptr()
            )
        );
        Self::replace_usize_usize_i32_ptr_usize(this, __pos, __n1, __s, char_traits_i32::__Cr_length_i32_ptr_27660(__s))
    }
}

impl string {
    // 'externally instantiated' erase() implementation, called when __n != npos.
    // Does not check __pos against size()
    #[inline(never)]
    pub unsafe fn __erase_external_with_move(this: *mut Self, __pos: usize, mut __n: usize) {
        if __n == 0 {
            return;
        }
        let sz = Self::size(this);
        let p = Self::__data(this);
        __n = __n.min(sz.wrapping_sub(__pos));
        let n_move: usize = sz.wrapping_sub(__pos).wrapping_sub(__n);
        if n_move != 0 {
            char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos), p.add(__pos).add(__n), n_move);
        }
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n));
    }
}

impl wstring {
    #[inline(never)]
    pub unsafe fn __erase_external_with_move(this: *mut Self, __pos: usize, mut __n: usize) {
        if __n == 0 {
            return;
        }
        let sz = Self::size(this);
        let p = Self::__data(this);
        __n = __n.min(sz.wrapping_sub(__pos));
        let n_move: usize = sz.wrapping_sub(__pos).wrapping_sub(__n);
        if n_move != 0 {
            __char_traits_base_i32_u32_4294967295::move_(p.add(__pos), p.add(__pos).add(__n), n_move);
        }
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n));
    }
}

impl string {
    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, __pos: usize, __n: usize) -> *mut Self {
        if __pos > Self::size(this) {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        if __n == usize::MAX {
            Self::__erase_to_end(this, __pos);
        } else {
            Self::__erase_external_with_move(this, __pos, __n);
        }
        this
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3321: libc++ Hardening assertion !empty() failed: string::pop_back(): string is already empty\n".as_ptr()));
        Self::__erase_to_end(this, Self::size(this).wrapping_sub(1));
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let mut old_size: usize = 0;
        if Self::__is_long(this) {
            old_size = Self::__get_long_size(this);
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(Self::__get_long_pointer(this), 0);
            Self::__set_long_size(this, 0);
        } else {
            old_size = Self::__get_short_size(this);
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(Self::__get_short_pointer(this), 0);
            Self::__set_short_size(this, 0);
        }
        Self::__annotate_shrink(this, old_size);
    }

    #[inline]
    pub unsafe fn resize_i8(this: *mut Self, __n: usize, __c: i8) {
        let sz = Self::size(this);
        if __n > sz {
            Self::append_usize_i8(this, __n.wrapping_sub(sz), __c);
        } else {
            Self::__erase_to_end(this, __n);
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn resize_i32(this: *mut Self, __n: usize, __c: i32) {
        let sz = Self::size(this);
        if __n > sz {
            Self::append_usize_i32(this, __n.wrapping_sub(sz), __c);
        } else {
            Self::__erase_to_end(this, __n);
        }
    }
}

impl string {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::max_size(this) {
            {
                Self::__throw_length_error();
                return rt::nothing();
            };
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::capacity(this) {
            return;
        }
        let mut g = rt::room!(string___annotation_guard);
        string___annotation_guard::ctor(&raw mut g, this);
        let ___g = rt::guard(&raw mut g);
        let buffer =
            Self::__allocate_long_buffer_usize(this as *mut allocator_i8, Self::size(this), __requested_capacity);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
            __to_address_i8(buffer.__data_),
            Self::data(this),
            buffer.__size_.wrapping_add(1),
        );
        Self::__reset_internal_buffer(this, string___rep::new(buffer));
    }
}

impl wstring {
    #[inline]
    pub unsafe fn reserve(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::max_size(this) {
            Self::__throw_length_error();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::capacity(this) {
            return;
        }
        let mut g = rt::room!(wstring___annotation_guard);
        wstring___annotation_guard::ctor(&raw mut g, this);
        let ___g = rt::guard(&raw mut g);
        let buffer =
            Self::__allocate_long_buffer_usize(this as *mut allocator_i32, Self::size(this), __requested_capacity);
        __char_traits_base_i32_u32_4294967295::copy(
            __to_address_i32(buffer.__data_),
            Self::data(this),
            buffer.__size_.wrapping_add(1),
        );
        Self::__reset_internal_buffer(this, wstring___rep::new(buffer));
    }
}

impl string {
    #[inline]
    pub unsafe fn at_const(this: *const Self, __n: usize) -> *const i8 {
        if __n >= Self::size(this) {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::op_index_const(this, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn at_const(this: *const Self, __n: usize) -> *const i32 {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        Self::op_index_const(this, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut i8 {
        if __n >= Self::size(this) {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        Self::op_index(this, __n)
    }
}

impl wstring {
    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut i32 {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        Self::op_index(this, __n)
    }
}

impl string {
    #[inline]
    pub unsafe fn copy(this: *const Self, __s: *mut i8, __n: usize, __pos: usize) -> usize {
        let sz = Self::size(this);
        if __pos > sz {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let rlen: usize = __n.min(sz.wrapping_sub(__pos));
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__s, Self::data_const(this).add(__pos), rlen);
        rlen
    }
}

impl wstring {
    #[inline]
    pub unsafe fn copy(this: *const Self, __s: *mut i32, __n: usize, __pos: usize) -> usize {
        let sz = Self::size(this);
        if __pos > sz {
            Self::__throw_out_of_range();
        }
        let rlen: usize = __n.min(sz.wrapping_sub(__pos));
        __char_traits_base_i32_u32_4294967295::copy(__s, Self::data_const(this).add(__pos), rlen);
        rlen
    }
}

impl string {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __str: *mut Self) {
        if !Self::__is_long(this) {
            Self::__annotate_delete(this);
        }
        if this != __str && !Self::__is_long(__str) {
            Self::__annotate_delete(__str);
        }
        swap___rep(&raw mut (*this).__rep_, &raw mut (*__str).__rep_);
        if !Self::__is_long(this) {
            Self::__annotate_new(this, Self::__get_short_size(this));
        }
        if this != __str && !Self::__is_long(__str) {
            Self::__annotate_new(__str, Self::__get_short_size(__str));
        }
    }

    #[inline]
    pub unsafe fn compare_usize_usize_i8_ptr_usize_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i8,
        __n2: usize,
    ) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr()));
        let sz = Self::size(this);
        if __pos1 > sz || __n2 == usize::MAX {
            {
                Self::__throw_out_of_range();
                return rt::nothing();
            };
        }
        let rlen: usize = __n1.min(sz.wrapping_sub(__pos1));
        let mut r = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_13fc9(
            Self::data_const(this).add(__pos1),
            __s,
            rlen.min(__n2),
        );
        if r == 0 {
            if rlen < __n2 {
                r = -1;
            } else if rlen > __n2 {
                r = 1;
            }
        }
        r
    }
}

impl wstring {
    #[inline]
    pub unsafe fn compare_usize_usize_i32_ptr_usize_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i32,
        __n2: usize,
    ) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr()));
        let sz = Self::size(this);
        if __pos1 > sz || __n2 == usize::MAX {
            Self::__throw_out_of_range();
        }
        let rlen: usize = __n1.min(sz.wrapping_sub(__pos1));
        let mut r = char_traits_i32::compare(Self::data_const(this).add(__pos1), __s, rlen.min(__n2));
        if r == 0 {
            if rlen < __n2 {
                r = -1;
            } else if rlen > __n2 {
                r = 1;
            }
        }
        r
    }
}

#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_allocator_i8_string_ref(__lhs: *const string, __rhs: *const string) -> bool {
    let lhs_sz = string::size(__lhs);
    lhs_sz == string::size(__rhs)
        && char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_13fc9(
            string::data_const(__lhs),
            string::data_const(__rhs),
            lhs_sz,
        ) == 0
}

#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_allocator_i8(__lhs: *const string, __rhs: *const i8) -> bool {
    rt::check!(!__rhs.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3510: libc++ Hardening assertion __rhs != nullptr failed: operator==(basic_string, char*): received nullptr\n".as_ptr()));
    let rhs_len = char_traits_i8::__Cr_length_i8_ptr_3c4ac(__rhs);
    if rhs_len != string::size(__lhs) {
        return false;
    }
    rt::ok!(string::compare_usize_usize_i8_ptr_usize_const(__lhs, 0, usize::MAX, __rhs, rhs_len), rt::uncaught()) == 0
}

#[inline]
pub unsafe fn op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
    __lhs: *const string,
    __rhs: *const string,
) -> strong_ordering {
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf(
        string::to_string_view(__lhs),
        string::to_string_view(__rhs),
    )
}

#[inline]
pub unsafe fn op_cmp_i8_char_traits_i8_allocator_i8(__lhs: *const string, __rhs: *const i8) -> strong_ordering {
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf(
        string::to_string_view(__lhs),
        string_view::__Cr_new_i8_ptr_5b92d(__rhs),
    )
}

#[inline]
pub unsafe fn __concatenate_strings_i8_char_traits_i8_allocator_i8(
    ret: *mut string,
    __alloc: allocator_i8,
    __str1: string_view,
    __str2: string_view,
) {
    string::ctor___uninitialized_size_tag(ret, rt::zeroed!(__uninitialized_size_tag), __str1.__Cr_size_const_0a016().wrapping_add(__str2.__Cr_size_const_0a016()), allocator_traits_allocator_i8::__Cr_select_on_container_copy_construction_allocator_i8_0_allocator_i8_ref_396_6293e(__alloc));
    let ___r = rt::guard(ret);
    let ptr = string::__data(ret);
    char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
        ptr,
        __str1.__Cr_data_const_9698f(),
        __str1.__Cr_size_const_0a016(),
    );
    char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
        ptr.add(__str1.__Cr_size_const_0a016()),
        __str2.__Cr_data_const_9698f(),
        __str2.__Cr_size_const_0a016(),
    );
    char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(
        ptr.add(__str1.__Cr_size_const_0a016().wrapping_add(__str2.__Cr_size_const_0a016())),
        0,
    );
    ___r.forget();
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(
    ret: *mut string,
    __lhs: *const string,
    __rhs: *const string,
) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        string::get_allocator(__lhs),
        string::to_string_view(__lhs),
        string::to_string_view(__rhs),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8(ret: *mut string, __lhs: *const i8, __rhs: *const string) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        string::get_allocator(__rhs),
        string_view::__Cr_new_i8_ptr_5b92d(__lhs),
        string::to_string_view(__rhs),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
    ret: *mut string,
    __lhs: *const string,
    __rhs: *const i8,
) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        string::get_allocator(__lhs),
        string::to_string_view(__lhs),
        string_view::__Cr_new_i8_ptr_5b92d(__rhs),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
    ret: *mut string,
    __lhs: *mut string,
    __rhs: *const string,
) {
    string::__Cr_ctor_string_ref_c350e(ret, string::append_string_ref(__lhs, __rhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
    ret: *mut string,
    __lhs: *mut string,
    __rhs: *mut string,
) {
    string::__Cr_ctor_string_ref_c350e(ret, string::append_string_ref(__lhs, __rhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_3740(ret: *mut string, __lhs: *const i8, __rhs: *mut string) {
    string::__Cr_ctor_string_ref_c350e(ret, string::insert(__rhs, 0, __lhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
    ret: *mut string,
    __lhs: *mut string,
    __rhs: *const i8,
) {
    string::__Cr_ctor_string_ref_c350e(ret, string::append(__lhs, __rhs));
}

#[inline]
pub unsafe fn swap_i8_char_traits_i8_allocator_i8(__lhs: *mut string, __rhs: *mut string) {
    string::swap(__lhs, __rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __string_hash_i8_allocator_i8 {
    pub _empty: u8,
}

impl __string_hash_i8_allocator_i8 {
    #[inline]
    pub unsafe fn call(self, __val: *const string) -> usize {
        __do_string_hash_const_i8_ptr(string::data_const(__val), string::data_const(__val).add(string::size(__val)))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_string {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn lits(ret: *mut string, __str: *const i8, __len: usize) {
    string::ctor_i8_ptr(ret, __str, __len, rt::zeroed!(allocator_i8));
}
