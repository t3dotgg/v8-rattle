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

use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;
use crate::src::copies::lib::__memory::allocator::allocator_FormatArgImpl;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_FormatArgImpl;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple_allocator_FormatArgImpl_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocation_allocator_FormatArgImpl {
    pub data: *mut FormatArgImpl,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MallocAdapter_allocator_FormatArgImpl_0 {
    pub _empty: u8,
}

impl MallocAdapter_allocator_FormatArgImpl_0 {
    #[inline]
    pub unsafe fn Allocate(
        allocator: *mut allocator_FormatArgImpl,
        requested_capacity: usize,
    ) -> Allocation_allocator_FormatArgImpl {
        Allocation_allocator_FormatArgImpl {
            data: allocator_traits_allocator_FormatArgImpl::allocate(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }

    #[inline]
    pub unsafe fn Deallocate(allocator: *mut allocator_FormatArgImpl, pointer: *mut FormatArgImpl, capacity: usize) {
        allocator_traits_allocator_FormatArgImpl::deallocate(allocator, pointer, capacity);
    }
}

pub unsafe fn ConstructElements_b11f(
    allocator: *mut allocator_FormatArgImpl,
    construct_first: *mut FormatArgImpl,
    values: *mut IteratorValueAdapter_7d5f,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_7d5f::ConstructNext(values, *allocator, construct_first.add(i));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter_7d5f {
    pub it_: *const FormatArgImpl,
}

impl IteratorValueAdapter_7d5f {
    #[inline]
    pub unsafe fn new(it: *const FormatArgImpl) -> Self { Self { it_: it } }

    #[inline]
    pub unsafe fn ConstructNext(this: *mut Self, allocator: allocator_FormatArgImpl, construct_at: *mut FormatArgImpl) {
        allocator_traits_allocator_FormatArgImpl::construct_FormatArgImpl_3f3c(allocator, construct_at, *(*this).it_);
        (*this).it_ = (*this).it_.add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_FormatArgImpl_4_d87f {
    pub metadata_: CompressedTuple_allocator_FormatArgImpl_usize,
    pub data_: Storage_FormatArgImpl_4_d87f_Data,
}

impl Storage_FormatArgImpl_4_d87f {
    #[inline]
    pub unsafe fn NextCapacity(current_capacity: usize) -> usize { current_capacity.wrapping_mul(2) }

    #[inline]
    pub unsafe fn ComputeCapacity(current_capacity: usize, requested_capacity: usize) -> usize {
        Self::NextCapacity(current_capacity).max(requested_capacity)
    }

    #[inline]
    pub unsafe fn new(allocator: allocator_FormatArgImpl) -> Self {
        Self {
            metadata_: CompressedTuple_allocator_FormatArgImpl_usize::new_af72(allocator, 0),
            data_: rt::room!(Storage_FormatArgImpl_4_d87f_Data),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::GetSizeAndIsAllocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::DeallocateIfAllocated(this);
    }

    #[inline]
    pub unsafe fn GetSizeAndIsAllocated(this: *mut Self) -> *mut usize {
        CompressedTuple_allocator_FormatArgImpl_usize::get_1(&raw mut (*this).metadata_)
    }

    #[inline]
    pub unsafe fn GetSizeAndIsAllocated_const(this: *const Self) -> *const usize {
        CompressedTuple_allocator_FormatArgImpl_usize::get_1_const(&raw const (*this).metadata_)
    }

    #[inline]
    pub unsafe fn GetIsAllocated(this: *const Self) -> bool { (*Self::GetSizeAndIsAllocated_const(this) & 1) != 0 }

    #[inline]
    pub unsafe fn GetAllocatedData(this: *mut Self) -> *mut FormatArgImpl {
        (*(*this).data_.allocated()).allocated_data
    }

    #[inline]
    pub unsafe fn GetInlinedData(this: *mut Self) -> *mut FormatArgImpl {
        &raw mut (*this).data_.inlined.inlined_data as *mut FormatArgImpl
    }

    #[inline]
    pub unsafe fn GetAllocatedCapacity(this: *const Self) -> usize { (*(*this).data_.allocated()).allocated_capacity }

    #[inline]
    pub unsafe fn GetInlinedCapacity(this: *const Self) -> usize { Self::kOptimalInlinedSize }

    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_FormatArgImpl {
        CompressedTuple_allocator_FormatArgImpl_usize::get_0(&raw mut (*this).metadata_)
    }

    #[inline]
    pub unsafe fn GetAllocator_const(this: *const Self) -> *const allocator_FormatArgImpl {
        CompressedTuple_allocator_FormatArgImpl_usize::get_0_const(&raw const (*this).metadata_)
    }

    #[inline]
    pub unsafe fn SetIsAllocated(this: *mut Self) { *Self::GetSizeAndIsAllocated(this) |= 1; }

    #[inline]
    pub unsafe fn AddSize(this: *mut Self, count: usize) {
        let p_1 = Self::GetSizeAndIsAllocated(this);
        *p_1 = (*p_1).wrapping_add(count << 1);
    }

    #[inline]
    pub unsafe fn SetAllocation(this: *mut Self, allocation: Allocation_allocator_FormatArgImpl) {
        (*(*this).data_.allocated()).allocated_data = allocation.data;
        (*(*this).data_.allocated()).allocated_capacity = allocation.capacity;
    }

    #[inline]
    pub unsafe fn DeallocateIfAllocated(this: *mut Self) {
        if Self::GetIsAllocated(this) {
            MallocAdapter_allocator_FormatArgImpl_0::Deallocate(
                Self::GetAllocator(this),
                Self::GetAllocatedData(this),
                Self::GetAllocatedCapacity(this),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_FormatArgImpl_4_d87f_Allocated {
    pub allocated_data: *mut FormatArgImpl,
    pub allocated_capacity: usize,
}

impl Storage_FormatArgImpl_4_d87f {
    // `kOptimalInlinedSize` is an automatically adjusted inlined capacity of the
    // `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    // the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const kOptimalInlinedSize: usize = 4;
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Storage_FormatArgImpl_4_d87f_Inlined {
    pub inlined_data: [u8; 64],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_FormatArgImpl_4_d87f_Data {
    pub inlined: Storage_FormatArgImpl_4_d87f_Inlined,
}

impl Storage_FormatArgImpl_4_d87f_Data {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> *mut Storage_FormatArgImpl_4_d87f_Allocated {
        &raw const *self as *mut Storage_FormatArgImpl_4_d87f_Allocated
    }
}

impl Storage_FormatArgImpl_4_d87f {
    pub unsafe fn Initialize_e110(this: *mut Self, mut values: IteratorValueAdapter_7d5f, new_size: usize) {
        let mut construct_data = std::ptr::null_mut::<FormatArgImpl>();
        if new_size > Self::GetInlinedCapacity(this) {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `ConstructElements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity = Self::ComputeCapacity(Self::GetInlinedCapacity(this), new_size);
            let allocation =
                MallocAdapter_allocator_FormatArgImpl_0::Allocate(Self::GetAllocator(this), requested_capacity);
            construct_data = allocation.data;
            Self::SetAllocation(this, allocation);
            Self::SetIsAllocated(this);
        } else {
            construct_data = Self::GetInlinedData(this);
        }
        ConstructElements_b11f(Self::GetAllocator(this), construct_data, &raw mut values, new_size);
        // Since the initial size was guaranteed to be `0` and the allocated bit is
        // already correct for either case, *adding* `new_size` gives us the correct
        // result faster than setting it directly.
        Self::AddSize(this, new_size);
    }
}
