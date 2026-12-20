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

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__iterator::distance::{__Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_d2a2d, __Cr_distance_T_T_73_f178b};
use crate::lib::__iterator::istreambuf_iterator::{istreambuf_iterator_i8, op_eq_i8_char_traits_i8};
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __Cr_op_sub_T_T_218_e6543, __wrap_iter};
use crate::lib::__memory::allocate_at_least::{
    __allocate_at_least_allocator_i32, __allocate_at_least_allocator_i8, __allocation_result,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__memory::pointer_traits::{__to_address, pointer_traits};
use crate::lib::__string::char_traits::{
    __char_traits_base, __do_string_hash, __str_find_first_not_of_i32_usize_5821,
    __str_find_first_not_of_i8_usize_7c14, __str_find_first_of_i32_usize_95a8, __str_find_first_of_i8_usize_d8af,
    __str_find_i32_usize_5cdc, __str_find_i32_usize_638e, __str_find_i8_usize_dccf, __str_find_i8_usize_ff0a,
    __str_find_last_not_of_i32_usize_52ed, __str_find_last_not_of_i8_usize_838a, __str_find_last_of_i32_usize_9eeb,
    __str_find_last_of_i8_usize_29d4, __str_rfind_i32_usize_4eea, __str_rfind_i32_usize_8905,
    __str_rfind_i8_usize_b88c, __str_rfind_i8_usize_d1f7, char_traits_i32, char_traits_i8, char_traits_u16,
};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_f6fbb, __exception_guard_exceptions};
use crate::lib::__utility::is_pointer_in_range::{__is_pointer_in_range, __is_pointer_in_range_i8_ptr};
use crate::lib::__utility::no_destroy::__uninitialized_tag;
use crate::lib::__utility::scope_guard::{__make_scope_guard, __scope_guard};
use crate::lib::__utility::swap::__Cr_swap_T_T_41_4e003;
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_f58eb, __Cr___throw_out_of_range_i8_ptr_10fbe};
use crate::lib::string_view::{
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf, basic_string_view,
    basic_string_view___assume_valid,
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
pub struct __padding<const _PaddingSize: usize> {
    pub __padding_: [i8; _PaddingSize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string<_CharT, _Traits = char_traits_i8, T = string___short> {
    pub __rep_: basic_string___rep<_CharT, _Traits, T>,
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

impl rt::Destroy for basic_string<i8> {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_string<i8>) { <basic_string<i8>>::__Cr_dtor_8796b(this) }
}

pub type u16string = basic_string<u16, char_traits_u16, basic_string___short<u16, char_traits_u16>>;

pub type wstring = basic_string<i32, char_traits_i32, wstring___short>;

impl rt::Destroy for wstring {
    #[inline(always)]
    unsafe fn destroy(this: *mut wstring) { wstring::__Cr_dtor_72863(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string___long<_CharT, _Traits = char_traits_i8> {
    pub __data_: *mut _CharT,
    pub __size_: usize,
    pub bits: u64,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_CharT: Copy, _Traits: Copy> basic_string___long<_CharT, _Traits> {
    #[inline(always)]
    pub unsafe fn __cap_(&self) -> usize { rt::bits_get(&raw const self.bits, 0, 63) as usize }

    #[inline(always)]
    pub unsafe fn set___cap_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 0, 63, value as u64) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> usize { rt::bits_get(&raw const self.bits, 63, 1) as usize }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: usize) { rt::bits_set(&raw mut self.bits, 63, 1, value as u64) }
}

impl<_CharT: Copy, _Traits: Copy> basic_string___long<_CharT, _Traits> {
    #[inline]
    pub unsafe fn new(__alloc: __allocation_result<*mut _CharT>, __size: usize) -> Self {
        let mut this = Self { __data_: __alloc.ptr, __size_: __size, bits: 0, _of: std::marker::PhantomData };
        this.set___cap_(__alloc.count);
        this.set___is_long_(true as usize);
        this
    }
}

pub type string_Enum = u32;
impl basic_string<i8> {
    pub const string_Enum___min_cap: string_Enum = if (size_of::<basic_string___long<i8>>() - 1) / size_of::<i8>() > 2 {
        ((size_of::<basic_string___long<i8>>() - 1) / size_of::<i8>()) as u32
    } else {
        2
    };
}

pub type wstring_Enum = u32;
impl wstring {
    pub const wstring_Enum___min_cap: wstring_Enum =
        if (size_of::<basic_string___long<i32, char_traits_i32>>() - 1) / size_of::<i32>() > 2 {
            ((size_of::<basic_string___long<i32, char_traits_i32>>() - 1) / size_of::<i32>()) as u32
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
pub struct basic_string___short<_CharT, _Traits = char_traits_i32, const N: usize = 11, const M: usize = 1> {
    pub __data_: [_CharT; N],
    pub __padding_: __padding<M>,
    pub bits: u8,
    pub _of: std::marker::PhantomData<_Traits>,
}

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize> basic_string___short<_CharT, _Traits, N, M> {
    #[inline(always)]
    pub unsafe fn __size_(&self) -> u8 { rt::bits_get(&raw const self.bits, 0, 7) as u8 }

    #[inline(always)]
    pub unsafe fn set___size_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 0, 7, value as u8) }

    #[inline(always)]
    pub unsafe fn __is_long_(&self) -> u8 { rt::bits_get(&raw const self.bits, 7, 1) as u8 }

    #[inline(always)]
    pub unsafe fn set___is_long_(&mut self, value: u8) { rt::bits_set(&raw mut self.bits, 7, 1, value as u8) }
}

pub type wstring___short = basic_string___short<i32, char_traits_i32, 5, 3>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string___rep<_CharT, _Traits = char_traits_i8, T = string___short> {
    pub __l: basic_string___long<_CharT, _Traits>,
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string___rep<_CharT, _Traits, T> {
    #[inline(always)]
    pub unsafe fn __s(&self) -> *mut T { &raw const *self as *mut T }
}

pub type u16string___rep = basic_string___rep<u16, char_traits_u16, basic_string___short<u16, char_traits_u16>>;

pub type wstring___rep = basic_string___rep<i32, char_traits_i32, wstring___short>;

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string___rep<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn new___short(__r: T) -> Self {
        let mut this = Self { __l: rt::room::<basic_string___long<_CharT, _Traits>>(), _of: std::marker::PhantomData };
        *this.__s() = __r;
        this
    }

    #[inline]
    pub unsafe fn new(__r: basic_string___long<_CharT, _Traits>) -> Self {
        Self { __l: __r, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new___uninitialized_tag(p1: __uninitialized_tag) -> Self {
        Self { __l: rt::room::<basic_string___long<_CharT, _Traits>>(), _of: std::marker::PhantomData }
    }
}

/// annotate the string with its size() at scope exit. The string has to be in a valid state at that point.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string___annotate_new_size<_CharT, _Traits = char_traits_i8, T = string___short> {
    pub __str_: *mut basic_string<_CharT, _Traits, T>,
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

pub type u16string___annotate_new_size =
    basic_string___annotate_new_size<u16, char_traits_u16, basic_string___short<u16, char_traits_u16>>;

pub type wstring___annotate_new_size = basic_string___annotate_new_size<i32, char_traits_i32, wstring___short>;

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string___annotate_new_size<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn new(__str: *mut basic_string<_CharT, _Traits, T>) -> Self {
        Self { __str_: __str, _of: std::marker::PhantomData }
    }
}

impl basic_string<i8> {
    /// Construct a string with the given allocator and enough storage to hold `__size` characters, but
    /// don't initialize the characters. The contents of the string, including the null terminator, must be
    /// initialized separately.
    #[inline]
    pub unsafe fn ctor___uninitialized_size_tag_usize_allocator_i8_ref(
        this: *mut Self,
        p1: __uninitialized_size_tag,
        __size: usize,
        __a: allocator<i8>,
    ) {
        Self::__Cr___init_internal_buffer_usize_9b7fd(this, __size);
    }

    #[inline]
    pub unsafe fn ctor_allocator_i8_ref(this: *mut Self, __a: allocator<i8>) {
        (*this).__rep_ = rt::zeroed!(basic_string___rep<i8>);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_366d5(this: *mut Self, __str: *const Self) {
        _ = allocator_traits::<allocator<i8>>::select_on_container_copy_construction(allocator::<i8> {
            _empty: 0,
            _of: std::marker::PhantomData,
        });
        if !Self::__Cr___is_long_const_a7063(__str) {
            (*this).__rep_ = (*__str).__rep_;
        } else {
            Self::__init_copy_ctor_external(this, Self::__get_long_pointer_const(__str), Self::__get_long_size(__str));
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_c350e(this: *mut Self, __str: *mut Self) {
        (*this).__rep_ = (*__str).__rep_;
        (*__str).__rep_ = rt::zeroed!(basic_string___rep<i8>);
        if !Self::__Cr___is_long_const_a7063(this) {}
    }

    #[inline]
    pub unsafe fn ctor_0(this: *mut Self, __s: *const i8, __a: allocator<i8>) {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1012: libc++ Hardening assertion __s != nullptr failed: basic_string(const char*, allocator) detected nullptr\n".as_ptr()));
        Self::__init_i8_ptr(this, __s, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s));
    }

    #[inline]
    pub unsafe fn ctor_0_usize_i8_allocator_i8_ref_1051(this: *mut Self, __n: usize, __c: i8, __a: allocator<i8>) {
        rt::ok!(Self::__init(this, __n, __c));
    }

    #[inline]
    pub unsafe fn ctor_string_ref_usize_usize_allocator_i8_ref(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
        __a: allocator<i8>,
    ) {
        let str_sz: usize = Self::__Cr_size_const_a6eef(__str);
        if __pos > str_sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        Self::__init_i8_ptr(this, Self::__Cr_data_const_40dc9(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }

    #[inline]
    pub unsafe fn ctor_string_view_0(this: *mut Self, __t: basic_string_view<i8, char_traits_i8>, __a: allocator<i8>) {
        let sv = __t;
        Self::__init_i8_ptr(this, sv.data(), sv.size());
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_0(this: *mut Self, __first: *mut i8, __last: *mut i8, __a: allocator<i8>) {
        Self::__Cr___init_i8_ptr_0_i8_ptr_i8_ptr_2633_8e6eb(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_const_i8_ptr_0(this: *mut Self, __first: *const i8, __last: *const i8, __a: allocator<i8>) {
        rt::ok!(Self::__Cr___init_const_i8_ptr_0_i8_ptr_i8_ptr_2633_b57c2(this, __first, __last));
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __a: allocator<i8>,
    ) {
        Self::__init___wrap_iter_i8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor_istreambuf_iterator_i8_0(
        this: *mut Self,
        __first: istreambuf_iterator_i8,
        __last: istreambuf_iterator_i8,
        __a: allocator<i8>,
    ) {
        Self::__init_istreambuf_iterator_i8_0(this, __first, __last);
    }

    /// TODO(boomanaiden154): Once we mark this in destructors as dead on return,
    /// we can use a normal call to __reset_internal_buffer and remove the extra
    /// __rep constructor.
    #[inline]
    pub unsafe fn __Cr_dtor_8796b(this: *mut Self) {
        Self::__Cr___reset_internal_buffer___rep_d0a54(
            this,
            <basic_string___rep<i8>>::new___uninitialized_tag(rt::zeroed!(__uninitialized_tag)),
        );
    }

    #[inline]
    pub unsafe fn to_string_view(this: *const Self) -> basic_string_view<i8, char_traits_i8> {
        basic_string_view::<i8, char_traits_i8>::new___assume_valid(
            rt::zeroed!(basic_string_view___assume_valid<i8>),
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
        )
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_7549b(this: *mut Self, __str: *mut Self) -> *mut Self {
        Self::__move_assign(this, __str, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn op_assign_i8_ptr(this: *mut Self, __s: *const i8) -> *mut Self { Self::assign(this, __s) }

    #[inline]
    pub unsafe fn __Cr_begin_97e26(this: *mut Self) -> __wrap_iter<*mut i8> {
        Self::__make_iterator(this, Self::__Cr___get_pointer_61263(this))
    }

    #[inline]
    pub unsafe fn __Cr_begin_const_a7072(this: *const Self) -> __wrap_iter<*const i8> {
        Self::__make_const_iterator(this, Self::__Cr___get_pointer_const_b395d(this))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut i8> {
        Self::__make_iterator(this, Self::__Cr___get_pointer_61263(this).add(Self::__Cr_size_const_a6eef(this)))
    }

    #[inline]
    pub unsafe fn __Cr_end_const_83253(this: *const Self) -> __wrap_iter<*const i8> {
        Self::__make_const_iterator(
            this,
            Self::__Cr___get_pointer_const_b395d(this).add(Self::__Cr_size_const_a6eef(this)),
        )
    }

    #[inline]
    pub unsafe fn __Cr_size_const_a6eef(this: *const Self) -> usize {
        if Self::__Cr___is_long_const_a7063(this) {
            Self::__get_long_size(this)
        } else {
            Self::__Cr___get_short_size_const_bd0a1(this)
        }
    }

    #[inline]
    pub unsafe fn __Cr_length_const_f9999(this: *const Self) -> usize { Self::__Cr_size_const_a6eef(this) }

    #[inline]
    pub unsafe fn __Cr_capacity_const_ace72(this: *const Self) -> usize {
        (if Self::__Cr___is_long_const_a7063(this) {
            Self::__get_long_cap(this)
        } else {
            Self::string_Enum___min_cap as usize
        })
        .wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_e5ae4(this: *mut Self, __n: usize) { Self::resize_i8(this, __n, 0); }

    #[inline]
    pub unsafe fn __Cr_empty_const_672c8(this: *const Self) -> bool { Self::__Cr_size_const_a6eef(this) == 0 }

    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_95e27(this: *const Self, __pos: usize) -> *const i8 {
        rt::check!(
            __pos <= Self::__Cr_size_const_a6eef(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1268: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__Cr_data_const_40dc9(this).add(__pos)
    }

    #[inline]
    pub unsafe fn __Cr_op_index_usize_7901d(this: *mut Self, __pos: usize) -> *mut i8 {
        rt::check!(
            __pos <= Self::__Cr_size_const_a6eef(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1277: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__Cr___get_pointer_61263(this).add(__pos)
    }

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
        Self::append_i8_ptr_usize(this, Self::__Cr_data_const_40dc9(__str), Self::__Cr_size_const_a6eef(__str))
    }

    #[inline]
    pub unsafe fn append_const_i8_ptr_0(this: *mut Self, __first: *const i8, __last: *const i8) -> *mut Self {
        let sz: usize = Self::__Cr_size_const_a6eef(this);
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let n = __Cr_distance_T_T_73_8171f::<i8>(__first, __last) as usize;
        if n == 0 {
            return this;
        }
        if !Self::__addr_in_range_i8(this, __first) {
            if cap.wrapping_sub(sz) < n {
                rt::ok!(Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                    this,
                    cap,
                    sz.wrapping_add(n).wrapping_sub(cap),
                    sz,
                    sz,
                    0,
                    0
                ));
            }
            let end: *mut i8 = Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(
                __first,
                __last,
                Self::__Cr___data_f7e7a(this).add(sz),
            );
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
            Self::__Cr___set_size_usize_3258d(this, sz.wrapping_add(n));
            this
        } else {
            rt::local!(temp, Self);
            rt::ok!(Self::ctor_const_i8_ptr_0(
                temp,
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData }
            ));
            let _temp = rt::guard(temp);
            rt::ok!(Self::append_i8_ptr_usize(
                this,
                Self::__Cr_data_const_40dc9(temp),
                Self::__Cr_size_const_a6eef(temp)
            ))
        }
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut i8 {
        rt::check!(
            !Self::__Cr_empty_const_672c8(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1410: libc++ Hardening assertion !empty() failed: string::back(): string is empty\n".as_ptr()
            )
        );
        Self::__Cr___get_pointer_61263(this).add(Self::__Cr_size_const_a6eef(this)).sub(1)
    }

    #[inline]
    pub unsafe fn replace_usize_usize_string_ref(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
    ) -> *mut Self {
        Self::replace_usize_usize_i8_ptr_usize(
            this,
            __pos1,
            __n1,
            Self::__Cr_data_const_40dc9(__str),
            Self::__Cr_size_const_a6eef(__str),
        )
    }

    #[inline]
    pub unsafe fn __Cr_substr_usize_usize_const_bd081(ret: *mut Self, this: *const Self, __pos: usize, __n: usize) {
        rt::ok!(Self::ctor_string_ref_usize_usize_allocator_i8_ref(ret, this, __pos, __n, rt::zeroed!(allocator<i8>)));
    }

    // [string.ops]
    // ------------

    #[inline]
    pub unsafe fn __Cr_c_str_const_e0295(this: *const Self) -> *const i8 { Self::__Cr_data_const_40dc9(this) }

    #[inline]
    pub unsafe fn __Cr_data_const_40dc9(this: *const Self) -> *const i8 { Self::__Cr___get_pointer_const_b395d(this) }

    #[inline]
    pub unsafe fn __Cr_data_2ff9e(this: *mut Self) -> *mut i8 { Self::__Cr___get_pointer_61263(this) }

    #[inline]
    pub unsafe fn __Cr___data_f7e7a(this: *mut Self) -> *mut i8 { Self::__Cr___get_pointer_61263(this) }

    // find

    #[inline]
    pub unsafe fn find_string_ref(this: *const Self, __str: *const Self, __pos: usize) -> usize {
        Self::find_i8_ptr_usize_usize_const(
            this,
            Self::__Cr_data_const_40dc9(__str),
            __pos,
            Self::__Cr_size_const_a6eef(__str),
        )
    }

    #[inline]
    pub unsafe fn find_i8_ptr_usize_usize_const(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        __str_find_i8_usize_dccf(Self::__Cr_data_const_40dc9(this), Self::__Cr_size_const_a6eef(this), __s, __pos, __n)
    }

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
        __str_find_i8_usize_ff0a(Self::__Cr_data_const_40dc9(this), Self::__Cr_size_const_a6eef(this), __c, __pos)
    }

    #[inline]
    pub unsafe fn rfind_i8_ptr_usize_usize_const(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i8_usize_d1f7(Self::__Cr_data_const_40dc9(this), Self::__Cr_size_const_a6eef(this), __s, __pos, __n)
    }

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
        __str_rfind_i8_usize_b88c(Self::__Cr_data_const_40dc9(this), Self::__Cr_size_const_a6eef(this), __c, __pos)
    }

    #[inline]
    pub unsafe fn find_first_of_usize(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1821: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr()));
        __str_find_first_of_i8_usize_d8af(
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
            __s,
            __pos,
            __n,
        )
    }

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
        __str_find_last_of_i8_usize_29d4(
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn find_first_not_of_usize(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        __str_find_first_not_of_i8_usize_7c14(
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn find_first_not_of(this: *const Self, __s: *const i8, __pos: usize) -> usize {
        rt::check!(!__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1891: libc++ Hardening assertion __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        Self::find_first_not_of_usize(this, __s, __pos, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

    #[inline]
    pub unsafe fn find_last_not_of_i8_ptr(this: *const Self, __s: *const i8, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1917: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_not_of(): received nullptr\n".as_ptr()));
        __str_find_last_not_of_i8_usize_838a(
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn compare_usize_usize_string_ref_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
    ) -> i32 {
        Self::compare_usize_usize_i8_ptr_usize_const(
            this,
            __pos1,
            __n1,
            Self::__Cr_data_const_40dc9(__str),
            Self::__Cr_size_const_a6eef(__str),
        )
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

    #[inline]
    pub unsafe fn compare_string_view_0_usize(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __t: basic_string_view<i8, char_traits_i8>,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        Self::to_string_view(this)
            .__Cr_substr_usize_usize_const_c71a1(__pos1, __n1)
            .__Cr_compare_string_view_const_96d59(sv.__Cr_substr_usize_usize_const_c71a1(__pos2, __n2))
    }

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

    // starts_with

    #[inline]
    pub unsafe fn starts_with_string_view(this: *const Self, __sv: basic_string_view<i8, char_traits_i8>) -> bool {
        basic_string_view::<i8, char_traits_i8>::new___assume_valid(
            rt::zeroed!(basic_string_view___assume_valid<i8>),
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
        )
        .__Cr_starts_with_string_view_const_2b1d5(__sv)
    }

    #[inline]
    pub unsafe fn starts_with(this: *const Self, __s: *const i8) -> bool {
        Self::starts_with_string_view(this, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_5b92d(__s))
    }

    #[inline]
    pub unsafe fn __Cr___is_long_const_a7063(this: *const Self) -> bool { (*(*this).__rep_.__s()).__is_long_() != 0 }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i8_ptr_i8_ptr(
        __first: *mut i8,
        __last: *mut i8,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__dest, __first, rt::ptr_diff(__last, __first) as usize);
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(
        __first: *const i8,
        __last: *const i8,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__dest, __first, rt::ptr_diff(__last, __first) as usize);
        __dest.offset(rt::ptr_diff(__last, __first))
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_ba2e(
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __dest: *mut i8,
    ) -> *mut i8 {
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
            __dest,
            __to_address::<*mut i8>(__first),
            __Cr_op_sub_T_T_218_cf9af::<i8>(__last, __first) as usize,
        );
        __dest.offset(__Cr_op_sub_T_T_218_cf9af::<i8>(__last, __first))
    }

    // internal buffer accessors
    // -------------------------

    #[inline]
    pub unsafe fn __Cr___set_short_size_usize_87f44(this: *mut Self, __s: usize) {
        (*(*this).__rep_.__s()).set___size_(__s as u8);
        (*(*this).__rep_.__s()).set___is_long_(false as u8);
    }

    #[inline]
    pub unsafe fn __Cr___get_short_size_const_bd0a1(this: *const Self) -> usize {
        (*(*this).__rep_.__s()).__size_() as usize
    }

    #[inline]
    pub unsafe fn __Cr___set_size_usize_3258d(this: *mut Self, __s: usize) {
        if Self::__Cr___is_long_const_a7063(this) {
            Self::__set_long_size(this, __s);
        } else {
            Self::__Cr___set_short_size_usize_87f44(this, __s);
        }
    }

    #[inline]
    pub unsafe fn __Cr___get_short_pointer_6e53c(this: *mut Self) -> *mut i8 {
        pointer_traits::<*mut i8>::pointer_to(&raw mut (*(*this).__rep_.__s()).__data_[0])
    }

    #[inline]
    pub unsafe fn __Cr___get_short_pointer_const_8f9a5(this: *const Self) -> *const i8 {
        pointer_traits::<*const i8>::pointer_to(&raw const (*(*this).__rep_.__s()).__data_[0])
    }

    #[inline]
    pub unsafe fn __Cr___get_pointer_61263(this: *mut Self) -> *mut i8 {
        if Self::__Cr___is_long_const_a7063(this) {
            Self::__get_long_pointer(this)
        } else {
            Self::__Cr___get_short_pointer_6e53c(this)
        }
    }

    #[inline]
    pub unsafe fn __Cr___get_pointer_const_b395d(this: *const Self) -> *const i8 {
        if Self::__Cr___is_long_const_a7063(this) {
            Self::__get_long_pointer_const(this)
        } else {
            Self::__Cr___get_short_pointer_const_8f9a5(this)
        }
    }

    // Internal buffer management
    // --------------------------
    //
    // These functions are only responsible for managing the buffer itself, not the value inside the buffer. As such,
    // none of these facilities ensure that there is a null terminator at `data()[size()]`.

    /// Allocate a buffer of __capacity size with __alloc and return it
    #[inline]
    pub unsafe fn __allocate_long_buffer_usize(
        __alloc: *mut allocator<i8>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string___long<i8> {
        let buffer: __allocation_result<*mut i8> = rt::ok!(__allocate_at_least_allocator_i8(
            __alloc,
            Self::__Cr___align_allocation_size_usize_64001::<16, { Self::string_Enum___min_cap }>(__min_capacity)
        ));
        <basic_string___long<i8>>::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer(__alloc: *mut allocator<i8>, __size: usize) -> basic_string___long<i8> {
        rt::ok!(Self::__allocate_long_buffer_usize(__alloc, __size, __size))
    }

    /// Replace the current buffer with __new_rep. Deallocate the old long buffer if it exists.
    #[inline]
    pub unsafe fn __Cr___reset_internal_buffer___rep_d0a54(this: *mut Self, __new_rep: basic_string___rep<i8>) {
        if Self::__Cr___is_long_const_a7063(this) {
            allocator_traits::<allocator<i8>>::__Cr_deallocate_T_T_usize_80f13(
                this as *mut allocator<i8>,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep_ = __new_rep;
    }

    /// Initialize the internal buffer to hold __size elements
    /// The elements and null terminator have to be set by the caller
    #[inline]
    pub unsafe fn __Cr___init_internal_buffer_usize_9b7fd(this: *mut Self, __size: usize) -> *mut i8 {
        if __size > Self::__Cr_max_size_const_cb217(this) {
            {
                Self::__Cr___throw_length_error_595ea();
                return rt::nothing();
            };
        }
        if Self::__fits_in_sso::<{ Self::string_Enum___min_cap }>(__size) {
            Self::__Cr___set_short_size_usize_87f44(this, __size);
            Self::__Cr___get_short_pointer_6e53c(this)
        } else {
            (*this).__rep_.__l = rt::ok!(Self::__allocate_long_buffer(this as *mut allocator<i8>, __size));
            Self::__get_long_pointer(this)
        }
    }

    #[inline]
    pub unsafe fn __Cr___get_amortized_growth_capacity_usize_25756(
        this: *mut Self,
        __required_capacity: usize,
    ) -> usize {
        let max_size: usize = Self::__Cr_max_size_const_cb217(this);
        if __required_capacity > max_size {
            {
                Self::__Cr___throw_length_error_595ea();
                return rt::nothing();
            };
        }
        let current_cap: usize = Self::__Cr_capacity_const_ace72(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __Cr___erase_to_end_usize_a5154(this: *mut Self, __pos: usize) {
        Self::__null_terminate_at(this, Self::__Cr___data_f7e7a(this), __pos);
    }

    #[inline]
    pub unsafe fn __null_terminate_at(this: *mut Self, __p: *mut i8, __newsz: usize) -> *mut Self {
        Self::__Cr___set_size_usize_3258d(this, __newsz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(__p.add(__newsz), 0);
        this
    }

    #[inline]
    pub unsafe fn __addr_in_range_i8(this: *const Self, __v: *const i8) -> bool {
        __is_pointer_in_range::<i8>(
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_data_const_40dc9(this).add(Self::__Cr_size_const_a6eef(this)).add(1),
            __v,
        )
    }

    #[inline]
    pub unsafe fn __Cr___throw_length_error_595ea() {
        {
            __Cr___throw_length_error_i8_ptr_f58eb(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __Cr___throw_out_of_range_eacda() {
        {
            __Cr___throw_out_of_range_i8_ptr_10fbe(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __init_i8_ptr(this: *mut Self, __s: *const i8, __sz: usize) {
        let p: *mut i8 = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(p, __s, __sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__sz), 0);
    }

    /// Slow path for the (inlined) copy constructor for 'long' strings.
    /// Always externally instantiated and not inlined.
    /// Requires that __s is zero terminated.
    /// The main reason for this function to exist is because for unstable, we
    /// want to allow inlining of the copy constructor. However, we don't want
    /// to call the __init() functions as those are marked as inline which may
    /// result in over-aggressive inlining by the compiler, where our aim is
    /// to only inline the fast path code directly in the ctor.
    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external(this: *mut Self, __s: *const i8, __sz: usize) {
        let p: *mut i8 = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __init(this: *mut Self, __n: usize, __c: i8) {
        let p: *mut i8 = rt::ok!(Self::__Cr___init_internal_buffer_usize_9b7fd(this, __n));
        char_traits_i8::assign_i8_ptr(p, __n, __c);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__n), 0);
    }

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
        (*this).__rep_ = rt::zeroed!(basic_string___rep<i8>);
        let mut guard =
            rt::room!(__exception_guard_exceptions<basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8>>);
        __Cr___make_exception_guard_T_135_f6fbb::<basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8>>(
            &raw mut guard,
            basic_string___init_with_sentinel_Lambda::<istreambuf_iterator_i8> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        let _guard = rt::guard(&raw mut guard);
        while !op_eq_i8_char_traits_i8(&raw const __first, &raw const __last) {
            Self::push_back(this, istreambuf_iterator_i8::op_deref(&raw const __first));
            istreambuf_iterator_i8::op_inc(&raw mut __first);
        }
        __exception_guard_exceptions::<basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8>>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __Cr___init_i8_ptr_0_i8_ptr_i8_ptr_2633_8e6eb(this: *mut Self, __first: *mut i8, __last: *mut i8) {
        let sz = __Cr_distance_T_T_73_f178b::<i8>(__first, __last) as usize;
        Self::__Cr___init_with_size_i8_ptr_i8_ptr_i8_ptr_i8_ptr_usize_2641_bff1c(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __Cr___init_const_i8_ptr_0_i8_ptr_i8_ptr_2633_b57c2(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
    ) {
        let sz = __Cr_distance_T_T_73_8171f::<i8>(__first, __last) as usize;
        rt::ok!(Self::__Cr___init_with_size_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_2641_1bfd7(
            this, __first, __last, sz
        ));
    }

    #[inline]
    pub unsafe fn __init___wrap_iter_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
    ) {
        let sz = __Cr_distance_T_T_73_d2a2d::<i8>(__first, __last) as usize;
        Self::__init_with_size_b135(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_i8_ptr_i8_ptr_i8_ptr_i8_ptr_usize_2641_bff1c(
        this: *mut Self,
        __first: *mut i8,
        __last: *mut i8,
        __sz: usize,
    ) {
        let p: *mut i8 = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        let mut guard = rt::room!(__exception_guard_exceptions<string___init_with_size_i8_ptr_i8_ptr_Lambda>);
        __Cr___make_exception_guard_T_135_f6fbb::<string___init_with_size_i8_ptr_i8_ptr_Lambda>(
            &raw mut guard,
            string___init_with_size_i8_ptr_i8_ptr_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let _guard = rt::guard(&raw mut guard);
        let end: *mut i8 = Self::__copy_non_overlapping_range_i8_ptr_i8_ptr(__first, __last, p);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
        __exception_guard_exceptions::<string___init_with_size_i8_ptr_i8_ptr_Lambda>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_const_i8_ptr_const_i8_ptr_i8_ptr_i8_ptr_usize_2641_1bfd7(
        this: *mut Self,
        __first: *const i8,
        __last: *const i8,
        __sz: usize,
    ) {
        let p: *mut i8 = rt::ok!(Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz));
        let mut guard =
            rt::room!(__exception_guard_exceptions<string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>);
        __Cr___make_exception_guard_T_135_f6fbb::<string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>(
            &raw mut guard,
            string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let _guard = rt::guard(&raw mut guard);
        let end: *mut i8 = Self::__copy_non_overlapping_range_const_i8_ptr_const_i8_ptr(__first, __last, p);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
        __exception_guard_exceptions::<string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_b135(
        this: *mut Self,
        __first: __wrap_iter<*mut i8>,
        __last: __wrap_iter<*mut i8>,
        __sz: usize,
    ) {
        let p: *mut i8 = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        let mut guard = rt::room!(__exception_guard_exceptions<string___init_with_size_b135_Lambda>);
        __Cr___make_exception_guard_T_135_f6fbb::<string___init_with_size_b135_Lambda>(
            &raw mut guard,
            string___init_with_size_b135_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let _guard = rt::guard(&raw mut guard);
        let end: *mut i8 = Self::__copy_non_overlapping_range_ba2e(__first, __last, p);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(end, 0);
        __exception_guard_exceptions::<string___init_with_size_b135_Lambda>::__complete(&raw mut guard);
    }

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
        let mut buffer: basic_string___long<i8> = rt::ok!(Self::__allocate_long_buffer_usize(
            this as *mut allocator<i8>,
            0,
            rt::ok!(Self::__Cr___get_amortized_growth_capacity_usize_25756(this, __old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p: *mut i8 = Self::__Cr___data_f7e7a(this);
        let mut guard = rt::room!(__scope_guard<basic_string___annotate_new_size<i8>>);
        __make_scope_guard::<basic_string___annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string___annotate_new_size<i8>>::new(this),
        );
        if __n_copy != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(buffer.__data_, old_p, __n_copy);
        }
        if __n_add != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(buffer.__data_.add(__n_copy), __p_new_stuff, __n_add);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
                buffer.__data_.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size_ = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(buffer.__data_.add(buffer.__size_), 0);
        Self::__Cr___reset_internal_buffer___rep_d0a54(this, <basic_string___rep<i8>>::new(buffer));
    }

    /// __grow_by is deprecated because it does not set the size. It may not update the size when the size is changed, and it
    /// may also not set the size at all when the string was short initially. This leads to unpredictable size value. It is
    /// not removed or changed to avoid breaking the ABI.
    #[inline]
    pub unsafe fn __Cr___grow_by_usize_usize_usize_usize_usize_usize_7ddf1(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer: basic_string___long<i8> = rt::ok!(Self::__allocate_long_buffer_usize(
            this as *mut allocator<i8>,
            0,
            rt::ok!(Self::__Cr___get_amortized_growth_capacity_usize_25756(this, __old_cap.wrapping_add(__delta_cap)))
        ));
        let old_p: *mut i8 = Self::__Cr___data_f7e7a(this);
        if __n_copy != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(buffer.__data_, old_p, __n_copy);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
                buffer.__data_.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size_ = usize::MAX;
        Self::__Cr___reset_internal_buffer___rep_d0a54(this, <basic_string___rep<i8>>::new(buffer));
    }

    #[inline]
    pub unsafe fn __Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut guard = rt::room!(__scope_guard<basic_string___annotate_new_size<i8>>);
        __make_scope_guard::<basic_string___annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string___annotate_new_size<i8>>::new(this),
        );
        rt::ok!(Self::__Cr___grow_by_usize_usize_usize_usize_usize_usize_7ddf1(
            this,
            __old_cap,
            __delta_cap,
            __old_sz,
            __n_copy,
            __n_del,
            __n_add
        ));
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    /// __assign_no_alias is invoked for assignment operations where we
    /// have proof that the input does not alias the current instance.
    /// For example, operator=(basic_string) performs a 'self' check.
    #[inline(never)]
    pub unsafe fn __assign_no_alias_0(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap: usize = Self::__get_long_cap(this);
        let size: usize = Self::__get_long_size(this);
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
        let mut guard = rt::room!(__scope_guard<basic_string___annotate_new_size<i8>>);
        __make_scope_guard::<basic_string___annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string___annotate_new_size<i8>>::new(this),
        );
        let p: *mut i8 = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(p, __s, __n);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_1(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap: usize = 23;
        let size: usize = Self::__Cr___get_short_size_const_bd0a1(this);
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
        let mut guard = rt::room!(__scope_guard<basic_string___annotate_new_size<i8>>);
        __make_scope_guard::<basic_string___annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string___annotate_new_size<i8>>::new(this),
        );
        let p: *mut i8 = Self::__Cr___get_short_pointer_6e53c(this);
        Self::__Cr___set_short_size_usize_87f44(this, __n);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(p, __s, __n);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_external_usize(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let size: usize = Self::__Cr_size_const_a6eef(this);
        if cap >= __n {
            let p: *mut i8 = Self::__Cr___data_f7e7a(this);
            char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p, __s, __n);
            Self::__null_terminate_at(this, p, __n)
        } else {
            Self::__grow_by_and_replace(this, cap, __n.wrapping_sub(cap), size, 0, size, __n, __s);
            this
        }
    }

    #[inline]
    pub unsafe fn assign_i8_ptr_usize(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2771: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::assign received nullptr\n".as_ptr()));
        Self::__assign_external_usize(this, __s, __n)
    }

    #[inline]
    pub unsafe fn assign_usize_i8(this: *mut Self, __n: usize, __c: i8) -> *mut Self {
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let old_size: usize = Self::__Cr_size_const_a6eef(this);
        if cap < __n {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                __n.wrapping_sub(cap),
                old_size,
                0,
                old_size,
                0,
            );
        }
        let p: *mut i8 = Self::__Cr___data_f7e7a(this);
        char_traits_i8::assign_i8_ptr(p, __n, __c);
        Self::__null_terminate_at(this, p, __n)
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __c: i8) -> *mut Self {
        let mut p: *mut i8;
        if Self::__Cr___is_long_const_a7063(this) {
            p = Self::__get_long_pointer(this);
            Self::__set_long_size(this, 1);
        } else {
            p = Self::__Cr___get_short_pointer_6e53c(this);
            Self::__Cr___set_short_size_usize_87f44(this, 1);
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, __c);
        p = p.add(1);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, 0);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_string_ref_d0e05(this: *mut Self, __str: *const Self) -> *mut Self {
        if this as *const Self == __str {
            return this;
        }
        if Self::__Cr___is_long_const_a7063(this) {
            return Self::__assign_no_alias_0(
                this,
                Self::__Cr_data_const_40dc9(__str),
                Self::__Cr_size_const_a6eef(__str),
            );
        }
        if Self::__Cr___is_long_const_a7063(__str) {
            return Self::__assign_no_alias_1(
                this,
                Self::__Cr_data_const_40dc9(__str),
                Self::__Cr_size_const_a6eef(__str),
            );
        }
        let mut guard = rt::room!(__scope_guard<basic_string___annotate_new_size<i8>>);
        __make_scope_guard::<basic_string___annotate_new_size<i8>>(
            &raw mut guard,
            <basic_string___annotate_new_size<i8>>::new(this),
        );
        (*this).__rep_ = (*__str).__rep_;
        this
    }

    #[inline]
    pub unsafe fn __move_assign(this: *mut Self, __str: *mut Self, p2: integral_constant<bool>) {
        if Self::__Cr___is_long_const_a7063(this) {
            Self::__Cr___reset_internal_buffer___rep_d0a54(
                this,
                <basic_string___rep<i8>>::new___short(rt::zeroed!(string___short)),
            );
        }
        let str_was_short: bool = !Self::__Cr___is_long_const_a7063(__str);
        Self::__move_assign_alloc(this, __str);
        (*this).__rep_ = (*__str).__rep_;
        Self::__Cr___set_short_size_usize_87f44(__str, 0);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(Self::__Cr___get_short_pointer_6e53c(__str).add(0), 0);
        if !(str_was_short && this != __str) {
            // ASan annotations: was long, so object memory is unpoisoned as new.
            // Or is same as *this, and __annotate_delete() was called.
        }
        // ASan annotations: Guard against `std::string s; s = std::move(s);`
        // You can find more here: https://en.cppreference.com/w/cpp/utility/move
        // Quote: "Unless otherwise specified, all standard library objects that have been moved
        // from are placed in a "valid but unspecified state", meaning the object's class
        // invariants hold (so functions without preconditions, such as the assignment operator,
        // can be safely used on the object after it was moved from):"
        // Quote: "v = std::move(v); // the value of v is unspecified"
        if !Self::__Cr___is_long_const_a7063(this) && __str != this {
            // If it is long string, delete was never called on original __str's buffer.
        }
    }

    #[inline]
    pub unsafe fn assign_string_ref_usize_usize(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
    ) -> *mut Self {
        let sz: usize = Self::__Cr_size_const_a6eef(__str);
        if __pos > sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        Self::assign_i8_ptr_usize(this, Self::__Cr_data_const_40dc9(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline(never)]
    pub unsafe fn __assign_external(this: *mut Self, __s: *const i8) -> *mut Self {
        Self::__assign_external_usize(this, __s, char_traits_i8::__Cr_length_i8_ptr_3c4ac(__s))
    }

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
        Self::__assign_external(this, __s)
    }

    // append

    #[inline]
    pub unsafe fn append_i8_ptr_usize(this: *mut Self, __s: *const i8, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let mut sz: usize = Self::__Cr_size_const_a6eef(this);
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
        let p: *mut i8 = Self::__Cr___data_f7e7a(this);
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn append_usize_i8(this: *mut Self, __n: usize, __c: i8) -> *mut Self {
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let mut sz: usize = Self::__Cr_size_const_a6eef(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                sz,
                0,
                0,
            );
        }
        let p: *mut i8 = Self::__Cr___data_f7e7a(this);
        char_traits_i8::assign_i8_ptr(p.add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __c: i8) {
        let mut is_short: bool = !Self::__Cr___is_long_const_a7063(this);
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::string_Enum___min_cap as i32 - 1) as usize;
            sz = Self::__Cr___get_short_size_const_bd0a1(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(this, cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: *mut i8;
        if is_short {
            p = Self::__Cr___get_short_pointer_6e53c(this).add(sz);
            Self::__Cr___set_short_size_usize_87f44(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, __c);
        p = p.add(1);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p, 0);
    }

    #[inline]
    pub unsafe fn append_string_ref_usize_usize(
        this: *mut Self,
        __str: *const Self,
        __pos: usize,
        __n: usize,
    ) -> *mut Self {
        let sz: usize = Self::__Cr_size_const_a6eef(__str);
        if __pos > sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        Self::append_i8_ptr_usize(this, Self::__Cr_data_const_40dc9(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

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

    // insert

    #[inline]
    pub unsafe fn insert_usize_i8_ptr_usize(
        this: *mut Self,
        __pos: usize,
        mut __s: *const i8,
        __n: usize,
    ) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr()));
        let mut sz: usize = Self::__Cr_size_const_a6eef(this);
        if __pos > sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __pos, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p: *mut i8 = Self::__Cr___data_f7e7a(this);
        let n_move = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range::<i8>(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_usize_usize_i8(this: *mut Self, __pos: usize, __n: usize, __c: i8) -> *mut Self {
        let mut sz: usize = Self::__Cr_size_const_a6eef(this);
        if __pos > sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__Cr___data_f7e7a(this);
            let n_move = sz.wrapping_sub(__pos);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __pos,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        char_traits_i8::assign_i8_ptr(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_usize_string_ref_usize_usize(
        this: *mut Self,
        __pos1: usize,
        __str: *const Self,
        __pos2: usize,
        __n: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::__Cr_size_const_a6eef(__str);
        if __pos2 > str_sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        Self::insert_usize_i8_ptr_usize(
            this,
            __pos1,
            Self::__Cr_data_const_40dc9(__str).add(__pos2),
            __n.min(str_sz.wrapping_sub(__pos2)),
        )
    }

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

    #[inline]
    pub unsafe fn insert___wrap_iter_const_i8_ptr(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __c: i8,
    ) -> __wrap_iter<*mut i8> {
        let ip = __Cr_op_sub_T_T_218_e6543::<i8>(__pos, Self::__Cr_begin_97e26(this)) as usize;
        let mut sz: usize = Self::__Cr_size_const_a6eef(this);
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap == sz {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(this, cap, 1, sz, ip, 0, 1);
            p = Self::__get_long_pointer(this);
        } else {
            p = Self::__Cr___data_f7e7a(this);
            let n_move = sz.wrapping_sub(ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(p.add(sz), 0);
        Self::__Cr___set_size_usize_3258d(this, sz);
        Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(ip as isize)
    }

    // replace

    #[inline]
    pub unsafe fn replace_usize_usize_i8_ptr_usize(
        this: *mut Self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: *const i8,
        mut __n2: usize,
    ) -> *mut Self {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr()));
        let sz: usize = Self::__Cr_size_const_a6eef(this);
        if __pos > sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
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
        let p: *mut i8 = Self::__Cr___data_f7e7a(this);
        if __n1 != __n2 {
            let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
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
                if __is_pointer_in_range::<i8>(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) as *const i8 <= __s {
                        __s = __s.add(__n2.wrapping_sub(__n1));
                    } else {
                        // __p + __pos < __s < __p + __pos + __n1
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

    #[inline]
    pub unsafe fn replace_usize_usize_usize_i8(
        this: *mut Self,
        __pos: usize,
        mut __n1: usize,
        __n2: usize,
        __c: i8,
    ) -> *mut Self {
        let sz: usize = Self::__Cr_size_const_a6eef(this);
        if __pos > sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = Self::__Cr___data_f7e7a(this);
            if __n1 != __n2 {
                let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(
                        p.add(__pos).add(__n2),
                        p.add(__pos).add(__n1),
                        n_move,
                    );
                }
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = Self::__get_long_pointer(this);
        }
        char_traits_i8::assign_i8_ptr(p.add(__pos), __n2, __c);
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }

    #[inline]
    pub unsafe fn replace_usize_usize_string_ref_usize_usize(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::__Cr_size_const_a6eef(__str);
        if __pos2 > str_sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        Self::replace_usize_usize_i8_ptr_usize(
            this,
            __pos1,
            __n1,
            Self::__Cr_data_const_40dc9(__str).add(__pos2),
            __n2.min(str_sz.wrapping_sub(__pos2)),
        )
    }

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

    // erase

    /// __erase_external_with_move is invoked for erase() invocations where
    /// `n ~= npos`, likely requiring memory moves on the string data.
    /// 'externally instantiated' erase() implementation, called when __n != npos.
    /// Does not check __pos against size()
    #[inline(never)]
    pub unsafe fn __Cr___erase_external_with_move_usize_usize_07583(this: *mut Self, __pos: usize, mut __n: usize) {
        if __n == 0 {
            return;
        }
        let sz: usize = Self::__Cr_size_const_a6eef(this);
        let p: *mut i8 = Self::__Cr___data_f7e7a(this);
        __n = __n.min(sz.wrapping_sub(__pos));
        let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n);
        if n_move != 0 {
            char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_3f7cf(p.add(__pos), p.add(__pos).add(__n), n_move);
        }
        Self::__null_terminate_at(this, p, sz.wrapping_sub(__n));
    }

    #[inline]
    pub unsafe fn erase_usize(this: *mut Self, __pos: usize, __n: usize) -> *mut Self {
        if __pos > Self::__Cr_size_const_a6eef(this) {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        if __n == usize::MAX {
            Self::__Cr___erase_to_end_usize_a5154(this, __pos);
        } else {
            Self::__Cr___erase_external_with_move_usize_usize_07583(this, __pos, __n);
        }
        this
    }

    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        rt::check!(!Self::__Cr_empty_const_672c8(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3321: libc++ Hardening assertion !empty() failed: string::pop_back(): string is already empty\n".as_ptr()));
        Self::__Cr___erase_to_end_usize_a5154(this, Self::__Cr_size_const_a6eef(this).wrapping_sub(1));
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size: usize;
        if Self::__Cr___is_long_const_a7063(this) {
            old_size = Self::__get_long_size(this);
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(Self::__get_long_pointer(this), 0);
            Self::__set_long_size(this, 0);
        } else {
            old_size = Self::__Cr___get_short_size_const_bd0a1(this);
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(Self::__Cr___get_short_pointer_6e53c(this), 0);
            Self::__Cr___set_short_size_usize_87f44(this, 0);
        }
    }

    #[inline]
    pub unsafe fn resize_i8(this: *mut Self, __n: usize, __c: i8) {
        let sz: usize = Self::__Cr_size_const_a6eef(this);
        if __n > sz {
            Self::append_usize_i8(this, __n.wrapping_sub(sz), __c);
        } else {
            Self::__Cr___erase_to_end_usize_a5154(this, __n);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_7eeac(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::__Cr_max_size_const_cb217(this) {
            {
                Self::__Cr___throw_length_error_595ea();
                return rt::nothing();
            };
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::__Cr_capacity_const_ace72(this) {
            return;
        }
        rt::local!(g, basic_string___annotation_guard<i8>);
        <basic_string___annotation_guard<i8>>::ctor(g, this);
        let _g = rt::guard(g);
        let buffer: basic_string___long<i8> = Self::__allocate_long_buffer_usize(
            this as *mut allocator<i8>,
            Self::__Cr_size_const_a6eef(this),
            __requested_capacity,
        );
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(
            buffer.__data_,
            Self::__Cr_data_2ff9e(this),
            buffer.__size_.wrapping_add(1),
        );
        Self::__Cr___reset_internal_buffer___rep_d0a54(this, <basic_string___rep<i8>>::new(buffer));
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_const_415a4(this: *const Self, __n: usize) -> *const i8 {
        if __n >= Self::__Cr_size_const_a6eef(this) {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        Self::__Cr_op_index_usize_const_95e27(this, __n)
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_2d5da(this: *mut Self, __n: usize) -> *mut i8 {
        if __n >= Self::__Cr_size_const_a6eef(this) {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        Self::__Cr_op_index_usize_7901d(this, __n)
    }

    #[inline]
    pub unsafe fn copy(this: *const Self, __s: *mut i8, __n: usize, __pos: usize) -> usize {
        let sz: usize = Self::__Cr_size_const_a6eef(this);
        if __pos > sz {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        let rlen = __n.min(sz.wrapping_sub(__pos));
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(__s, Self::__Cr_data_const_40dc9(this).add(__pos), rlen);
        rlen
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __str: *mut Self) {
        if !Self::__Cr___is_long_const_a7063(this) {}
        if this != __str && !Self::__Cr___is_long_const_a7063(__str) {}
        __Cr_swap_T_T_41_4e003::<basic_string___rep<i8>>(&raw mut (*this).__rep_, &raw mut (*__str).__rep_);
        if !Self::__Cr___is_long_const_a7063(this) {}
        if this != __str && !Self::__Cr___is_long_const_a7063(__str) {}
    }

    // compare

    #[inline]
    pub unsafe fn compare_usize_usize_i8_ptr_usize_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i8,
        __n2: usize,
    ) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr()));
        let sz: usize = Self::__Cr_size_const_a6eef(this);
        if __pos1 > sz || __n2 == usize::MAX {
            {
                Self::__Cr___throw_out_of_range_eacda();
                return rt::nothing();
            };
        }
        let rlen = __n1.min(sz.wrapping_sub(__pos1));
        let mut r: i32 = char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_13fc9(
            Self::__Cr_data_const_40dc9(this).add(__pos1),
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

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn __make_iterator(this: *mut Self, __p: *mut _CharT) -> __wrap_iter<*mut _CharT> {
        __wrap_iter::<*mut _CharT>::new_T(__p)
    }

    #[inline]
    pub unsafe fn __make_const_iterator(this: *const Self, __p: *const _CharT) -> __wrap_iter<*const _CharT> {
        __wrap_iter::<*const _CharT>::new_T(__p)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).__rep_ = rt::zeroed::<basic_string___rep<_CharT, _Traits, T>>(); }

    #[inline]
    pub unsafe fn __Cr_max_size_const_cb217(this: *const Self) -> usize {
        let m: usize =
            allocator_traits::<allocator<_CharT>>::max_size::<allocator<_CharT>, _CharT>(allocator::<_CharT> {
                _empty: 0,
                _of: std::marker::PhantomData,
            });
        if m <= usize::MAX / 2 {
            let res = m.wrapping_sub(16);
            // When the __endian_factor == 2, our string representation assumes that the capacity
            // (including the null terminator) is always even, so we have to make sure the lowest bit isn't set when the
            // string grows to max_size()
            // We have to allocate space for the null terminator, but max_size() doesn't include it.
            res.wrapping_sub(1)
        } else {
            let uses_lsb = false;
            if uses_lsb { m.wrapping_sub(16).wrapping_sub(1) } else { (m / 2).wrapping_sub(16).wrapping_sub(1) }
        }
    }

    #[inline]
    pub unsafe fn get_allocator(this: *const Self) -> allocator<_CharT> {
        allocator::<_CharT> { _empty: 0, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn __fits_in_sso<const N: u32>(__sz: usize) -> bool { __sz < N as usize }

    #[inline]
    pub unsafe fn __set_long_size(this: *mut Self, __s: usize) { (*this).__rep_.__l.__size_ = __s; }

    #[inline]
    pub unsafe fn __get_long_size(this: *const Self) -> usize { (*this).__rep_.__l.__size_ }

    #[inline]
    pub unsafe fn __get_long_cap(this: *const Self) -> usize { (*this).__rep_.__l.__cap_() }

    #[inline]
    pub unsafe fn __get_long_pointer(this: *mut Self) -> *mut _CharT { (*this).__rep_.__l.__data_ }

    #[inline]
    pub unsafe fn __get_long_pointer_const(this: *const Self) -> *const _CharT { (*this).__rep_.__l.__data_ }

    #[inline]
    pub unsafe fn __align_it<const __A: usize>(__s: usize) -> usize { __s.wrapping_add(__A - 1) & !(__A - 1) }

    /// This makes sure that we're using a capacity with some extra alignment, since allocators almost always over-align
    /// the allocations anyways, improving memory usage. More importantly, this ensures that the lowest bit is never set
    /// if __endian_factor == 2, allowing us to store whether we're in the long string inside the lowest bit.
    #[inline]
    pub unsafe fn __Cr___align_allocation_size_usize_64001<const N: usize, const M: u32>(__size: usize) -> usize {
        let mut guess: usize = Self::__align_it::<N>(__size.wrapping_add(1));
        if guess == (M as i32 + 1) as usize {
            guess = guess.wrapping_add(1);
        }
        guess
    }

    #[inline]
    pub unsafe fn __move_assign_alloc(this: *mut Self, __str: *mut Self) {
        Self::__move_assign_alloc_true_type(this, __str, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __move_assign_alloc_true_type(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {}
}

pub const npos: usize = usize::MAX;

impl<_CharT: Copy, _Traits: Copy, const N: usize, const M: usize>
    basic_string<_CharT, _Traits, basic_string___short<_CharT, _Traits, N, M>>
{
    #[inline]
    pub unsafe fn ctor_T(this: *mut Self, __str: *mut Self) {
        (*this).__rep_ = (*__str).__rep_;
        (*__str).__rep_ =
            rt::zeroed::<basic_string___rep<_CharT, _Traits, basic_string___short<_CharT, _Traits, N, M>>>();
        if !Self::__Cr___is_long_const_ec1c7(this) {}
    }

    #[inline]
    pub unsafe fn __Cr_size_const_46945(this: *const Self) -> usize {
        if Self::__Cr___is_long_const_ec1c7(this) {
            Self::__get_long_size(this)
        } else {
            Self::__Cr___get_short_size_const_f29b9(this)
        }
    }

    #[inline]
    pub unsafe fn __Cr_length_const_89a03(this: *const Self) -> usize { Self::__Cr_size_const_46945(this) }

    #[inline]
    pub unsafe fn __Cr_capacity_const_d7b89<const K: u32>(this: *const Self) -> usize {
        (if Self::__Cr___is_long_const_ec1c7(this) { Self::__get_long_cap(this) } else { K as usize }).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_op_index_usize_const_02a19(this: *const Self, __pos: usize) -> *const _CharT {
        rt::check!(
            __pos <= Self::__Cr_size_const_46945(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1268: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__Cr_data_const_6b763(this).add(__pos)
    }

    #[inline]
    pub unsafe fn __Cr_op_index_usize_e82ef(this: *mut Self, __pos: usize) -> *mut _CharT {
        rt::check!(
            __pos <= Self::__Cr_size_const_46945(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1277: libc++ Hardening assertion __pos <= size() failed: string index out of bounds\n"
                    .as_ptr()
            )
        );
        Self::__Cr___get_pointer_a298f(this).add(__pos)
    }

    #[inline]
    pub unsafe fn __Cr_c_str_const_a6209(this: *const Self) -> *const _CharT { Self::__Cr_data_const_6b763(this) }

    #[inline]
    pub unsafe fn __Cr_data_const_6b763(this: *const Self) -> *const _CharT {
        Self::__Cr___get_pointer_const_d8fdf(this)
    }

    #[inline]
    pub unsafe fn __Cr_data_74563(this: *mut Self) -> *mut _CharT { Self::__Cr___get_pointer_a298f(this) }

    #[inline]
    pub unsafe fn __Cr___data_e9f93(this: *mut Self) -> *mut _CharT { Self::__Cr___get_pointer_a298f(this) }

    #[inline]
    pub unsafe fn __Cr___is_long_const_ec1c7(this: *const Self) -> bool { (*(*this).__rep_.__s()).__is_long_() != 0 }

    #[inline]
    pub unsafe fn __Cr___set_short_size_usize_43827(this: *mut Self, __s: usize) {
        (*(*this).__rep_.__s()).set___size_(__s as u8);
        (*(*this).__rep_.__s()).set___is_long_(false as u8);
    }

    #[inline]
    pub unsafe fn __Cr___get_short_size_const_f29b9(this: *const Self) -> usize {
        (*(*this).__rep_.__s()).__size_() as usize
    }

    #[inline]
    pub unsafe fn __Cr___set_size_usize_7658d(this: *mut Self, __s: usize) {
        if Self::__Cr___is_long_const_ec1c7(this) {
            Self::__set_long_size(this, __s);
        } else {
            Self::__Cr___set_short_size_usize_43827(this, __s);
        }
    }

    #[inline]
    pub unsafe fn __Cr___get_short_pointer_51b9d(this: *mut Self) -> *mut _CharT {
        pointer_traits::<*mut _CharT>::pointer_to(&raw mut (*(*this).__rep_.__s()).__data_[0])
    }

    #[inline]
    pub unsafe fn __Cr___get_short_pointer_const_09059(this: *const Self) -> *const _CharT {
        pointer_traits::<*const _CharT>::pointer_to(&raw const (*(*this).__rep_.__s()).__data_[0])
    }

    #[inline]
    pub unsafe fn __Cr___get_pointer_a298f(this: *mut Self) -> *mut _CharT {
        if Self::__Cr___is_long_const_ec1c7(this) {
            Self::__get_long_pointer(this)
        } else {
            Self::__Cr___get_short_pointer_51b9d(this)
        }
    }

    #[inline]
    pub unsafe fn __Cr___get_pointer_const_d8fdf(this: *const Self) -> *const _CharT {
        if Self::__Cr___is_long_const_ec1c7(this) {
            Self::__get_long_pointer_const(this)
        } else {
            Self::__Cr___get_short_pointer_const_09059(this)
        }
    }
}

impl wstring {
    #[inline]
    pub unsafe fn ctor_0_usize_i32_allocator_i32_ref_1051(this: *mut Self, __n: usize, __c: i32, __a: allocator<i32>) {
        Self::__init_i32(this, __n, __c);
    }

    #[inline]
    pub unsafe fn ctor_wstring_ref(this: *mut Self, __str: *const Self, __pos: usize, __n: usize, __a: allocator<i32>) {
        let str_sz: usize = Self::__Cr_size_const_46945(__str);
        if __pos > str_sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        Self::__init_i32_ptr(this, Self::__Cr_data_const_6b763(__str).add(__pos), __n.min(str_sz.wrapping_sub(__pos)));
    }

    #[inline]
    pub unsafe fn ctor_i8_ptr_0_allocator_i32_ref(
        this: *mut Self,
        __first: *mut i8,
        __last: *mut i8,
        __a: allocator<i32>,
    ) {
        Self::__Cr___init_i8_ptr_0_i8_ptr_i8_ptr_2633_a8f3c(this, __first, __last);
    }

    #[inline]
    pub unsafe fn __Cr_dtor_72863(this: *mut Self) {
        Self::__Cr___reset_internal_buffer___rep_57b55(
            this,
            wstring___rep::new___uninitialized_tag(rt::zeroed!(__uninitialized_tag)),
        );
    }

    #[inline]
    pub unsafe fn to_wstring_view(this: *const Self) -> basic_string_view<i32, char_traits_i32> {
        basic_string_view::<i32, char_traits_i32>::new___assume_valid(
            rt::zeroed!(basic_string_view___assume_valid<i32, char_traits_i32>),
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
        )
    }

    #[inline]
    pub unsafe fn __Cr_begin_f67ba(this: *mut Self) -> __wrap_iter<*mut i32> {
        Self::__make_iterator(this, Self::__Cr___get_pointer_a298f(this))
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_0ef11(this: *mut Self, __n: usize) { Self::resize_i32(this, __n, 0); }

    #[inline]
    pub unsafe fn find_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1758: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find(): received nullptr\n".as_ptr()));
        __str_find_i32_usize_638e(Self::__Cr_data_const_6b763(this), Self::__Cr_size_const_46945(this), __s, __pos, __n)
    }

    #[inline]
    pub unsafe fn find_i32(this: *const Self, __c: i32, __pos: usize) -> usize {
        __str_find_i32_usize_5cdc(Self::__Cr_data_const_6b763(this), Self::__Cr_size_const_46945(this), __c, __pos)
    }

    #[inline]
    pub unsafe fn rfind_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1789: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::rfind(): received nullptr\n".as_ptr()));
        __str_rfind_i32_usize_8905(
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn rfind_i32(this: *const Self, __c: i32, __pos: usize) -> usize {
        __str_rfind_i32_usize_4eea(Self::__Cr_data_const_6b763(this), Self::__Cr_size_const_46945(this), __c, __pos)
    }

    #[inline]
    pub unsafe fn find_first_of_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1821: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_of(): received nullptr\n".as_ptr()));
        __str_find_first_of_i32_usize_95a8(
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn find_last_of_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1853: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_of(): received nullptr\n".as_ptr()));
        __str_find_last_of_i32_usize_9eeb(
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn find_first_not_of_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1885: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_first_not_of(): received nullptr\n".as_ptr()));
        __str_find_first_not_of_i32_usize_5821(
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
            __s,
            __pos,
            __n,
        )
    }

    #[inline]
    pub unsafe fn find_last_not_of_i32_ptr(this: *const Self, __s: *const i32, __pos: usize, __n: usize) -> usize {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:1917: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::find_last_not_of(): received nullptr\n".as_ptr()));
        __str_find_last_not_of_i32_usize_52ed(
            Self::__Cr_data_const_6b763(this),
            Self::__Cr_size_const_46945(this),
            __s,
            __pos,
            __n,
        )
    }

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

    #[inline]
    pub unsafe fn compare_wstring_view_0(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __t: basic_string_view<i32, char_traits_i32>,
        __pos2: usize,
        __n2: usize,
    ) -> i32 {
        let sv = __t;
        basic_string_view::<i32, char_traits_i32>::compare_wstring_view(
            &Self::to_wstring_view(this).__Cr_substr_usize_usize_const_c71a1(__pos1, __n1),
            sv.__Cr_substr_usize_usize_const_c71a1(__pos2, __n2),
        )
    }

    #[inline]
    pub unsafe fn compare_i32_ptr(this: *const Self, __s: *const i32) -> i32 {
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

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_i8_ptr_i8_ptr_i32_ptr(
        mut __first: *mut i8,
        __last: *mut i8,
        mut __dest: *mut i32,
    ) -> *mut i32 {
        while __first != __last {
            __char_traits_base::<i32, u32>::assign(__dest, *__first as i32);
            __dest = __dest.add(1);
            __first = __first.add(1);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_allocator_i32_ref_usize_usize(
        __alloc: *mut allocator<i32>,
        __size: usize,
        __min_capacity: usize,
    ) -> basic_string___long<i32, char_traits_i32> {
        let buffer: __allocation_result<*mut i32> = __allocate_at_least_allocator_i32(
            __alloc,
            Self::__Cr___align_allocation_size_usize_64001::<4, { Self::wstring_Enum___min_cap }>(__min_capacity),
        );
        basic_string___long::<i32, char_traits_i32>::new(buffer, __size)
    }

    #[inline]
    pub unsafe fn __allocate_long_buffer_allocator_i32_ref_usize(
        __alloc: *mut allocator<i32>,
        __size: usize,
    ) -> basic_string___long<i32, char_traits_i32> {
        Self::__allocate_long_buffer_allocator_i32_ref_usize_usize(__alloc, __size, __size)
    }

    #[inline]
    pub unsafe fn __Cr___reset_internal_buffer___rep_57b55(this: *mut Self, __new_rep: wstring___rep) {
        if Self::__Cr___is_long_const_ec1c7(this) {
            allocator_traits::<allocator<i32>>::__Cr_deallocate_T_T_usize_80f13(
                this as *mut allocator<i32>,
                Self::__get_long_pointer(this),
                Self::__get_long_cap(this),
            );
        }
        (*this).__rep_ = __new_rep;
    }

    #[inline]
    pub unsafe fn __Cr___init_internal_buffer_usize_f16da(this: *mut Self, __size: usize) -> *mut i32 {
        if __size > Self::__Cr_max_size_const_cb217(this) {
            Self::__Cr___throw_length_error_9a4d7();
        }
        if Self::__fits_in_sso::<{ Self::wstring_Enum___min_cap }>(__size) {
            Self::__Cr___set_short_size_usize_43827(this, __size);
            Self::__Cr___get_short_pointer_51b9d(this)
        } else {
            (*this).__rep_.__l =
                Self::__allocate_long_buffer_allocator_i32_ref_usize(this as *mut allocator<i32>, __size);
            Self::__get_long_pointer(this)
        }
    }

    #[inline]
    pub unsafe fn __Cr___get_amortized_growth_capacity_usize_ebbd8(
        this: *mut Self,
        __required_capacity: usize,
    ) -> usize {
        let max_size: usize = Self::__Cr_max_size_const_cb217(this);
        if __required_capacity > max_size {
            Self::__Cr___throw_length_error_9a4d7();
        }
        let current_cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        if current_cap > (max_size / 2).wrapping_sub(16) {
            return max_size;
        }
        __required_capacity.max(2usize.wrapping_mul(current_cap))
    }

    #[inline]
    pub unsafe fn __Cr___erase_to_end_usize_d3ee3(this: *mut Self, __pos: usize) {
        Self::__null_terminate_at_i32_ptr(this, Self::__Cr___data_e9f93(this), __pos);
    }

    #[inline]
    pub unsafe fn __null_terminate_at_i32_ptr(this: *mut Self, __p: *mut i32, __newsz: usize) -> *mut Self {
        Self::__Cr___set_size_usize_7658d(this, __newsz);
        __char_traits_base::<i32, u32>::assign(__p.add(__newsz), 0);
        this
    }

    #[inline]
    pub unsafe fn __Cr___throw_length_error_9a4d7() -> ! {
        {
            __Cr___throw_length_error_i8_ptr_f58eb(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __Cr___throw_out_of_range_bbff8() -> ! {
        {
            __Cr___throw_out_of_range_i8_ptr_10fbe(c"basic_string".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __init_i32_ptr(this: *mut Self, __s: *const i32, __sz: usize) {
        let p: *mut i32 = Self::__Cr___init_internal_buffer_usize_f16da(this, __sz);
        __char_traits_base::<i32, u32>::copy(p, __s, __sz);
        __char_traits_base::<i32, u32>::assign(p.add(__sz), 0);
    }

    #[inline(never)]
    pub unsafe fn __init_copy_ctor_external_i32_ptr(this: *mut Self, __s: *const i32, __sz: usize) {
        let p: *mut i32 = Self::__Cr___init_internal_buffer_usize_f16da(this, __sz);
        __char_traits_base::<i32, u32>::copy(p, __s, __sz.wrapping_add(1));
    }

    #[inline]
    pub unsafe fn __init_i32(this: *mut Self, __n: usize, __c: i32) {
        let p: *mut i32 = Self::__Cr___init_internal_buffer_usize_f16da(this, __n);
        __char_traits_base::<i32, u32>::assign_i32_ptr(p, __n, __c);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
    }

    #[inline]
    pub unsafe fn __Cr___init_i8_ptr_0_i8_ptr_i8_ptr_2633_a8f3c(this: *mut Self, __first: *mut i8, __last: *mut i8) {
        let sz = __Cr_distance_T_T_73_f178b::<i8>(__first, __last) as usize;
        Self::__Cr___init_with_size_i8_ptr_i8_ptr_i8_ptr_i8_ptr_usize_2641_3ef31(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __Cr___init_with_size_i8_ptr_i8_ptr_i8_ptr_i8_ptr_usize_2641_3ef31(
        this: *mut Self,
        __first: *mut i8,
        __last: *mut i8,
        __sz: usize,
    ) {
        let p: *mut i32 = Self::__Cr___init_internal_buffer_usize_f16da(this, __sz);
        let mut guard = rt::room!(__exception_guard_exceptions<wstring___init_with_size_i8_ptr_i8_ptr_Lambda>);
        __Cr___make_exception_guard_T_135_f6fbb::<wstring___init_with_size_i8_ptr_i8_ptr_Lambda>(
            &raw mut guard,
            wstring___init_with_size_i8_ptr_i8_ptr_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let _guard = rt::guard(&raw mut guard);
        let end: *mut i32 = Self::__copy_non_overlapping_range_i8_ptr_i8_ptr_i32_ptr(__first, __last, p);
        __char_traits_base::<i32, u32>::assign(end, 0);
        __exception_guard_exceptions::<wstring___init_with_size_i8_ptr_i8_ptr_Lambda>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __grow_by_and_replace_i32_ptr(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
        __p_new_stuff: *const i32,
    ) {
        let mut buffer: basic_string___long<i32, char_traits_i32> =
            Self::__allocate_long_buffer_allocator_i32_ref_usize_usize(
                this as *mut allocator<i32>,
                0,
                Self::__Cr___get_amortized_growth_capacity_usize_ebbd8(this, __old_cap.wrapping_add(__delta_cap)),
            );
        let old_p: *mut i32 = Self::__Cr___data_e9f93(this);
        let mut guard = rt::room!(__scope_guard<wstring___annotate_new_size>);
        __make_scope_guard::<wstring___annotate_new_size>(&raw mut guard, wstring___annotate_new_size::new(this));
        if __n_copy != 0 {
            __char_traits_base::<i32, u32>::copy(buffer.__data_, old_p, __n_copy);
        }
        if __n_add != 0 {
            __char_traits_base::<i32, u32>::copy(buffer.__data_.add(__n_copy), __p_new_stuff, __n_add);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<i32, u32>::copy(
                buffer.__data_.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        buffer.__size_ = __n_copy.wrapping_add(__n_add).wrapping_add(sec_cp_sz);
        __char_traits_base::<i32, u32>::assign(buffer.__data_.add(buffer.__size_), 0);
        Self::__Cr___reset_internal_buffer___rep_57b55(this, wstring___rep::new(buffer));
    }

    #[inline]
    pub unsafe fn __Cr___grow_by_usize_usize_usize_usize_usize_usize_e7663(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut buffer: basic_string___long<i32, char_traits_i32> =
            Self::__allocate_long_buffer_allocator_i32_ref_usize_usize(
                this as *mut allocator<i32>,
                0,
                Self::__Cr___get_amortized_growth_capacity_usize_ebbd8(this, __old_cap.wrapping_add(__delta_cap)),
            );
        let old_p: *mut i32 = Self::__Cr___data_e9f93(this);
        if __n_copy != 0 {
            __char_traits_base::<i32, u32>::copy(buffer.__data_, old_p, __n_copy);
        }
        let sec_cp_sz = __old_sz.wrapping_sub(__n_del).wrapping_sub(__n_copy);
        if sec_cp_sz != 0 {
            __char_traits_base::<i32, u32>::copy(
                buffer.__data_.add(__n_copy).add(__n_add),
                old_p.add(__n_copy).add(__n_del),
                sec_cp_sz,
            );
        }
        // This is -1 to make sure the caller sets the size properly, since old versions of this function didn't set the size
        // at all.
        buffer.__size_ = usize::MAX;
        Self::__Cr___reset_internal_buffer___rep_57b55(this, wstring___rep::new(buffer));
    }

    #[inline]
    pub unsafe fn __Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_48fde(
        this: *mut Self,
        __old_cap: usize,
        __delta_cap: usize,
        __old_sz: usize,
        __n_copy: usize,
        __n_del: usize,
        __n_add: usize,
    ) {
        let mut guard = rt::room!(__scope_guard<wstring___annotate_new_size>);
        __make_scope_guard::<wstring___annotate_new_size>(&raw mut guard, wstring___annotate_new_size::new(this));
        Self::__Cr___grow_by_usize_usize_usize_usize_usize_usize_e7663(
            this,
            __old_cap,
            __delta_cap,
            __old_sz,
            __n_copy,
            __n_del,
            __n_add,
        );
        // Due to the ABI of __grow_by we have to set the size after calling it.
        Self::__set_long_size(this, __old_sz.wrapping_sub(__n_del).wrapping_add(__n_add));
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_0_i32_ptr(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap: usize = Self::__get_long_cap(this);
        let size: usize = Self::__get_long_size(this);
        if __n >= cap {
            Self::__grow_by_and_replace_i32_ptr(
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
        let mut guard = rt::room!(__scope_guard<wstring___annotate_new_size>);
        __make_scope_guard::<wstring___annotate_new_size>(&raw mut guard, wstring___annotate_new_size::new(this));
        let p: *mut i32 = Self::__get_long_pointer(this);
        Self::__set_long_size(this, __n);
        __char_traits_base::<i32, u32>::copy(p, __s, __n);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_no_alias_1_i32_ptr(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap: usize = 5;
        let size: usize = Self::__Cr___get_short_size_const_f29b9(this);
        if __n >= cap {
            Self::__grow_by_and_replace_i32_ptr(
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
        let mut guard = rt::room!(__scope_guard<wstring___annotate_new_size>);
        __make_scope_guard::<wstring___annotate_new_size>(&raw mut guard, wstring___annotate_new_size::new(this));
        let p: *mut i32 = Self::__Cr___get_short_pointer_51b9d(this);
        Self::__Cr___set_short_size_usize_43827(this, __n);
        __char_traits_base::<i32, u32>::copy(p, __s, __n);
        __char_traits_base::<i32, u32>::assign(p.add(__n), 0);
        this
    }

    #[inline(never)]
    pub unsafe fn __assign_external_i32_ptr_usize(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        let size: usize = Self::__Cr_size_const_46945(this);
        if cap >= __n {
            let p: *mut i32 = Self::__Cr___data_e9f93(this);
            __char_traits_base::<i32, u32>::move_(p, __s, __n);
            Self::__null_terminate_at_i32_ptr(this, p, __n)
        } else {
            Self::__grow_by_and_replace_i32_ptr(this, cap, __n.wrapping_sub(cap), size, 0, size, __n, __s);
            this
        }
    }

    #[inline]
    pub unsafe fn assign_i32_ptr(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2771: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::assign received nullptr\n".as_ptr()));
        Self::__assign_external_i32_ptr_usize(this, __s, __n)
    }

    #[inline]
    pub unsafe fn assign_usize_i32(this: *mut Self, __n: usize, __c: i32) -> *mut Self {
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        let old_size: usize = Self::__Cr_size_const_46945(this);
        if cap < __n {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_48fde(
                this,
                cap,
                __n.wrapping_sub(cap),
                old_size,
                0,
                old_size,
                0,
            );
        }
        let p: *mut i32 = Self::__Cr___data_e9f93(this);
        __char_traits_base::<i32, u32>::assign_i32_ptr(p, __n, __c);
        Self::__null_terminate_at_i32_ptr(this, p, __n)
    }

    #[inline]
    pub unsafe fn op_assign_i32(this: *mut Self, __c: i32) -> *mut Self {
        let mut p: *mut i32;
        if Self::__Cr___is_long_const_ec1c7(this) {
            p = Self::__get_long_pointer(this);
            Self::__set_long_size(this, 1);
        } else {
            p = Self::__Cr___get_short_pointer_51b9d(this);
            Self::__Cr___set_short_size_usize_43827(this, 1);
        }
        __char_traits_base::<i32, u32>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<i32, u32>::assign(p, 0);
        this
    }

    #[inline]
    pub unsafe fn assign_wstring_ref(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz: usize = Self::__Cr_size_const_46945(__str);
        if __pos > sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        Self::assign_i32_ptr(this, Self::__Cr_data_const_6b763(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline(never)]
    pub unsafe fn __assign_external_i32_ptr(this: *mut Self, __s: *const i32) -> *mut Self {
        Self::__assign_external_i32_ptr_usize(this, __s, char_traits_i32::__Cr_length_i32_ptr_27660(__s))
    }

    #[inline]
    pub unsafe fn append_i32_ptr_usize(this: *mut Self, __s: *const i32, __n: usize) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:2965: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::append received nullptr\n".as_ptr()));
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        let mut sz: usize = Self::__Cr_size_const_46945(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace_i32_ptr(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, sz, 0, __n, __s);
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p: *mut i32 = Self::__Cr___data_e9f93(this);
        __char_traits_base::<i32, u32>::copy(p.add(sz), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_7658d(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn append_usize_i32(this: *mut Self, __n: usize, __c: i32) -> *mut Self {
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        let mut sz: usize = Self::__Cr_size_const_46945(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_48fde(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                sz,
                0,
                0,
            );
        }
        let p: *mut i32 = Self::__Cr___data_e9f93(this);
        __char_traits_base::<i32, u32>::assign_i32_ptr(p.add(sz), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_7658d(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn push_back_i32(this: *mut Self, __c: i32) {
        let mut is_short: bool = !Self::__Cr___is_long_const_ec1c7(this);
        let cap: usize;
        let sz: usize;
        if is_short {
            cap = (Self::wstring_Enum___min_cap as i32 - 1) as usize;
            sz = Self::__Cr___get_short_size_const_f29b9(this);
        } else {
            cap = Self::__get_long_cap(this).wrapping_sub(1);
            sz = Self::__get_long_size(this);
        }
        if sz == cap {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_48fde(this, cap, 1, sz, sz, 0, 0);
            is_short = false; // the string is always long after __grow_by
        }
        let mut p: *mut i32;
        if is_short {
            p = Self::__Cr___get_short_pointer_51b9d(this).add(sz);
            Self::__Cr___set_short_size_usize_43827(this, sz.wrapping_add(1));
        } else {
            p = Self::__get_long_pointer(this).add(sz);
            Self::__set_long_size(this, sz.wrapping_add(1));
        }
        __char_traits_base::<i32, u32>::assign(p, __c);
        p = p.add(1);
        __char_traits_base::<i32, u32>::assign(p, 0);
    }

    #[inline]
    pub unsafe fn append_wstring_ref(this: *mut Self, __str: *const Self, __pos: usize, __n: usize) -> *mut Self {
        let sz: usize = Self::__Cr_size_const_46945(__str);
        if __pos > sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        Self::append_i32_ptr_usize(this, Self::__Cr_data_const_6b763(__str).add(__pos), __n.min(sz.wrapping_sub(__pos)))
    }

    #[inline]
    pub unsafe fn append_i32_ptr(this: *mut Self, __s: *const i32) -> *mut Self {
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

    #[inline]
    pub unsafe fn insert_usize_i32_ptr_usize(
        this: *mut Self,
        __pos: usize,
        mut __s: *const i32,
        __n: usize,
    ) -> *mut Self {
        rt::check!(__n == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3061: libc++ Hardening assertion __n == 0 || __s != nullptr failed: string::insert received nullptr\n".as_ptr()));
        let mut sz: usize = Self::__Cr_size_const_46945(this);
        if __pos > sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        if cap.wrapping_sub(sz) < __n {
            Self::__grow_by_and_replace_i32_ptr(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __pos,
                0,
                __n,
                __s,
            );
            return this;
        }
        if __n == 0 {
            return this;
        }
        let p: *mut i32 = Self::__Cr___data_e9f93(this);
        let n_move = sz.wrapping_sub(__pos);
        if n_move != 0 {
            if __is_pointer_in_range::<i32>(p.add(__pos), p.add(sz), __s) {
                __s = __s.add(__n);
            }
            __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
        }
        __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_7658d(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_usize_usize_i32(this: *mut Self, __pos: usize, __n: usize, __c: i32) -> *mut Self {
        let mut sz: usize = Self::__Cr_size_const_46945(this);
        if __pos > sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        if __n == 0 {
            return this;
        }
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        let p: *mut i32;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__Cr___data_e9f93(this);
            let n_move = sz.wrapping_sub(__pos);
            if n_move != 0 {
                __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n), p.add(__pos), n_move);
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_48fde(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __pos,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        __char_traits_base::<i32, u32>::assign_i32_ptr(p.add(__pos), __n, __c);
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_7658d(this, sz);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        this
    }

    #[inline]
    pub unsafe fn insert_wstring_ref(
        this: *mut Self,
        __pos1: usize,
        __str: *const Self,
        __pos2: usize,
        __n: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::__Cr_size_const_46945(__str);
        if __pos2 > str_sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        Self::insert_usize_i32_ptr_usize(
            this,
            __pos1,
            Self::__Cr_data_const_6b763(__str).add(__pos2),
            __n.min(str_sz.wrapping_sub(__pos2)),
        )
    }

    #[inline]
    pub unsafe fn insert_usize_i32_ptr(this: *mut Self, __pos: usize, __s: *const i32) -> *mut Self {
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

    #[inline]
    pub unsafe fn insert___wrap_iter_const_i32_ptr(
        this: *mut Self,
        __pos: __wrap_iter<*const i32>,
        __c: i32,
    ) -> __wrap_iter<*mut i32> {
        let ip = __Cr_op_sub_T_T_218_e6543::<i32>(__pos, Self::__Cr_begin_f67ba(this)) as usize;
        let mut sz: usize = Self::__Cr_size_const_46945(this);
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        let p: *mut i32;
        if cap == sz {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_48fde(this, cap, 1, sz, ip, 0, 1);
            p = Self::__get_long_pointer(this);
        } else {
            p = Self::__Cr___data_e9f93(this);
            let n_move = sz.wrapping_sub(ip);
            if n_move != 0 {
                __char_traits_base::<i32, u32>::move_(p.add(ip).add(1), p.add(ip), n_move);
            }
        }
        __char_traits_base::<i32, u32>::assign(p.add(ip), __c);
        sz = sz.wrapping_add(1);
        __char_traits_base::<i32, u32>::assign(p.add(sz), 0);
        Self::__Cr___set_size_usize_7658d(this, sz);
        Self::__Cr_begin_f67ba(this).__Cr_op_add_isize_const_972f5(ip as isize)
    }

    #[inline]
    pub unsafe fn replace_usize_usize_i32_ptr_usize(
        this: *mut Self,
        mut __pos: usize,
        mut __n1: usize,
        mut __s: *const i32,
        mut __n2: usize,
    ) -> *mut Self {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3183: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::replace received nullptr\n".as_ptr()));
        let sz: usize = Self::__Cr_size_const_46945(this);
        if __pos > sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        if cap.wrapping_sub(sz).wrapping_add(__n1) < __n2 {
            Self::__grow_by_and_replace_i32_ptr(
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
        let p: *mut i32 = Self::__Cr___data_e9f93(this);
        if __n1 != __n2 {
            let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
            if n_move != 0 {
                if __n1 > __n2 {
                    __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n2);
                    __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                    return Self::__null_terminate_at_i32_ptr(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)));
                }
                if __is_pointer_in_range::<i32>(p.add(__pos).add(1), p.add(sz), __s) {
                    if p.add(__pos).add(__n1) as *const i32 <= __s {
                        __s = __s.add(__n2.wrapping_sub(__n1));
                    } else {
                        // __p + __pos < __s < __p + __pos + __n1
                        __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n1);
                        __pos = __pos.wrapping_add(__n1);
                        __s = __s.add(__n2);
                        __n2 = __n2.wrapping_sub(__n1);
                        __n1 = 0;
                    }
                }
                __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
            }
        }
        __char_traits_base::<i32, u32>::move_(p.add(__pos), __s, __n2);
        Self::__null_terminate_at_i32_ptr(this, p, sz.wrapping_add(__n2.wrapping_sub(__n1)))
    }

    #[inline]
    pub unsafe fn replace_usize_usize_usize_i32(
        this: *mut Self,
        __pos: usize,
        mut __n1: usize,
        __n2: usize,
        __c: i32,
    ) -> *mut Self {
        let sz: usize = Self::__Cr_size_const_46945(this);
        if __pos > sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        __n1 = __n1.min(sz.wrapping_sub(__pos));
        let cap: usize = Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this);
        let p: *mut i32;
        if cap.wrapping_sub(sz).wrapping_add(__n1) >= __n2 {
            p = Self::__Cr___data_e9f93(this);
            if __n1 != __n2 {
                let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n1);
                if n_move != 0 {
                    __char_traits_base::<i32, u32>::move_(p.add(__pos).add(__n2), p.add(__pos).add(__n1), n_move);
                }
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_48fde(
                this,
                cap,
                sz.wrapping_sub(__n1).wrapping_add(__n2).wrapping_sub(cap),
                sz,
                __pos,
                __n1,
                __n2,
            );
            p = Self::__get_long_pointer(this);
        }
        __char_traits_base::<i32, u32>::assign_i32_ptr(p.add(__pos), __n2, __c);
        Self::__null_terminate_at_i32_ptr(this, p, sz.wrapping_sub(__n1.wrapping_sub(__n2)))
    }

    #[inline]
    pub unsafe fn replace_wstring_ref(
        this: *mut Self,
        __pos1: usize,
        __n1: usize,
        __str: *const Self,
        __pos2: usize,
        __n2: usize,
    ) -> *mut Self {
        let str_sz: usize = Self::__Cr_size_const_46945(__str);
        if __pos2 > str_sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        Self::replace_usize_usize_i32_ptr_usize(
            this,
            __pos1,
            __n1,
            Self::__Cr_data_const_6b763(__str).add(__pos2),
            __n2.min(str_sz.wrapping_sub(__pos2)),
        )
    }

    #[inline]
    pub unsafe fn replace_usize_usize_i32_ptr(
        this: *mut Self,
        __pos: usize,
        __n1: usize,
        __s: *const i32,
    ) -> *mut Self {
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

    #[inline(never)]
    pub unsafe fn __Cr___erase_external_with_move_usize_usize_3edfb(this: *mut Self, __pos: usize, mut __n: usize) {
        if __n == 0 {
            return;
        }
        let sz: usize = Self::__Cr_size_const_46945(this);
        let p: *mut i32 = Self::__Cr___data_e9f93(this);
        __n = __n.min(sz.wrapping_sub(__pos));
        let n_move = sz.wrapping_sub(__pos).wrapping_sub(__n);
        if n_move != 0 {
            __char_traits_base::<i32, u32>::move_(p.add(__pos), p.add(__pos).add(__n), n_move);
        }
        Self::__null_terminate_at_i32_ptr(this, p, sz.wrapping_sub(__n));
    }

    #[inline]
    pub unsafe fn resize_i32(this: *mut Self, __n: usize, __c: i32) {
        let sz: usize = Self::__Cr_size_const_46945(this);
        if __n > sz {
            Self::append_usize_i32(this, __n.wrapping_sub(sz), __c);
        } else {
            Self::__Cr___erase_to_end_usize_d3ee3(this, __n);
        }
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_2955c(this: *mut Self, __requested_capacity: usize) {
        if __requested_capacity > Self::__Cr_max_size_const_cb217(this) {
            Self::__Cr___throw_length_error_9a4d7();
        }
        // Make sure reserve(n) never shrinks. This is technically only required in C++20
        // and later (since P0966R1), however we provide consistent behavior in all Standard
        // modes because this function is instantiated in the shared library.
        if __requested_capacity <= Self::__Cr_capacity_const_d7b89::<{ Self::wstring_Enum___min_cap }>(this) {
            return;
        }
        rt::local!(g, wstring___annotation_guard);
        wstring___annotation_guard::ctor(g, this);
        let _g = rt::guard(g);
        let buffer: basic_string___long<i32, char_traits_i32> =
            Self::__allocate_long_buffer_allocator_i32_ref_usize_usize(
                this as *mut allocator<i32>,
                Self::__Cr_size_const_46945(this),
                __requested_capacity,
            );
        __char_traits_base::<i32, u32>::copy(
            buffer.__data_,
            Self::__Cr_data_74563(this),
            buffer.__size_.wrapping_add(1),
        );
        Self::__Cr___reset_internal_buffer___rep_57b55(this, wstring___rep::new(buffer));
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_const_400bf(this: *const Self, __n: usize) -> *const i32 {
        if __n >= Self::__Cr_size_const_46945(this) {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        Self::__Cr_op_index_usize_const_02a19(this, __n)
    }

    #[inline]
    pub unsafe fn __Cr_at_usize_b951e(this: *mut Self, __n: usize) -> *mut i32 {
        if __n >= Self::__Cr_size_const_46945(this) {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        Self::__Cr_op_index_usize_e82ef(this, __n)
    }

    #[inline]
    pub unsafe fn copy_i32_ptr(this: *const Self, __s: *mut i32, __n: usize, __pos: usize) -> usize {
        let sz: usize = Self::__Cr_size_const_46945(this);
        if __pos > sz {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        let rlen = __n.min(sz.wrapping_sub(__pos));
        __char_traits_base::<i32, u32>::copy(__s, Self::__Cr_data_const_6b763(this).add(__pos), rlen);
        rlen
    }

    #[inline]
    pub unsafe fn compare_usize_usize_i32_ptr_usize_const(
        this: *const Self,
        __pos1: usize,
        __n1: usize,
        __s: *const i32,
        __n2: usize,
    ) -> i32 {
        rt::check!(__n2 == 0 || !__s.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3466: libc++ Hardening assertion __n2 == 0 || __s != nullptr failed: string::compare(): received nullptr\n".as_ptr()));
        let sz: usize = Self::__Cr_size_const_46945(this);
        if __pos1 > sz || __n2 == usize::MAX {
            Self::__Cr___throw_out_of_range_bbff8();
        }
        let rlen = __n1.min(sz.wrapping_sub(__pos1));
        let mut r: i32 = char_traits_i32::compare(Self::__Cr_data_const_6b763(this).add(__pos1), __s, rlen.min(__n2));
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

/// Disable ASan annotations and enable them again when going out of scope. It is assumed that the string is in a valid
/// state at that point, so `size()` can be called safely.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string___annotation_guard<_CharT, _Traits = char_traits_i8, T = string___short> {
    pub __str_: *mut basic_string<_CharT, _Traits, T>,
    pub _of: std::marker::PhantomData<(_Traits, T)>,
}

impl<_CharT: Copy, _Traits: Copy, T: Copy> rt::Destroy for basic_string___annotation_guard<_CharT, _Traits, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut basic_string___annotation_guard<_CharT, _Traits, T>) {
        basic_string___annotation_guard::<_CharT, _Traits, T>::dtor(this)
    }
}

pub type u16string___annotation_guard =
    basic_string___annotation_guard<u16, char_traits_u16, basic_string___short<u16, char_traits_u16>>;

pub type wstring___annotation_guard = basic_string___annotation_guard<i32, char_traits_i32, wstring___short>;

impl<_CharT: Copy, _Traits: Copy, T: Copy> basic_string___annotation_guard<_CharT, _Traits, T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __str: *mut basic_string<_CharT, _Traits, T>) { (*this).__str_ = __str; }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl basic_string<i8> {
    #[inline]
    pub unsafe fn __addr_in_range<_Tp: Copy>(this: *const Self, __v: *const _Tp) -> bool {
        __is_pointer_in_range_i8_ptr::<_Tp>(
            <basic_string<i8>>::__Cr_data_const_40dc9(this),
            <basic_string<i8>>::__Cr_data_const_40dc9(this).add(<basic_string<i8>>::__Cr_size_const_a6eef(this)).add(1),
            __v,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string___init_with_sentinel_Lambda<_InputIterator> {
    pub this_: *mut basic_string<i8>,
    pub _of: std::marker::PhantomData<_InputIterator>,
}

impl basic_string___init_with_sentinel_Lambda<istreambuf_iterator_i8> {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        <basic_string<i8>>::__Cr___reset_internal_buffer___rep_d0a54(
            (*this).this_,
            <basic_string___rep<i8>>::new___short(rt::zeroed!(string___short)),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct basic_string___init_with_size_Lambda<_CharT, _Traits, _InputIterator, T = string___short> {
    pub this_: *mut basic_string<_CharT, _Traits, T>,
    pub _of: std::marker::PhantomData<(_Traits, _InputIterator, T)>,
}

pub type wstring___init_with_size_i8_ptr_i8_ptr_Lambda =
    basic_string___init_with_size_Lambda<i32, char_traits_i32, *mut i8, wstring___short>;

pub type string___init_with_size_const_u8_ptr_const_u8_ptr_Lambda =
    basic_string___init_with_size_Lambda<i8, char_traits_i8, *const u8>;

pub type string___init_with_size_db41_Lambda =
    basic_string___init_with_size_Lambda<i8, char_traits_i8, __wrap_iter<*const i8>>;

pub type string___init_with_size_cd14_Lambda =
    basic_string___init_with_size_Lambda<i8, char_traits_i8, __wrap_iter<*const u8>>;

pub type string___init_with_size_5457_Lambda =
    basic_string___init_with_size_Lambda<i8, char_traits_i8, __wrap_iter<*mut u8>>;

pub type string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda =
    basic_string___init_with_size_Lambda<i8, char_traits_i8, *const i8>;

pub type string___init_with_size_i8_ptr_i8_ptr_Lambda =
    basic_string___init_with_size_Lambda<i8, char_traits_i8, *mut i8>;

pub type string___init_with_size_b135_Lambda =
    basic_string___init_with_size_Lambda<i8, char_traits_i8, __wrap_iter<*mut i8>>;

pub type u16string___init_with_size_u16_ptr_u16_ptr_Lambda =
    basic_string___init_with_size_Lambda<u16, char_traits_u16, *mut u16, basic_string___short<u16, char_traits_u16>>;

pub type u16string___init_with_size_const_i8_ptr_const_i8_ptr_Lambda =
    basic_string___init_with_size_Lambda<u16, char_traits_u16, *const i8, basic_string___short<u16, char_traits_u16>>;

impl<_InputIterator: Copy> basic_string___init_with_size_Lambda<i8, char_traits_i8, _InputIterator> {
    #[inline]
    pub unsafe fn __Cr_call_const_48f23(this: *const Self) {
        <basic_string<i8>>::__Cr___reset_internal_buffer___rep_d0a54(
            (*this).this_,
            <basic_string___rep<i8>>::new___short(rt::zeroed!(string___short)),
        );
    }
}

impl wstring___init_with_size_i8_ptr_i8_ptr_Lambda {
    #[inline]
    pub unsafe fn __Cr_call_const_9ca52(this: *const Self) {
        wstring::__Cr___reset_internal_buffer___rep_57b55(
            (*this).this_,
            wstring___rep::new___short(rt::zeroed!(wstring___short)),
        );
    }
}

// operator==

#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_allocator_i8_string_ref(
    __lhs: *const basic_string<i8>,
    __rhs: *const basic_string<i8>,
) -> bool {
    let lhs_sz: usize = <basic_string<i8>>::__Cr_size_const_a6eef(__lhs);
    lhs_sz == <basic_string<i8>>::__Cr_size_const_a6eef(__rhs)
        && char_traits_i8::__Cr_compare_i8_ptr_i8_ptr_usize_13fc9(
            <basic_string<i8>>::__Cr_data_const_40dc9(__lhs),
            <basic_string<i8>>::__Cr_data_const_40dc9(__rhs),
            lhs_sz,
        ) == 0
}

#[inline]
pub unsafe fn op_eq_i8_char_traits_i8_allocator_i8(__lhs: *const basic_string<i8>, __rhs: *const i8) -> bool {
    rt::check!(!__rhs.is_null(), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"string:3510: libc++ Hardening assertion __rhs != nullptr failed: operator==(basic_string, char*): received nullptr\n".as_ptr()));
    let rhs_len: usize = char_traits_i8::__Cr_length_i8_ptr_3c4ac(__rhs);
    if rhs_len != <basic_string<i8>>::__Cr_size_const_a6eef(__lhs) {
        return false;
    }
    rt::ok!(
        <basic_string<i8>>::compare_usize_usize_i8_ptr_usize_const(__lhs, 0, usize::MAX, __rhs, rhs_len),
        rt::uncaught()
    ) == 0
}

#[inline]
pub unsafe fn op_cmp_i8_char_traits_i8_allocator_i8_string_ref(
    __lhs: *const basic_string<i8>,
    __rhs: *const basic_string<i8>,
) -> strong_ordering {
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf(
        <basic_string<i8>>::to_string_view(__lhs),
        <basic_string<i8>>::to_string_view(__rhs),
    )
}

#[inline]
pub unsafe fn op_cmp_i8_char_traits_i8_allocator_i8(
    __lhs: *const basic_string<i8>,
    __rhs: *const i8,
) -> strong_ordering {
    __Cr_op_cmp_i8_char_traits_i8_string_view_string_view_766_c25cf(
        <basic_string<i8>>::to_string_view(__lhs),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_5b92d(__rhs),
    )
}

// basic_string

// operator +

#[inline]
pub unsafe fn __concatenate_strings_i8_char_traits_i8_allocator_i8(
    ret: *mut basic_string<i8>,
    __alloc: allocator<i8>,
    __str1: basic_string_view<i8, char_traits_i8>,
    __str2: basic_string_view<i8, char_traits_i8>,
) {
    <basic_string<i8>>::ctor___uninitialized_size_tag_usize_allocator_i8_ref(
        ret,
        rt::zeroed!(__uninitialized_size_tag),
        __str1.size().wrapping_add(__str2.size()),
        allocator_traits::<allocator<i8>>::select_on_container_copy_construction(__alloc),
    );
    let _r = rt::guard(ret);
    let ptr: *mut i8 = <basic_string<i8>>::__Cr___data_f7e7a(ret);
    char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(ptr, __str1.data(), __str1.size());
    char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_cf16c(ptr.add(__str1.size()), __str2.data(), __str2.size());
    char_traits_i8::__Cr_assign_i8_ref_i8_ref_88412(ptr.add(__str1.size().wrapping_add(__str2.size())), 0);
    core::mem::forget(_r);
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3667(
    ret: *mut basic_string<i8>,
    __lhs: *const basic_string<i8>,
    __rhs: *const basic_string<i8>,
) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        <basic_string<i8>>::get_allocator(__lhs),
        <basic_string<i8>>::to_string_view(__lhs),
        <basic_string<i8>>::to_string_view(__rhs),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8(
    ret: *mut basic_string<i8>,
    __lhs: *const i8,
    __rhs: *const basic_string<i8>,
) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        <basic_string<i8>>::get_allocator(__rhs),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_5b92d(__lhs),
        <basic_string<i8>>::to_string_view(__rhs),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3690(
    ret: *mut basic_string<i8>,
    __lhs: *const basic_string<i8>,
    __rhs: *const i8,
) {
    __concatenate_strings_i8_char_traits_i8_allocator_i8(
        ret,
        <basic_string<i8>>::get_allocator(__lhs),
        <basic_string<i8>>::to_string_view(__lhs),
        basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_5b92d(__rhs),
    );
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3722(
    ret: *mut basic_string<i8>,
    __lhs: *mut basic_string<i8>,
    __rhs: *const basic_string<i8>,
) {
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, <basic_string<i8>>::append_string_ref(__lhs, __rhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
    ret: *mut basic_string<i8>,
    __lhs: *mut basic_string<i8>,
    __rhs: *mut basic_string<i8>,
) {
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, <basic_string<i8>>::append_string_ref(__lhs, __rhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_3740(
    ret: *mut basic_string<i8>,
    __lhs: *const i8,
    __rhs: *mut basic_string<i8>,
) {
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, <basic_string<i8>>::insert(__rhs, 0, __lhs));
}

#[inline]
pub unsafe fn op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
    ret: *mut basic_string<i8>,
    __lhs: *mut basic_string<i8>,
    __rhs: *const i8,
) {
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, <basic_string<i8>>::append(__lhs, __rhs));
}

// swap

#[inline]
pub unsafe fn swap_i8_char_traits_i8_allocator_i8(__lhs: *mut basic_string<i8>, __rhs: *mut basic_string<i8>) {
    <basic_string<i8>>::swap(__lhs, __rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __string_hash_i8_allocator_i8 {
    pub _empty: u8,
}

impl __string_hash_i8_allocator_i8 {
    #[inline]
    pub unsafe fn call(self, __val: *const basic_string<i8>) -> usize {
        __do_string_hash(
            <basic_string<i8>>::__Cr_data_const_40dc9(__val),
            <basic_string<i8>>::__Cr_data_const_40dc9(__val).add(<basic_string<i8>>::__Cr_size_const_a6eef(__val)),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_string {
    pub _empty: u8,
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn lits(ret: *mut basic_string<i8>, __str: *const i8, __len: usize) {
    <basic_string<i8>>::ctor_i8_ptr(ret, __str, __len, rt::zeroed!(allocator<i8>));
}
