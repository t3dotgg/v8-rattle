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
use rt::{Place as _, Ptr, Text as _};

impl StorageFormatArgImpl {
    /// `OPTIMAL_INLINED_SIZE` is an automatically adjusted inlined capacity of the
    /// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    /// the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const OPTIMAL_INLINED_SIZE: usize = 4;

    pub unsafe fn initialize(
        &self,
        mut values: IteratorValueAdapter<allocator<FormatArgImpl>, Ptr<FormatArgImpl>>,
        new_size: usize,
    ) {
        // Only callable from constructors!
        let construct_data: Ptr<FormatArgImpl>;
        if new_size > self.get_inlined_capacity::<{ Self::OPTIMAL_INLINED_SIZE }>() {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `ConstructElements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity =
                Self::compute_capacity(self.get_inlined_capacity::<{ Self::OPTIMAL_INLINED_SIZE }>(), new_size);
            let allocation = MallocAdapter::allocate(self.get_allocator_mut(), requested_capacity);
            construct_data = allocation.data;
            self.set_allocation(allocation);
            self.set_is_allocated();
        } else {
            construct_data = self.get_inlined_data_mut();
        }
        construct_elements(self.get_allocator_mut(), construct_data, values.p(), new_size);
        // Since the initial size was guaranteed to be `0` and the allocated bit is
        // already correct for either case, *adding* `new_size` gives us the correct
        // result faster than setting it directly.
        self.add_size(new_size);
    }
}
