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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__split_buffer::{__Cr___split_buffer_1b0b7, __Cr___split_buffer_pointer_layout_dd893};
use crate::lib::deque::{
    __Cr_deque_04573, __Cr_op_eq_T_T_4611b, __deque_iterator_FuzzTest_8b07, __deque_iterator_Input_Input_ptr_e4fd,
    __deque_iterator_Thread_b3fa,
};
use crate::lib::third_party::abseil_cpp::absl::functional::any_invocable::AnyInvocable;
use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{CoreImpl_0_9a01, Impl};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{FuzzTest, FuzzTestFuzzerImpl_Input};
use crate::third_party::re2::src::re2::dfa::DFA_State;
use crate::third_party::re2::src::re2::nfa::NFA_Thread;

impl rt::Destroy for __Cr_deque_04573<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_deque_04573<i32>) { __Cr_deque_04573::<i32>::__Cr_dtor_9932f::<128, 128>(this) }
}

impl rt::Destroy for __Cr_deque_04573<*mut DFA_State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_deque_04573<*mut DFA_State>) {
        __Cr_deque_04573::<*mut DFA_State>::__Cr_dtor_9932f::<64, 64>(this)
    }
}

impl __Cr_deque_04573<FuzzTestFuzzerImpl_Input> {
    #[inline]
    pub unsafe fn __Cr_dtor_9cf80(this: *mut Self) {
        Self::__Cr_clear_d3ef1(this);
        let mut i = __Cr___split_buffer_pointer_layout_dd893::<*mut FuzzTestFuzzerImpl_Input>::begin(
            &raw mut (*this).__map_.base,
        );
        let e = __Cr___split_buffer_pointer_layout_dd893::<*mut FuzzTestFuzzerImpl_Input>::end(
            &raw mut (*this).__map_.base,
        );
        while i != e {
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::__Cr_deallocate_T_T_usize_3a201(
                Self::__alloc(this),
                *i,
                12,
            );
            i = i.add(1);
        }
        __Cr___split_buffer_1b0b7::<*mut FuzzTestFuzzerImpl_Input>::__Cr_dtor_2dbef(&raw mut (*this).__map_);
    }

    pub unsafe fn push_back_Input_ref(this: *mut Self, __v: *mut FuzzTestFuzzerImpl_Input) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<12>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<12>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::construct_Input_Input_0(
            *a,
            Self::__Cr_end_062c3::<12>(this).op_deref(),
            __v,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
    }

    #[inline]
    pub unsafe fn __Cr_clear_d3ef1(this: *mut Self) {
        let a = Self::__alloc(this);
        let mut i = Self::__Cr_begin_a401d::<12>(this);
        let e = Self::__Cr_end_062c3::<12>(this);
        while !__Cr_op_eq_T_T_4611b::<FuzzTestFuzzerImpl_Input>(i, e) {
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::destroy_Input_0(*a, i.op_deref());
            __deque_iterator_Input_Input_ptr_e4fd::__Cr_op_inc_f0405::<12>(&raw mut i);
        }
        *Self::__size(this) = 0;
        while __Cr___split_buffer_pointer_layout_dd893::<*mut FuzzTestFuzzerImpl_Input>::size(
            &raw const (*this).__map_.base,
        ) > 2
        {
            allocator_traits::<allocator<FuzzTestFuzzerImpl_Input>>::__Cr_deallocate_T_T_usize_3a201(
                a,
                *__Cr___split_buffer_1b0b7::<*mut FuzzTestFuzzerImpl_Input>::front(&raw mut (*this).__map_),
                12,
            );
            __Cr___split_buffer_1b0b7::<*mut FuzzTestFuzzerImpl_Input>::pop_front(&raw mut (*this).__map_);
        }
        match __Cr___split_buffer_pointer_layout_dd893::<*mut FuzzTestFuzzerImpl_Input>::size(
            &raw const (*this).__map_.base,
        ) {
            1 => {
                (*this).__start_ = (12isize / 2) as usize;
            }
            2 => {
                (*this).__start_ = 12;
            }
            _ => {}
        }
    }
}

impl __Cr_deque_04573<FuzzTest> {
    pub unsafe fn emplace_back_BasicTestInfo_AnyInvocable_fn(
        this: *mut Self,
        __args: *mut BasicTestInfo,
        __args_2: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>,
    ) -> *mut FuzzTest {
        let a = Self::__alloc(this);
        if Self::__back_spare::<4>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<4>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<FuzzTest>>::construct_FuzzTest_de01(
            *a,
            Self::__Cr_end_062c3::<4>(this).op_deref(),
            __args,
            __args_2,
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_FuzzTest_8b07::op_dec::<4>(&mut Self::__Cr_end_062c3::<4>(this))).op_deref()
    }
}

impl __Cr_deque_04573<NFA_Thread> {
    pub unsafe fn __Cr_emplace_back_1636_41c95(this: *mut Self) -> *mut NFA_Thread {
        let a = Self::__alloc(this);
        if Self::__back_spare::<32>(this) == 0 {
            Self::__Cr___add_back_capacity_e283d::<32>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<NFA_Thread>>::__Cr_construct_T_T_361_564e9::<NFA_Thread>(
            *a,
            Self::__Cr_end_062c3::<32>(this).op_deref(),
        );
        let p_1 = Self::__size(this);
        *p_1 = (*p_1).wrapping_add(1);
        (*__deque_iterator_Thread_b3fa::op_dec::<32>(&mut Self::__Cr_end_062c3::<32>(this))).op_deref()
    }
}
