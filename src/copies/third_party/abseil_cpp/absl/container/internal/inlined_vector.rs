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

use crate::lib::__memory::allocator::allocator;
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    IteratorValueAdapter_7d5f, MallocAdapter, Storage_FormatArgImpl_4_d87f,
    inlined_vector_internal_ConstructElements_T_T_T_usize_130_54d63,
};

impl Storage_FormatArgImpl_4_d87f {
    #[inline]
    pub unsafe fn inlined_vector_internal_dtor_7d47e(this: *mut Self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::GetSizeAndIsAllocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::inlined_vector_internal_DeallocateIfAllocated_e58a1(this);
    }

    /// `kOptimalInlinedSize` is an automatically adjusted inlined capacity of the
    /// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    /// the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const inlined_vector_internal_kOptimalInlinedSize_7620f: usize = 4;

    pub unsafe fn Initialize_e110(this: *mut Self, mut values: IteratorValueAdapter_7d5f, new_size: usize) {
        // Only callable from constructors!
        let construct_data: *mut FormatArgImpl;
        if new_size > Self::GetInlinedCapacity::<{ Self::inlined_vector_internal_kOptimalInlinedSize_7620f }>(this) {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `ConstructElements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity = Self::ComputeCapacity(
                Self::GetInlinedCapacity::<{ Self::inlined_vector_internal_kOptimalInlinedSize_7620f }>(this),
                new_size,
            );
            let allocation =
                MallocAdapter::<allocator<FormatArgImpl>>::Allocate(Self::GetAllocator(this), requested_capacity);
            construct_data = allocation.data;
            Self::SetAllocation(this, allocation);
            Self::SetIsAllocated(this);
        } else {
            construct_data = Self::inlined_vector_internal_GetInlinedData_9f8d7(this);
        }
        inlined_vector_internal_ConstructElements_T_T_T_usize_130_54d63::<FormatArgImpl>(
            Self::GetAllocator(this),
            construct_data,
            &raw mut values,
            new_size,
        );
        // Since the initial size was guaranteed to be `0` and the allocated bit is
        // already correct for either case, *adding* `new_size` gives us the correct
        // result faster than setting it directly.
        Self::AddSize(this, new_size);
    }
}
