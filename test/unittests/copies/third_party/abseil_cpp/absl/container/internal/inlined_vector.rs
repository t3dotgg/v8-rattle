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

use crate::lib::__iterator::distance::distance_const_u8_ptr;
use crate::src::copies::lib::__algorithm::move_backward::move_backward_u8_ptr_u8_ptr;
use crate::src::copies::lib::__memory::allocator::allocator_u8;
use crate::src::copies::lib::__memory::allocator_traits::allocator_traits_allocator_u8;
use crate::test_::unittests::copies::lib::__iterator::move_iterator::move_iterator_u8_ptr;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::types::span::Span_u8;
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTuple_allocator_u8_u8_ptr, CompressedTuple_allocator_u8_usize,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocation_allocator_u8 {
    pub data: *mut u8,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MallocAdapter_allocator_u8_0 {
    pub _empty: u8,
}

impl MallocAdapter_allocator_u8_0 {
    #[inline]
    pub unsafe fn Allocate(allocator: *mut allocator_u8, requested_capacity: usize) -> Allocation_allocator_u8 {
        Allocation_allocator_u8 {
            data: allocator_traits_allocator_u8::allocate(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }

    #[inline]
    pub unsafe fn Deallocate(allocator: *mut allocator_u8, pointer: *mut u8, capacity: usize) {
        allocator_traits_allocator_u8::deallocate(allocator, pointer, capacity);
    }
}

pub unsafe fn ConstructElements_allocator_u8_1b43(
    allocator: *mut allocator_u8,
    construct_first: *mut u8,
    values: *mut CopyValueAdapter_allocator_u8,
    construct_size: usize,
) {
    for i in 0..construct_size {
        CopyValueAdapter_allocator_u8::ConstructNext(values, *allocator, construct_first.add(i));
    }
}

pub unsafe fn ConstructElements_allocator_u8_fad2(
    allocator: *mut allocator_u8,
    construct_first: *mut u8,
    values: *mut IteratorValueAdapter_allocator_u8_b14a,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_allocator_u8_b14a::ConstructNext(values, *allocator, construct_first.add(i));
    }
}

pub unsafe fn AssignElements_allocator_u8_08f7(
    assign_first: *mut u8,
    values: *mut CopyValueAdapter_allocator_u8,
    assign_size: usize,
) {
    for i in 0..assign_size {
        CopyValueAdapter_allocator_u8::AssignNext(values, assign_first.add(i));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageView_allocator_u8 {
    pub data: *mut u8,
    pub size: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter_allocator_u8_b14a {
    pub it_: move_iterator_u8_ptr,
}

impl IteratorValueAdapter_allocator_u8_b14a {
    #[inline]
    pub unsafe fn new(it: move_iterator_u8_ptr) -> Self { Self { it_: it } }

    #[inline]
    pub unsafe fn ConstructNext(this: *mut Self, allocator: allocator_u8, construct_at: *mut u8) {
        allocator_traits_allocator_u8::construct_u8_u8_0(
            allocator,
            construct_at,
            *move_iterator_u8_ptr::op_deref(&raw const (*this).it_),
        );
        move_iterator_u8_ptr::op_inc(&raw mut (*this).it_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyValueAdapter_allocator_u8 {
    pub ptr_: *const u8,
}

impl CopyValueAdapter_allocator_u8 {
    #[inline]
    pub unsafe fn new(p: *const u8) -> Self { Self { ptr_: p } }

    #[inline]
    pub unsafe fn ConstructNext(this: *mut Self, allocator: allocator_u8, construct_at: *mut u8) {
        allocator_traits_allocator_u8::__Cr_construct_u8_u8_ref_0_allocator_u8_ref_u8_ptr_u8_ref_361_eea32(
            allocator,
            construct_at,
            *(*this).ptr_,
        );
    }

    #[inline]
    pub unsafe fn AssignNext(this: *mut Self, assign_at: *mut u8) { *assign_at = *(*this).ptr_; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTransaction_allocator_u8 {
    pub allocator_data_: CompressedTuple_allocator_u8_u8_ptr,
    pub capacity_: usize,
}

impl rt::Destroy for AllocationTransaction_allocator_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationTransaction_allocator_u8) { AllocationTransaction_allocator_u8::dtor(this) }
}

impl AllocationTransaction_allocator_u8 {
    #[inline]
    pub unsafe fn new(allocator: allocator_u8) -> Self {
        Self {
            allocator_data_: CompressedTuple_allocator_u8_u8_ptr::new_allocator_u8_ref_mutrtcvoid_1(
                allocator,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            capacity_: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::DidAllocate(this) {
            MallocAdapter_allocator_u8_0::Deallocate(
                Self::GetAllocator(this),
                *Self::GetData(this),
                *Self::GetCapacity(this),
            );
        }
    }

    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_u8 {
        CompressedTuple_allocator_u8_u8_ptr::get_0(&raw mut (*this).allocator_data_)
    }

    #[inline]
    pub unsafe fn GetData(this: *mut Self) -> *mut *mut u8 {
        CompressedTuple_allocator_u8_u8_ptr::get_1(&raw mut (*this).allocator_data_)
    }

    #[inline]
    pub unsafe fn GetCapacity(this: *mut Self) -> *mut usize { &raw mut (*this).capacity_ }

    #[inline]
    pub unsafe fn DidAllocate(this: *mut Self) -> bool { !(*Self::GetData(this)).is_null() }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, requested_capacity: usize) -> *mut u8 {
        let result = MallocAdapter_allocator_u8_0::Allocate(Self::GetAllocator(this), requested_capacity);
        *Self::GetData(this) = result.data;
        *Self::GetCapacity(this) = result.capacity;
        result.data
    }

    #[inline]
    pub unsafe fn Release(this: *mut Self) -> Allocation_allocator_u8 {
        let result = Allocation_allocator_u8 { data: *Self::GetData(this), capacity: *Self::GetCapacity(this) };
        Self::Reset(this);
        result
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        *Self::GetData(this) = std::ptr::null_mut::<u8>();
        *Self::GetCapacity(this) = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructionTransaction_allocator_u8 {
    pub allocator_data_: CompressedTuple_allocator_u8_u8_ptr,
    pub size_: usize,
}

impl ConstructionTransaction_allocator_u8 {
    #[inline]
    pub unsafe fn new(allocator: allocator_u8) -> Self {
        Self {
            allocator_data_: CompressedTuple_allocator_u8_u8_ptr::new_allocator_u8_ref_mutrtcvoid_1(
                allocator,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            size_: 0,
        }
    }

    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_u8 {
        CompressedTuple_allocator_u8_u8_ptr::get_0(&raw mut (*this).allocator_data_)
    }

    #[inline]
    pub unsafe fn GetData(this: *mut Self) -> *mut *mut u8 {
        CompressedTuple_allocator_u8_u8_ptr::get_1(&raw mut (*this).allocator_data_)
    }

    #[inline]
    pub unsafe fn GetSize(this: *mut Self) -> *mut usize { &raw mut (*this).size_ }

    #[inline]
    pub unsafe fn Construct_CopyValueAdapter_allocator_u8(
        this: *mut Self,
        data: *mut u8,
        values: *mut CopyValueAdapter_allocator_u8,
        size: usize,
    ) {
        ConstructElements_allocator_u8_1b43(Self::GetAllocator(this), data, values, size);
        *Self::GetData(this) = data;
        *Self::GetSize(this) = size;
    }

    #[inline]
    pub unsafe fn Construct_8cad(
        this: *mut Self,
        data: *mut u8,
        values: *mut IteratorValueAdapter_allocator_u8_b14a,
        size: usize,
    ) {
        ConstructElements_allocator_u8_fad2(Self::GetAllocator(this), data, values, size);
        *Self::GetData(this) = data;
        *Self::GetSize(this) = size;
    }

    #[inline]
    pub unsafe fn Commit(this: *mut Self) {
        *Self::GetData(this) = std::ptr::null_mut::<u8>();
        *Self::GetSize(this) = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_u8_2048_allocator_u8 {
    pub metadata_: CompressedTuple_allocator_u8_usize,
    pub data_: Storage_u8_2048_allocator_u8_Data,
}

impl Storage_u8_2048_allocator_u8 {
    #[inline]
    pub unsafe fn NextCapacity(current_capacity: usize) -> usize { current_capacity.wrapping_mul(2) }

    #[inline]
    pub unsafe fn ComputeCapacity(current_capacity: usize, requested_capacity: usize) -> usize {
        Self::NextCapacity(current_capacity).max(requested_capacity)
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).metadata_ = CompressedTuple_allocator_u8_usize::new_allocator_u8_u32_1(rt::zeroed!(allocator_u8), 0);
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
        CompressedTuple_allocator_u8_usize::get_1(&raw mut (*this).metadata_)
    }

    #[inline]
    pub unsafe fn GetSizeAndIsAllocated_const(this: *const Self) -> *const usize {
        CompressedTuple_allocator_u8_usize::get_1_const(&raw const (*this).metadata_)
    }

    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize { *Self::GetSizeAndIsAllocated_const(this) >> 1 }

    #[inline]
    pub unsafe fn GetIsAllocated(this: *const Self) -> bool { (*Self::GetSizeAndIsAllocated_const(this) & 1) != 0 }

    #[inline]
    pub unsafe fn GetAllocatedData(this: *mut Self) -> *mut u8 { (*(*this).data_.allocated()).allocated_data }

    #[inline]
    pub unsafe fn GetAllocatedData_const(this: *const Self) -> *const u8 { (*(*this).data_.allocated()).allocated_data }

    #[inline]
    pub unsafe fn GetInlinedData(this: *mut Self) -> *mut u8 { &raw mut (*this).data_.inlined.inlined_data as *mut u8 }

    #[inline]
    pub unsafe fn GetInlinedData_const(this: *const Self) -> *const u8 {
        &raw const (*this).data_.inlined.inlined_data as *const u8
    }

    #[inline]
    pub unsafe fn GetAllocatedCapacity(this: *const Self) -> usize { (*(*this).data_.allocated()).allocated_capacity }

    #[inline]
    pub unsafe fn GetInlinedCapacity(this: *const Self) -> usize { Self::kOptimalInlinedSize }

    #[inline]
    pub unsafe fn MakeStorageView(this: *mut Self) -> StorageView_allocator_u8 {
        if Self::GetIsAllocated(this) {
            StorageView_allocator_u8 {
                data: Self::GetAllocatedData(this),
                size: Self::GetSize(this),
                capacity: Self::GetAllocatedCapacity(this),
            }
        } else {
            StorageView_allocator_u8 {
                data: Self::GetInlinedData(this),
                size: Self::GetSize(this),
                capacity: Self::GetInlinedCapacity(this),
            }
        }
    }

    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_u8 {
        CompressedTuple_allocator_u8_usize::get_0(&raw mut (*this).metadata_)
    }

    #[inline]
    pub unsafe fn GetAllocator_const(this: *const Self) -> *const allocator_u8 {
        CompressedTuple_allocator_u8_usize::get_0_const(&raw const (*this).metadata_)
    }

    #[inline]
    pub unsafe fn SetAllocatedSize(this: *mut Self, size: usize) {
        *Self::GetSizeAndIsAllocated(this) = (size << 1) | 1;
    }

    #[inline]
    pub unsafe fn AddSize(this: *mut Self, count: usize) {
        let p_1 = Self::GetSizeAndIsAllocated(this);
        *p_1 = (*p_1).wrapping_add(count << 1);
    }

    #[inline]
    pub unsafe fn SetAllocation(this: *mut Self, allocation: Allocation_allocator_u8) {
        (*(*this).data_.allocated()).allocated_data = allocation.data;
        (*(*this).data_.allocated()).allocated_capacity = allocation.capacity;
    }

    #[inline]
    pub unsafe fn DeallocateIfAllocated(this: *mut Self) {
        if Self::GetIsAllocated(this) {
            MallocAdapter_allocator_u8_0::Deallocate(
                Self::GetAllocator(this),
                Self::GetAllocatedData(this),
                Self::GetAllocatedCapacity(this),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_u8_2048_allocator_u8_Allocated {
    pub allocated_data: *mut u8,
    pub allocated_capacity: usize,
}

impl Storage_u8_2048_allocator_u8 {
    // `kOptimalInlinedSize` is an automatically adjusted inlined capacity of the
    // `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    // the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const kOptimalInlinedSize: usize = 2048;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_u8_2048_allocator_u8_Inlined {
    pub inlined_data: [u8; 2048],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Storage_u8_2048_allocator_u8_Data {
    pub inlined: Storage_u8_2048_allocator_u8_Inlined,
}

impl Storage_u8_2048_allocator_u8_Data {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> *mut Storage_u8_2048_allocator_u8_Allocated {
        &raw const *self as *mut Storage_u8_2048_allocator_u8_Allocated
    }
}

impl Storage_u8_2048_allocator_u8 {
    pub unsafe fn Insert_CopyValueAdapter_allocator_u8(
        this: *mut Self,
        pos: *const u8,
        mut values: CopyValueAdapter_allocator_u8,
        insert_count: usize,
    ) -> *mut u8 {
        let storage_view = Self::MakeStorageView(this);
        let insert_index = distance_const_u8_ptr(storage_view.data, pos) as usize;
        let insert_end_index: usize = insert_index.wrapping_add(insert_count);
        let new_size: usize = storage_view.size.wrapping_add(insert_count);
        if new_size > storage_view.capacity {
            let mut allocation_tx = AllocationTransaction_allocator_u8::new(*Self::GetAllocator(this));
            let _allocation_tx = rt::guard(&raw mut allocation_tx);
            let mut construction_tx = ConstructionTransaction_allocator_u8::new(*Self::GetAllocator(this));
            let mut move_construction_tx = ConstructionTransaction_allocator_u8::new(*Self::GetAllocator(this));
            let mut move_values =
                IteratorValueAdapter_allocator_u8_b14a::new(move_iterator_u8_ptr::new(storage_view.data));
            let requested_capacity = Self::ComputeCapacity(storage_view.capacity, new_size);
            let new_data = AllocationTransaction_allocator_u8::Allocate(&raw mut allocation_tx, requested_capacity);
            ConstructionTransaction_allocator_u8::Construct_CopyValueAdapter_allocator_u8(
                &raw mut construction_tx,
                new_data.add(insert_index),
                &raw mut values,
                insert_count,
            );
            ConstructionTransaction_allocator_u8::Construct_8cad(
                &raw mut move_construction_tx,
                new_data,
                &raw mut move_values,
                insert_index,
            );
            ConstructElements_allocator_u8_fad2(
                Self::GetAllocator(this),
                new_data.add(insert_end_index),
                &raw mut move_values,
                storage_view.size.wrapping_sub(insert_index),
            );
            ConstructionTransaction_allocator_u8::Commit(&raw mut construction_tx);
            ConstructionTransaction_allocator_u8::Commit(&raw mut move_construction_tx);
            Self::DeallocateIfAllocated(this);
            Self::SetAllocation(this, AllocationTransaction_allocator_u8::Release(&raw mut allocation_tx));
            Self::SetAllocatedSize(this, new_size);
            new_data.add(insert_index)
        } else {
            let move_construction_destination_index: usize = insert_end_index.max(storage_view.size);
            let mut move_construction_tx = ConstructionTransaction_allocator_u8::new(*Self::GetAllocator(this));
            let mut move_construction_values = IteratorValueAdapter_allocator_u8_b14a::new(move_iterator_u8_ptr::new(
                storage_view.data.add(move_construction_destination_index.wrapping_sub(insert_count)),
            ));
            let move_construction = Span_u8::new(
                storage_view.data.add(move_construction_destination_index),
                new_size.wrapping_sub(move_construction_destination_index),
            );
            let move_assignment_values: *mut u8 = storage_view.data.add(insert_index);
            let move_assignment = Span_u8::new(
                storage_view.data.add(insert_end_index),
                move_construction_destination_index.wrapping_sub(insert_end_index),
            );
            let insert_assignment = Span_u8::new(move_assignment_values, move_construction.size());
            let insert_construction = Span_u8::new(
                insert_assignment.data().add(insert_assignment.size()),
                insert_count.wrapping_sub(insert_assignment.size()),
            );
            ConstructionTransaction_allocator_u8::Construct_8cad(
                &raw mut move_construction_tx,
                move_construction.data(),
                &raw mut move_construction_values,
                move_construction.size(),
            );
            move_backward_u8_ptr_u8_ptr(
                move_assignment_values,
                move_assignment_values.add(move_assignment.size()),
                move_assignment.data().add(move_assignment.size()),
            );
            AssignElements_allocator_u8_08f7(insert_assignment.data(), &raw mut values, insert_assignment.size());
            ConstructElements_allocator_u8_1b43(
                Self::GetAllocator(this),
                insert_construction.data(),
                &raw mut values,
                insert_construction.size(),
            );
            ConstructionTransaction_allocator_u8::Commit(&raw mut move_construction_tx);
            Self::AddSize(this, insert_count);
            storage_view.data.add(insert_index)
        }
    }
}
