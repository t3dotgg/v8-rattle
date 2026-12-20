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

use crate::lib::absl::functional::any_invocable::AnyInvocable;
use crate::lib::absl::functional::internal::any_invocable::{CoreImplFuzzTest, Impl_2};
use crate::lib::deque::{DequeIteratorFuzzTest, deque};
use crate::lib::memory::{allocator, allocator_traits};
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTest;
use crate::third_party::re2::src::re2::dfa::DFAState;

impl rt::Destroy for deque<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<i32>) { deque::<i32>::destroy::<128, 128>(this) }
}

impl rt::Destroy for deque<*mut DFAState> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<*mut DFAState>) { deque::<*mut DFAState>::destroy::<64, 64>(this) }
}

impl deque<FuzzTest> {
    pub unsafe fn emplace_back_basic_test_info(
        this: *mut Self,
        __args: *mut BasicTestInfo,
        __args_2: *mut AnyInvocable<Impl_2<CoreImplFuzzTest>>,
    ) -> *mut FuzzTest {
        let a = Self::__alloc(this);
        if Self::__back_spare::<4>(this) == 0 {
            Self::__add_back_capacity::<4>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<FuzzTest>>::construct_ptr_allocator_ref_2::<
            *mut BasicTestInfo,
            AnyInvocable<Impl_2<CoreImplFuzzTest>>,
            BasicTestInfo,
            AnyInvocable<Impl_2<CoreImplFuzzTest>>,
        >(*a, Self::end::<4>(this).deref(), __args, __args_2);
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorFuzzTest::dec::<4>(&mut Self::end::<4>(this))).deref()
    }
}
