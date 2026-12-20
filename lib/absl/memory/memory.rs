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

use crate::lib::memory::{Construct_3, allocator, allocator_traits};

pub unsafe fn construct_range_i32(alloc_: *mut allocator<i32>, first: *mut i32, last: *mut i32, args: *const i32) {
    let mut cur = first;
    while cur != last {
        allocator_traits::<allocator<i32>>::construct_ref_3::<allocator<i32>, i32>(*alloc_, cur, *args);
        cur = cur.add(1);
    }
}

pub unsafe fn construct_range<T: Copy>(alloc_: *mut allocator<T>, first: *mut T, last: *mut T)
where
    allocator_traits<allocator<T>>: Construct_3<allocator<T>, T>,
{
    let mut cur = first;
    while cur != last {
        <allocator_traits<allocator<T>> as Construct_3<allocator<T>, T>>::construct(*alloc_, cur);
        cur = cur.add(1);
    }
}
