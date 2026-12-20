// Copyright 2017 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: memory.h
// -----------------------------------------------------------------------------
//
// This header file contains utility functions for managing the creation and
// conversion of smart pointers. This file is an extension to the C++
// standard <memory> library header file.
//
// From third_party/abseil-cpp/absl/memory/memory.h

use crate::lib::string_view::string_view;
use crate::src::copies::lib::__memory::allocator::{allocator_i32, allocator_string_view};
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_i32, allocator_traits_allocator_string_view,
};
use crate::test_::unittests::copies::lib::__memory::allocator::allocator_InstCond;
use crate::test_::unittests::copies::lib::__memory::allocator_traits::allocator_traits_allocator_InstCond;
use crate::third_party::re2::src::re2::onepass::InstCond;

pub unsafe fn ConstructRange_allocator_i32_i32_ptr_i32(
    alloc_: *mut allocator_i32,
    first: *mut i32,
    last: *mut i32,
    args: *const i32,
) {
    let mut cur = first;
    while cur != last {
        allocator_traits_allocator_i32::__Cr_construct_i32_i32_ref_0_allocator_i32_ref_i32_ptr_i32_ref_361_8e4a2(
            *alloc_, cur, *args,
        );
        cur = cur.add(1);
    }
}

pub unsafe fn ConstructRange_allocator_InstCond_InstCond_ptr(
    alloc_: *mut allocator_InstCond,
    first: *mut InstCond,
    last: *mut InstCond,
) {
    let mut cur = first;
    while cur != last {
        allocator_traits_allocator_InstCond::construct_InstCond_0(*alloc_, cur);
        cur = cur.add(1);
    }
}

pub unsafe fn ConstructRange_53ac(alloc_: *mut allocator_string_view, first: *mut string_view, last: *mut string_view) {
    let mut cur = first;
    while cur != last {
        allocator_traits_allocator_string_view::construct_string_view_0(*alloc_, cur);
        cur = cur.add(1);
    }
}
