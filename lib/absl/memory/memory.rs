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

use crate::lib::memory::{ConstructAt, allocator, allocator_traits};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn construct_range_i32(alloc_: Ptr<allocator<i32>>, first: Ptr<i32>, last: Ptr<i32>, args: Ptr<i32>) {
    let mut cur = first;
    while cur != last {
        allocator_traits::<allocator<i32>>::construct_with_arg::<_, Ptr<i32>, _, _, 0, 0, false>(*alloc_, cur, *args);
        cur = cur.add(1);
    }
}

pub unsafe fn construct_range<T: Copy>(alloc_: Ptr<allocator<T>>, first: Ptr<T>, last: Ptr<T>)
where
    Ptr<T>: ConstructAt,
{
    let mut cur = first;
    while cur != last {
        allocator_traits::<allocator<T>>::construct::<T, allocator<T>>(*alloc_, cur);
        cur = cur.add(1);
    }
}
