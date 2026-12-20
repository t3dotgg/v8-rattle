// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/deque

use crate::experimental::redline::core_::environment::ArgSpec;
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__split_buffer::{__Cr___split_buffer_1b0b7, __Cr___split_buffer_pointer_layout_dd893};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_ArgSpec;
use crate::lib::deque::{
    __Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_Binding_76a0, __deque_iterator_Scope_Scope_ptr_326b,
    __deque_iterator_string_8526, __deque_iterator_vector_ArgSpec_881b,
};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

impl __Cr_deque_04573<Binding> {
    #[inline]
    pub unsafe fn __Cr_dtor_a474e(this: *mut Self) {
        Self::__Cr_clear_85e82(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut Binding>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut Binding>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<Binding>>::__Cr_deallocate_T_T_usize_3a201(Self::__alloc(this), *i, 4);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut Binding>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_emplace_back_1636_5e03b(this: *mut Self) -> *mut Binding {
        let a = Self::__alloc(this);
        if Self::__back_spare::<4>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<4>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<Binding>>::construct_Binding_0(*a, Self::__Cr_end_062c3::<4>(this).op_deref());
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_Binding_76a0::op_dec::<4>(&mut Self::__Cr_end_062c3::<4>(this))).op_deref()
    }

    #[inline]
    pub unsafe fn __Cr_clear_85e82(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<4>(this);
        let e = Self::__Cr_end_062c3::<4>(this);
        while !__Cr_op_eq_T_T_4611b::<Binding>(i, e) {
            allocator_traits::<allocator<Binding>>::destroy_Binding_0(*a, i.op_deref());
            __deque_iterator_Binding_76a0::__Cr_op_inc_f0405::<4>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut Binding>::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits::<allocator<Binding>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut Binding>::front(&raw mut (*this).__map_),
                4,
            );
            __Cr___split_buffer_1b0b7::<*mut Binding>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut Binding>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (4isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 4;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<Scope> {
    #[inline]
    pub unsafe fn __Cr_dtor_4ee7d(this: *mut Self) {
        Self::__Cr_clear_f05a0(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut Scope>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut Scope>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<Scope>>::__Cr_deallocate_T_T_usize_3a201(Self::__alloc(this), *i, 4);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut Scope>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_emplace_back_1636_b9cc1(this: *mut Self) -> *mut Scope {
        let a = Self::__alloc(this);
        if Self::__back_spare::<4>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<4>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<Scope>>::construct_Scope_0(*a, Self::__Cr_end_062c3::<4>(this).op_deref());
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_Scope_Scope_ptr_326b::op_dec::<4>(&mut Self::__Cr_end_062c3::<4>(this))).op_deref()
    }

    #[inline]
    pub unsafe fn __Cr_clear_f05a0(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<4>(this);
        let e = Self::__Cr_end_062c3::<4>(this);
        while !__Cr_op_eq_T_T_4611b::<Scope>(i, e) {
            allocator_traits::<allocator<Scope>>::destroy_Scope_0(*a, i.op_deref());
            __deque_iterator_Scope_Scope_ptr_326b::__Cr_op_inc_f0405::<4>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut Scope>::size(&raw const (*this).__map_.base) > 2 {
            allocator_traits::<allocator<Scope>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut Scope>::front(&raw mut (*this).__map_),
                4,
            );
            __Cr___split_buffer_1b0b7::<*mut Scope>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut Scope>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (4isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 4;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_ac387(this: *mut Self) {
        Self::__Cr_clear_84035(this);
        let mut i =
            __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_3a201(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn __Cr_push_back_string_ref_85029(this: *mut Self, __v: *const basic_string<i8>) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_6129b(
            *a,
            Self::__Cr_end_062c3::<21>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    pub unsafe fn emplace_back_string_view_ref(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> *mut basic_string<i8> {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits_allocator_string::construct_T_string_ptr_string_view_ref_361(
            *a,
            Self::__Cr_end_062c3::<21>(this).op_deref(),
            *__args,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_string_8526::op_dec::<21>(&mut Self::__Cr_end_062c3::<21>(this))).op_deref()
    }

    pub unsafe fn __Cr_pop_front_25a8b(this: *mut Self) {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"deque:2192: libc++ Hardening assertion !empty() failed: deque::pop_front called on an empty deque\n"
                    .as_ptr()
            )
        );
        let a = Self::__alloc(this);
        allocator_traits_allocator_string::destroy_string_ptr(
            *a,
            (*__Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::begin(&raw mut (*this).__map_.base)
                .add((*this).__start_ / 21))
            .add((*this).__start_ % 21),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_sub(1);
        (*this).__start_ = (*this).__start_.wrapping_add(1);
        Self::__Cr___maybe_remove_front_spare_bool_95cb7::<21>(this, true);
    }

    #[inline]
    pub unsafe fn __Cr_clear_84035(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<21>(this);
        let e = Self::__Cr_end_062c3::<21>(this);
        while !__Cr_op_eq_T_T_4611b::<basic_string<i8>>(i, e) {
            allocator_traits_allocator_string::destroy_string_ptr(*a, i.op_deref());
            __deque_iterator_string_8526::__Cr_op_inc_f0405::<21>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::size(&raw const (*this).__map_.base)
            > 2
        {
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::front(&raw mut (*this).__map_),
                21,
            );
            __Cr___split_buffer_1b0b7::<*mut basic_string<i8>>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut basic_string<i8>>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<vector_ArgSpec> {
    #[inline]
    pub unsafe fn __Cr_dtor_a295b(this: *mut Self) {
        Self::__Cr_clear_b1804(this);
        let mut i =
            __Cr___split_buffer_pointer_layout_dd893::<*mut vector_ArgSpec>::begin(&raw mut (*this).__map_.base);
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut vector_ArgSpec>::end(&raw mut (*this).__map_.base);
        while i != e {
            allocator_traits::<allocator<vector_ArgSpec>>::__Cr_deallocate_T_T_usize_3a201(Self::__alloc(this), *i, 21);
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut vector_ArgSpec>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn push_back_vector_ArgSpec_ref(this: *mut Self, __v: *mut vector_ArgSpec) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<vector_ArgSpec>>::__Cr_construct_T_T_T_361_26b4f::<ArgSpec>(
            *a,
            Self::__Cr_end_062c3::<21>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b1804(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<21>(this);
        let e = Self::__Cr_end_062c3::<21>(this);
        while !__Cr_op_eq_T_T_4611b::<vector_ArgSpec>(i, e) {
            allocator_traits::<allocator<vector_ArgSpec>>::__Cr_destroy_T_T_372_1c663::<ArgSpec>(*a, i.op_deref());
            __deque_iterator_vector_ArgSpec_881b::__Cr_op_inc_f0405::<21>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut vector_ArgSpec>::size(&raw const (*this).__map_.base) > 2
        {
            allocator_traits::<allocator<vector_ArgSpec>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut vector_ArgSpec>::front(&raw mut (*this).__map_),
                21,
            );
            __Cr___split_buffer_1b0b7::<*mut vector_ArgSpec>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut vector_ArgSpec>::size(&raw const (*this).__map_.base) {
            1 => {
                (*this).__start_ = (21isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 21;
            }
            _ => {}
        }
    }
}
