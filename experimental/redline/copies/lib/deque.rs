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

use crate::lib::deque::{__deque_iterator, deque};
use crate::lib::memory::{allocator, allocator_traits};
use crate::lib::string::string;
use crate::lib::string_view::string_view;

impl deque<string> {
    pub unsafe fn push_back_copy_string(this: *mut Self, __v: *const string) {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<string>>::construct::<string, *const string, (), false, (), (), false>(
            *a,
            Self::end_mut::<21>(this).deref(),
            __v,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
    }

    pub unsafe fn emplace_back_string_view(this: *mut Self, __args: *mut string_view) -> *mut string {
        let a = Self::__alloc(this);
        if Self::__back_spare::<21>(this) == 0 {
            Self::__add_back_capacity::<21>(this);
        }
        // __back_spare() >= 1
        allocator_traits::<allocator<string>>::construct_string_allocator_ref(
            *a,
            Self::end_mut::<21>(this).deref(),
            *__args,
        );
        let p = Self::__size_mut(this);
        *p = (*p).wrapping_add(1);
        (*__deque_iterator::<string, *mut string, *mut *mut string>::dec::<21>(&mut Self::end_mut::<21>(this))).deref()
    }
}
