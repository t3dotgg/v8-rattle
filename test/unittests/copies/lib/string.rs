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
use crate::lib::__iterator::distance::{__Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d};
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __Cr_op_sub_T_T_218_e6543, __wrap_iter,
};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions_Lambda_318ee, __Cr___make_exception_guard_T_135_366b1,
    __exception_guard_noexceptions,
};
use crate::lib::string::{
    __init_with_sentinel_tag, basic_string, basic_string___annotation_guard, basic_string___init_with_sentinel_Lambda,
    basic_string___rep, npos, string___init_with_size_5457_Lambda,
};
use crate::test_::unittests::copies::lib::__string::char_traits::__str_find_last_not_of_i8_usize_2c3e;

impl basic_string<i8> {
    #[inline]
    pub unsafe fn ctor_7c3b(
        this: *mut Self,
        p1: __init_with_sentinel_tag,
        __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
        __a: allocator<i8>,
    ) {
        Self::__init_with_sentinel_9ec9(this, __first, __last);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        __a: allocator<i8>,
    ) {
        Self::__init___wrap_iter_u8_ptr_0(this, __first, __last);
    }

    #[inline]
    pub unsafe fn front_const(this: *const Self) -> *const i8 {
        rt::check!(
            !Self::__Cr_empty_const_672c8(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"string:1405: libc++ Hardening assertion !empty() failed: string::front(): string is empty\n".as_ptr()
            )
        );
        Self::__Cr_data_const_40dc9(this)
    }

    #[inline]
    pub unsafe fn assign___wrap_iter_const_i8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
    ) -> *mut Self {
        let n = __Cr_distance_T_T_73_c1179::<i8>(__first, __last) as usize;
        Self::__assign_trivial_1c19(this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn assign___wrap_iter_const_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
    ) -> *mut Self {
        let n = __Cr_distance_T_T_73_c1179::<u8>(__first, __last) as usize;
        Self::__assign_trivial_b6a9(this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_i16_ptr_0(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
    ) -> __wrap_iter<*mut i8> {
        let n = __Cr_distance_T_T_73_c1179::<i16>(__first, __last) as usize;
        Self::__insert_with_size_2324(this, __pos, __first, __last, n)
    }

    #[inline]
    pub unsafe fn find_last_not_of(this: *const Self, __c: i8, __pos: usize) -> usize {
        __str_find_last_not_of_i8_usize_2c3e(
            Self::__Cr_data_const_40dc9(this),
            Self::__Cr_size_const_a6eef(this),
            __c,
            __pos,
        )
    }

    /// Copy [__first, __last) into [__dest, __dest + (__last - __first)). Assumes that the ranges don't overlap.
    #[inline]
    pub unsafe fn __copy_non_overlapping_range_b6f7(
        mut __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !__Cr_op_eq_T_T_1f82b::<i16>(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(__dest, *__first.op_deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter::<*const i16>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __copy_non_overlapping_range_ce54(
        mut __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        mut __dest: *mut i8,
    ) -> *mut i8 {
        while !__Cr_op_eq_T_T_bc68b::<u8>(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(__dest, *__first.op_deref() as i8);
            __dest = __dest.add(1);
            __wrap_iter::<*mut u8>::__Cr_op_inc_0be8d(&raw mut __first);
        }
        __dest
    }

    #[inline]
    pub unsafe fn __insert_from_safe_copy_e6ed(
        this: *mut Self,
        __n: usize,
        __ip: usize,
        __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
    ) -> __wrap_iter<*mut i8> {
        let mut sz = Self::__Cr_size_const_a6eef(this);
        let cap = Self::__Cr_capacity_const_ace72(this);
        let p: *mut i8;
        if cap.wrapping_sub(sz) >= __n {
            p = Self::__Cr___data_f7e7a(this);
            let n_move = sz.wrapping_sub(__ip);
            if n_move != 0 {
                char_traits_i8::__Cr_move__i8_ptr_i8_ptr_usize_1df7a(p.add(__ip).add(__n), p.add(__ip), n_move);
            }
        } else {
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                sz.wrapping_add(__n).wrapping_sub(cap),
                sz,
                __ip,
                0,
                __n,
            );
            p = Self::__get_long_pointer(this);
        }
        sz = sz.wrapping_add(__n);
        Self::__Cr___set_size_usize_3258d(this, sz);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p.add(sz), 0);
        Self::__copy_non_overlapping_range_b6f7(__first, __last, p.add(__ip));
        Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(__ip as isize)
    }

    #[inline]
    pub unsafe fn __init_with_sentinel_9ec9(
        this: *mut Self,
        mut __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
    ) {
        (*this).__rep_ = rt::zeroed!(basic_string___rep<i8>);
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions_Lambda_318ee);
        __Cr___make_exception_guard_T_135_366b1::<basic_string___init_with_sentinel_Lambda<__wrap_iter<*const i16>>>(
            &raw mut guard,
            basic_string___init_with_sentinel_Lambda::<__wrap_iter<*const i16>> {
                this_: this,
                _of: std::marker::PhantomData,
            },
        );
        while !__Cr_op_eq_T_T_1f82b::<i16>(__first, __last) {
            Self::push_back(this, *__first.op_deref() as i8);
            __wrap_iter::<*const i16>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        __Cr___exception_guard_noexceptions_Lambda_318ee::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init___wrap_iter_u8_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
    ) {
        let sz = __Cr_distance_T_T_73_d2a2d::<u8>(__first, __last) as usize;
        Self::__init_with_size_5457(this, __first, __last, sz);
    }

    #[inline]
    pub unsafe fn __init_with_size_5457(
        this: *mut Self,
        __first: __wrap_iter<*mut u8>,
        __last: __wrap_iter<*mut u8>,
        __sz: usize,
    ) {
        let p = Self::__Cr___init_internal_buffer_usize_9b7fd(this, __sz);
        let mut guard = rt::room!(__exception_guard_noexceptions<string___init_with_size_5457_Lambda>);
        __Cr___make_exception_guard_T_135_366b1::<string___init_with_size_5457_Lambda>(
            &raw mut guard,
            string___init_with_size_5457_Lambda { this_: this, _of: std::marker::PhantomData },
        );
        let end = Self::__copy_non_overlapping_range_ce54(__first, __last, p);
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(end, 0);
        __exception_guard_noexceptions::<string___init_with_size_5457_Lambda>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __assign_trivial_1c19(
        this: *mut Self,
        mut __first: __wrap_iter<*const i8>,
        __last: __wrap_iter<*const i8>,
        __n: usize,
    ) {
        let cap = Self::__Cr_capacity_const_ace72(this);
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = Self::__Cr_size_const_a6eef(this);
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                __n.wrapping_sub(cap),
                sz,
                0,
                sz,
                0,
            );
        }
        let mut p = Self::__Cr___get_pointer_61263(this);
        while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, *__first.op_deref());
            p = p.add(1);
            __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, 0);
        Self::__Cr___set_size_usize_3258d(this, __n);
    }

    #[inline]
    pub unsafe fn __assign_trivial_b6a9(
        this: *mut Self,
        mut __first: __wrap_iter<*const u8>,
        __last: __wrap_iter<*const u8>,
        __n: usize,
    ) {
        let cap = Self::__Cr_capacity_const_ace72(this);
        if cap < __n {
            // Unlike `append` functions, if the input range points into the string itself, there is no case that the input
            // range could get invalidated by reallocation:
            // 1. If the input range is a subset of the string itself, its size cannot exceed the capacity of the string,
            //    thus no reallocation would happen.
            // 2. In the exotic case where the input range is the byte representation of the string itself, the string
            //    object itself stays valid even if reallocation happens.
            let sz = Self::__Cr_size_const_a6eef(this);
            Self::__Cr___grow_by_without_replace_usize_usize_usize_usize_usize_usize_18b79(
                this,
                cap,
                __n.wrapping_sub(cap),
                sz,
                0,
                sz,
                0,
            );
        }
        let mut p = Self::__Cr___get_pointer_61263(this);
        while !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
            char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, *__first.op_deref() as i8);
            p = p.add(1);
            __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut __first);
        }
        char_traits_i8::__Cr_assign_i8_ref_i8_ref_875d9(p, 0);
        Self::__Cr___set_size_usize_3258d(this, __n);
    }

    #[inline]
    pub unsafe fn __insert_with_size_2324(
        this: *mut Self,
        __pos: __wrap_iter<*const i8>,
        __first: __wrap_iter<*const i16>,
        __last: __wrap_iter<*const i16>,
        __n: usize,
    ) -> __wrap_iter<*mut i8> {
        let ip = __Cr_op_sub_T_T_218_e6543::<i8>(__pos, Self::__Cr_begin_97e26(this)) as usize;
        if __n == 0 {
            return Self::__Cr_begin_97e26(this).__Cr_op_add_isize_const_972f5(ip as isize);
        }
        if !Self::__addr_in_range::<i16>(this, __first.op_deref()) {
            Self::__insert_from_safe_copy_e6ed(this, __n, ip, __first, __last)
        } else {
            rt::local!(temp, Self);
            Self::ctor_7c3b(
                temp,
                rt::zeroed!(__init_with_sentinel_tag),
                __first,
                __last,
                allocator::<i8> { _empty: 0, _of: std::marker::PhantomData },
            );
            let _temp = rt::guard(temp);
            Self::__insert_from_safe_copy_d3da(
                this,
                __n,
                ip,
                Self::__Cr_begin_const_a7072(temp),
                Self::__Cr_end_const_83253(temp),
            )
        }
    }

    #[inline]
    pub unsafe fn shrink_to_fit(this: *mut Self) {
        if !Self::__Cr___is_long_const_a7063(this) {
            return;
        }
        let ptr = Self::__get_long_pointer(this);
        let size = Self::__get_long_size(this);
        let cap = Self::__get_long_cap(this);
        // We're a long string and we're shrinking into the small buffer.
        if Self::__fits_in_sso::<{ Self::string_Enum___min_cap }>(size) {
            rt::local!(g, basic_string___annotation_guard<i8>);
            <basic_string___annotation_guard<i8>>::ctor(g, this);
            let _g = rt::guard(g);
            Self::__Cr___set_short_size_usize_87f44(this, size);
            char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_78697(
                Self::__Cr___get_short_pointer_6e53c(this),
                ptr,
                size.wrapping_add(1),
            );
            allocator_traits::<allocator<i8>>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut (*this).__rep_ as *mut allocator<i8>,
                ptr,
                cap,
            );
            return;
        }
        if Self::__Cr___align_allocation_size_usize_64001::<16, { Self::string_Enum___min_cap }>(size) == cap {
            return;
        }
        rt::local!(g_2, basic_string___annotation_guard<i8>);
        <basic_string___annotation_guard<i8>>::ctor(g_2, this);
        let _g_2 = rt::guard(g_2);
        let buffer = Self::__allocate_long_buffer(&raw mut (*this).__rep_ as *mut allocator<i8>, size);
        // The Standard mandates shrink_to_fit() does not increase the capacity.
        // With equal capacity keep the existing buffer. This avoids extra work
        // due to swapping the elements.
        if buffer.__cap_().wrapping_sub(1) >= Self::__Cr_capacity_const_ace72(this) {
            allocator_traits::<allocator<i8>>::__Cr_deallocate_T_T_usize_3a201(
                &raw mut (*this).__rep_ as *mut allocator<i8>,
                buffer.__data_,
                buffer.__cap_(),
            );
            return;
        }
        char_traits_i8::__Cr_copy_i8_ptr_i8_ptr_usize_78697(
            buffer.__data_,
            Self::__get_long_pointer(this),
            size.wrapping_add(1),
        );
        Self::__Cr___reset_internal_buffer___rep_d0a54(this, <basic_string___rep<i8>>::new(buffer));
    }
}

pub static string_npos_: rt::Const<usize> = rt::Const::new(npos);
