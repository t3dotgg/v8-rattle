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

use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::lib::memory::allocator;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    IteratorValueAdapter, MallocAdapter, StorageFormatArgImpl, construct_elements,
};

impl StorageFormatArgImpl {
    /// `OPTIMAL_INLINED_SIZE` is an automatically adjusted inlined capacity of the
    /// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    /// the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const OPTIMAL_INLINED_SIZE: usize = 4;

    pub unsafe fn initialize(
        this: *mut Self,
        mut values: IteratorValueAdapter<allocator<FormatArgImpl>, *const FormatArgImpl>,
        new_size: usize,
    ) {
        // Only callable from constructors!
        let construct_data: *mut FormatArgImpl;
        if new_size > Self::get_inlined_capacity::<{ Self::OPTIMAL_INLINED_SIZE }>(this) {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `construct_elements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity =
                Self::compute_capacity(Self::get_inlined_capacity::<{ Self::OPTIMAL_INLINED_SIZE }>(this), new_size);
            let allocation =
                MallocAdapter::<allocator<FormatArgImpl>>::allocate(Self::get_allocator_mut(this), requested_capacity);
            construct_data = allocation.data;
            Self::set_allocation(this, allocation);
            Self::set_is_allocated(this);
        } else {
            construct_data = Self::get_inlined_data_mut(this);
        }
        construct_elements::<FormatArgImpl, IteratorValueAdapter<allocator<FormatArgImpl>, *const FormatArgImpl>>(
            Self::get_allocator_mut(this),
            construct_data,
            &raw mut values,
            new_size,
        );
        // Since the initial size was guaranteed to be `0` and the allocated bit is
        // already correct for either case, *adding* `new_size` gives us the correct
        // result faster than setting it directly.
        Self::add_size(this, new_size);
    }
}
