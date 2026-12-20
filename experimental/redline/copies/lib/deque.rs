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

use crate::lib::deque::{DequeIteratorString_2, deque};
use crate::lib::memory::AllocatorTraitsStringBasicString;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;

impl deque<basic_string<i8>> {
    pub unsafe fn push_back_string(this: *mut Self, __v: *const basic_string<i8>) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        AllocatorTraitsStringBasicString::construct_string_string::<*const basic_string<i8>>(
            *a,
            Self::end::<21>(this).deref(),
            __v,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn emplace_back_string_view(
        this: *mut Self,
        __args: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> *mut basic_string<i8> {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        AllocatorTraitsStringBasicString::construct_string_2::<basic_string_view<i8, CharTraitsI8>>(
            *a,
            Self::end::<21>(this).deref(),
            *__args,
        );
        let p = Self::__size(this);
        *p = (*p).wrapping_add(1);
        (*DequeIteratorString_2::dec::<21>(&mut Self::end::<21>(this))).deref()
    }
}
