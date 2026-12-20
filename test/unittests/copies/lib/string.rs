// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/string

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::distance::{
    distance___wrap_iter_const_i8_ptr, distance___wrap_iter_const_u8_ptr, distance___wrap_iter_u8_ptr,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__memory::allocator_traits::allocator_traits_allocator_i8;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{__init_with_sentinel_tag, string, string___annotation_guard, string___rep};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_u8_ptr, __wrap_iter_u8_ptr, op_eq___wrap_iter_const_u8_ptr_ref, op_eq___wrap_iter_u8_ptr_ref,
    op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref,
};
use crate::src::copies::lib::__memory::pointer_traits::__Cr___to_address_i8_i8_ptr_141_45058;
use crate::test_::unittests::copies::lib::__iterator::distance::distance___wrap_iter_const_i16_ptr;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i16_ptr, op_eq___wrap_iter_const_i16_ptr_ref,
};
use crate::test_::unittests::copies::lib::__string::char_traits::__str_find_last_not_of_i8_usize_2c3e;
use crate::test_::unittests::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_318ee, __Cr___exception_guard_noexceptions_Lambda_5d39a,
    __Cr___make_exception_guard_Lambda_Lambda_135_1be22, __Cr___make_exception_guard_Lambda_Lambda_135_40848,
};
use crate::test_::unittests::copies::lib::__utility::is_pointer_in_range::__is_pointer_in_range_i8_i16_0;

impl string {
    #[inline]
    pub unsafe fn ctor_7c3b(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter_const_i16_ptr,
        __last: __wrap_iter_const_i16_ptr,
        __a: allocator_i8,
    ) {
        Self::__init_with_sentinel_9ec9(this, __first, __last);
    }
}

pub static string_npos_: rt::Const<usize> = rt::Const::new(string::npos);

impl string {
    #[inline]
    pub unsafe fn ctor___wrap_iter_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_u8_ptr,
        __last: __wrap_iter_u8_ptr,
        __a: allocator_i8,
    ) {
        Self::__init___wrap_iter_u8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const i8 {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1405: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
            )
        );
        Self::data_const(this)
    }

    #[inline]
    pub unsafe fn assign___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
    ) -> *mut Self {
        let n = distance___wrap_iter_const_i8_ptr(__first, __last) as usize;
        Self::__assign_trivial_1c19(this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn assign___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
    ) -> *mut Self {
        let n = distance___wrap_iter_const_u8_ptr(__first, __last) as usize;
        Self::__assign_trivial_b6a9(this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_i16_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_const_i16_ptr,
        __last: __wrap_iter_const_i16_ptr,
    ) -> __wrap_iter_i8_ptr {
        let n = distance___wrap_iter_const_i16_ptr(__first, __last) as usize;
        Self::__insert_with_size_2324(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn find_last_not_of(this: *const Self, __c: i8, __pos: usize) -> usize {
        __str_find_last_not_of_i8_usize_2c3e(Self::data_const(this), Self::size(this), __c, __pos)
    }

    // Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_b6f7(
        mut __first: __wrap_iter_const_i16_ptr,
        __last: __wrap_iter_const_i16_ptr,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !op_eq___wrap_iter_const_i16_ptr_ref(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(__dest, *__first.op_deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter_const_i16_ptr::op_inc(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_ce54(
        mut __first: __wrap_iter_u8_ptr,
        __last: __wrap_iter_u8_ptr,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !op_eq___wrap_iter_u8_ptr_ref(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(__dest, *__first.op_deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter_u8_ptr::op_inc(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_e6ed(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter_const_i16_ptr,
        __last: __wrap_iter_const_i16_ptr,
    ) -> __wrap_iter_i8_ptr {
        let mut sz = Self::size(this);
        let cap = Self::capacity(this);
        let mut p = std::ptr::null_mut::<i8>();
        if cap.wrapping_sub(sz) >= __n {
            Self::__annotate_increase(this, __n);
            p = Self::__data(this);
            let n_move: usize = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__grow_by_without_replace(this, cap, sz.wrapping_add(__n).wrapping_sub(cap), sz, __ip, 0, __n);
            p = __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_long_pointer(this));
        }
        sz = sz.wrapping_add(__n);
        Self::__set_size(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_b6f7(__first, __last, p.add(__ip));
        Self::begin(this).__Cr_op_add_isize_const_25494(__ip as isize)
    }

    #[inline]
    pub unsafe fn __addr_in_range_i16(this: *const Self, __v: *const i16) -> bool {
        __is_pointer_in_range_i8_i16_0(Self::data_const(this), Self::data_const(this).add(Self::size(this)).add(1), __v)
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_9ec9(
        this: *mut Self,
        mut __first: __wrap_iter_const_i16_ptr,
        __last: __wrap_iter_const_i16_ptr,
    ) {
        (*this).__rep_ = rt::zeroed!(string___rep);
        Self::__annotate_new(this, 0);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_318ee);
        __Cr___make_exception_guard_Lambda_Lambda_135_40848(
            &raw mut guard,
            string___init_with_sentinel_9ec9_Lambda { this_: this },
        );
        while !op_eq___wrap_iter_const_i16_ptr_ref(__first, __last) {
            Self::push_back(this, *__first.op_deref() as i8);
            __wrap_iter_const_i16_ptr::op_inc(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_318ee::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_sentinel_9ec9_Lambda {
    pub this_: *mut string,
}

impl string {
    #[inline]
    pub unsafe fn __init___wrap_iter_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter_u8_ptr,
        __last: __wrap_iter_u8_ptr,
    ) {
        let sz = distance___wrap_iter_u8_ptr(__first, __last) as usize;
        Self::__init_with_size_5457(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_with_size_5457(
        this: *mut Self,
        __first: __wrap_iter_u8_ptr,
        __last: __wrap_iter_u8_ptr,
        __sz: usize,
    ) {
        let p = Self::__init_internal_buffer(this, __sz);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_5d39a);
        __Cr___make_exception_guard_Lambda_Lambda_135_1be22(
            &raw mut guard,
            string___init_with_size_5457_Lambda { this_: this },
        );
        let end = Self::__copy_non_overlapping_range_ce54(__first, __last, __Cr___to_address_i8_i8_ptr_141_45058(p));
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __Cr___exception_guard_noexceptions_Lambda_5d39a::__complete(&raw mut guard);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct string___init_with_size_5457_Lambda {
    pub this_: *mut string,
}

impl string {
    #[inline]
    pub unsafe fn __assign_trivial_1c19(
        this: *mut Self,
        mut __first: __wrap_iter_const_i8_ptr,
        __last: __wrap_iter_const_i8_ptr,
        __n: usize,
    ) {
        let old_size = Self::size(this);
        let cap = Self::capacity(this);
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = Self::size(this);
            Self::__grow_by_without_replace(this, cap, __n.wrapping_sub(cap), sz, 0, sz, 0);
            Self::__annotate_increase(this, __n);
        } else if __n > old_size {
            Self::__annotate_increase(this, __n.wrapping_sub(old_size));
        }
        let mut p = Self::__get_pointer(this);
        while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, *__first.__Cr_op_deref_const_ec9da());
            p = p.add(1);
            __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first);
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, 0);
        Self::__set_size(this, __n);
        if __n < old_size {
            Self::__annotate_shrink(this, old_size);
        }
    }

    #[inline]
    pub unsafe fn __assign_trivial_b6a9(
        this: *mut Self,
        mut __first: __wrap_iter_const_u8_ptr,
        __last: __wrap_iter_const_u8_ptr,
        __n: usize,
    ) {
        let old_size = Self::size(this);
        let cap = Self::capacity(this);
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = Self::size(this);
            Self::__grow_by_without_replace(this, cap, __n.wrapping_sub(cap), sz, 0, sz, 0);
            Self::__annotate_increase(this, __n);
        } else if __n > old_size {
            Self::__annotate_increase(this, __n.wrapping_sub(old_size));
        }
        let mut p = Self::__get_pointer(this);
        while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, *__first.op_deref() as i8);
            p = p.add(1);
            __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, 0);
        Self::__set_size(this, __n);
        if __n < old_size {
            Self::__annotate_shrink(this, old_size);
        }
    }

    #[inline]
    pub unsafe fn __insert_with_size_2324(
        this: *mut Self,
        __pos: __wrap_iter_const_i8_ptr,
        __first: __wrap_iter_const_i16_ptr,
        __last: __wrap_iter_const_i16_ptr,
        __n: usize,
    ) -> __wrap_iter_i8_ptr {
        let a_2 = Self::begin(this);
        let ip = op_sub_i8_ptr___wrap_iter_const_i8_ptr_ref(__pos, a_2) as usize;
        if __n == 0 {
            return Self::begin(this).__Cr_op_add_isize_const_25494(ip as isize);
        }
        if !Self::__addr_in_range_i16(this, __first.op_deref()) {
            Self::__insert_from_safe_copy_e6ed(this, __n, ip, __first, __last)
        } else {
            let mut temp = rt::room!(Self);
            Self::ctor_7c3b(
                &raw mut temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                *(this as *mut allocator_i8),
            );
            let ___temp = rt::guard(&raw mut temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::begin_const(&raw const temp),
                Self::end_const(&raw const temp),
            )
        }
    }

    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self) {
        if !Self::__is_long(this) {
            return;
        }
        let ptr = Self::__get_long_pointer(this);
        let size = Self::__get_long_size(this);
        let cap = Self::__get_long_cap(this);
        // We're a long string and we're shrinking into the small buffer.
        if Self::__fits_in_sso(size) {
            let mut g = rt::room!(string___annotation_guard);
            string___annotation_guard::ctor(&raw mut g, this);
            let ___g = rt::guard(&raw mut g);
            Self::__set_short_size(this, size);
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_78697(
                __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_short_pointer(this)),
                __Cr___to_address_i8_i8_ptr_141_45058(ptr),
                size.wrapping_add(1),
            );
            allocator_traits_allocator_i8::__Cr_deallocate_allocator_i8_ref_i8_ptr_usize_a2f17(
                this as *mut allocator_i8,
                ptr,
                cap,
            );
            return;
        }
        if Self::__align_allocation_size(size) == cap {
            return;
        }
        let mut g_2 = rt::room!(string___annotation_guard);
        string___annotation_guard::ctor(&raw mut g_2, this);
        let ___g_2 = rt::guard(&raw mut g_2);
        let buffer = Self::__allocate_long_buffer(this as *mut allocator_i8, size);
        // The Standard mandates shrink_to_fit() does not increase the capacity.
        // With equal capacity keep the existing buffer. This avoids extra work
        // due to swapping the elements.
        if buffer.__cap_().wrapping_sub(1) >= Self::capacity(this) {
            allocator_traits_allocator_i8::__Cr_deallocate_allocator_i8_ref_i8_ptr_usize_a2f17(
                this as *mut allocator_i8,
                buffer.__data_,
                buffer.__cap_(),
            );
            return;
        }
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_78697(
            __Cr___to_address_i8_i8_ptr_141_45058(buffer.__data_),
            __Cr___to_address_i8_i8_ptr_141_45058(Self::__get_long_pointer(this)),
            size.wrapping_add(1),
        );
        Self::__reset_internal_buffer(this, string___rep::new(buffer));
    }
}
