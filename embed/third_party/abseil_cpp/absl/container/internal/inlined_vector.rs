// Copyright 2019 The Abseil Authors.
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
// From third_party/abseil-cpp/absl/container/internal/inlined_vector.h
// What libv8.so has in another form than third_party/abseil_cpp/absl/container/internal/inlined_vector.rs, or alone.

use super::*;
use crate::src::base::growing_circular_queue::Allocate;

impl DestroyAdapter {
    #[inline]
    pub unsafe fn destroy_elements(
        allocator: *mut allocator<Payload>,
        destroy_first: *mut Payload,
        destroy_size: usize,
    ) {
        let mut i = destroy_size;
        while i != 0 {
            i -= 1;
            allocator_traits::<allocator<Payload>>::destroy(*allocator, destroy_first.add(i));
        }
    }
}

impl<T: Copy> MallocAdapter<allocator<T>> {
    #[inline]
    pub unsafe fn allocate(allocator: *mut allocator<T>, requested_capacity: usize) -> Allocation<T>
    where
        allocator<T>: Allocate<T>,
    {
        Allocation::<T> {
            data: allocator_traits::<allocator<T>>::allocate::<T>(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }
}

impl<T: Copy> AllocationTransaction<T> {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, requested_capacity: usize) -> *mut T
    where
        allocator<T>: Allocate<T>,
    {
        let result = MallocAdapter::<allocator<T>>::allocate(Self::get_allocator(this), requested_capacity);
        *Self::get_data(this) = result.data;
        *Self::get_capacity(this) = result.capacity;
        result.data
    }
}
