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
use crate::lib::absl::functional::internal::any_invocable::Impl_3;
use crate::lib::deque::deque;
use crate::lib::memory::allocator_traits;
use crate::third_party::fuzztest::src::fuzztest::internal::registration::BasicTestInfo;
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::FuzzTest;
use crate::third_party::re2::src::re2::dfa::DFAState;
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for deque<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<i32>) { deque::<i32>::destroy::<128, 128>(&*this) }
}

impl rt::Destroy for deque<Ptr<DFAState>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut deque<Ptr<DFAState>>) { deque::<Ptr<DFAState>>::destroy::<64, 64>(&*this) }
}

impl deque<FuzzTest> {
    pub unsafe fn emplace_back_fn(
        &self,
        __args: Ptr<BasicTestInfo>,
        __args_2: Ptr<AnyInvocable<Impl_3>>,
    ) -> Ptr<FuzzTest> {
        let a = self.__alloc();
        if self.__back_spare::<4>() == 0 {
            self.__add_back_capacity::<4>();
        }
        // __back_spare() >= 1
        allocator_traits::construct_with_2_args_allocator(*a, self.end_mut::<4>().deref(), __args, __args_2);
        let p = self.__size_mut();
        *p.m() = (*p).wrapping_add(1);
        (*Ptr::to(&mut self.end_mut::<4>()).dec::<4>()).deref()
    }
}
