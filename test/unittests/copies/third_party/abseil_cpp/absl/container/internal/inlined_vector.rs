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

use crate::lib::__algorithm::move_backward::__Cr_move_backward_T_T_T_128_cd9cb;
use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTuple_allocator_u8_u8_ptr, CompressedTuple_allocator_u8_usize,
};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    Allocation, AllocationTransaction, IteratorValueAdapter_allocator_u8_b14a, MallocAdapter, StorageView,
    Storage_Allocated, Storage_Inlined, Storage_u8_2048_allocator_u8,
    inlined_vector_internal_ConstructElements_T_T_T_usize_130_9b091,
};

impl MallocAdapter<allocator<u8>> {
    #[inline]
    pub unsafe fn Allocate_allocator_u8_ref(
        allocator: *mut allocator<u8>,
        requested_capacity: usize,
    ) -> Allocation<u8> {
        Allocation::<u8> {
            data: allocator_traits::<allocator<u8>>::__Cr_allocate_T_usize_80731(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }
}

pub unsafe fn ConstructElements_allocator_u8_1b43(
    allocator: *mut allocator<u8>,
    construct_first: *mut u8,
    values: *mut CopyValueAdapter_allocator_u8,
    construct_size: usize,
) {
    for i in 0..construct_size {
        CopyValueAdapter_allocator_u8::ConstructNext(values, *allocator, construct_first.add(i));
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
pub struct CopyValueAdapter_allocator_u8 {
    pub ptr_: *const u8,
}

impl CopyValueAdapter_allocator_u8 {
    #[inline]
    pub unsafe fn new(p: *const u8) -> Self { Self { ptr_: p } }

    #[inline]
    pub unsafe fn ConstructNext(this: *mut Self, allocator: allocator<u8>, construct_at: *mut u8) {
        allocator_traits::<allocator<u8>>::__Cr_construct_T_T_T_361_17111::<allocator<u8>, u8>(
            allocator,
            construct_at,
            *(*this).ptr_,
        );
    }

    #[inline]
    pub unsafe fn AssignNext(this: *mut Self, assign_at: *mut u8) { *assign_at = *(*this).ptr_; }
}

impl AllocationTransaction<u8> {
    #[inline]
    pub unsafe fn inlined_vector_internal_Allocate_usize_1480d(this: *mut Self, requested_capacity: usize) -> *mut u8 {
        let result =
            MallocAdapter::<allocator<u8>>::Allocate_allocator_u8_ref(Self::GetAllocator(this), requested_capacity);
        *Self::GetData(this) = result.data;
        *Self::GetCapacity(this) = result.capacity;
        result.data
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
    pub unsafe fn new(allocator: allocator<u8>) -> Self {
        Self {
            allocator_data_: CompressedTuple_allocator_u8_u8_ptr::new_mutrtcvoid_ref(
                allocator,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            size_: 0,
        }
    }

    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator<u8> {
        CompressedTuple_allocator_u8_u8_ptr::container_internal_get_242_a6bd5::<u8, 0>(&raw mut (*this).allocator_data_)
    }

    #[inline]
    pub unsafe fn GetData(this: *mut Self) -> *mut *mut u8 {
        CompressedTuple_allocator_u8_u8_ptr::container_internal_get_242_be4b9(&raw mut (*this).allocator_data_)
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
        inlined_vector_internal_ConstructElements_T_T_T_usize_130_9b091::<u8>(
            Self::GetAllocator(this),
            data,
            values,
            size,
        );
        *Self::GetData(this) = data;
        *Self::GetSize(this) = size;
    }

    #[inline]
    pub unsafe fn Commit(this: *mut Self) {
        *Self::GetData(this) = std::ptr::null_mut::<u8>();
        *Self::GetSize(this) = 0;
    }
}

impl Storage_u8_2048_allocator_u8 {
    // ---------------------------------------------------------------------------
    // Storage Constructors and Destructor
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).metadata_ =
            CompressedTuple_allocator_u8_usize::new(rt::zeroed!(allocator<u8>), /* size and is_allocated */ 0);
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_dtor_c9d83(this: *mut Self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::GetSizeAndIsAllocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::inlined_vector_internal_DeallocateIfAllocated_7500c(this);
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedData_d7f68(this: *mut Self) -> *mut u8 {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        (*(*this).data_.allocated()).allocated_data
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedData_const_7798c(this: *const Self) -> *const u8 {
        (*(*this).data_.allocated()).allocated_data
    }

    /// ABSL_ATTRIBUTE_NO_SANITIZE_CFI is used because the memory pointed to may be
    /// uninitialized, a common pattern in allocate()+construct() APIs.
    /// https://clang.llvm.org/docs/ControlFlowIntegrity.html#bad-cast-checking
    /// NOTE: When this was written, LLVM documentation did not explicitly
    /// mention that casting `char*` and using `reinterpret_cast` qualifies
    /// as a bad cast.
    #[inline]
    pub unsafe fn inlined_vector_internal_GetInlinedData_65ff0(this: *mut Self) -> *mut u8 {
        &raw mut (*this).data_.inlined.inlined_data as *mut u8
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetInlinedData_const_85d83(this: *const Self) -> *const u8 {
        &raw const (*this).data_.inlined.inlined_data as *const u8
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedCapacity_const_e8bf2(this: *const Self) -> usize {
        (*(*this).data_.allocated()).allocated_capacity
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_MakeStorageView_db24e(this: *mut Self) -> StorageView<u8> {
        if Self::GetIsAllocated(this) {
            StorageView::<u8> {
                data: Self::inlined_vector_internal_GetAllocatedData_d7f68(this),
                size: Self::GetSize(this),
                capacity: Self::inlined_vector_internal_GetAllocatedCapacity_const_e8bf2(this),
            }
        } else {
            StorageView::<u8> {
                data: Self::inlined_vector_internal_GetInlinedData_65ff0(this),
                size: Self::GetSize(this),
                capacity: Self::GetInlinedCapacity::<{ Self::inlined_vector_internal_kOptimalInlinedSize_df5d9 }>(this),
            }
        }
    }

    #[inline]
    pub unsafe fn SetAllocatedSize(this: *mut Self, size: usize) {
        *Self::GetSizeAndIsAllocated(this) = (size << 1) | 1;
    }

    #[inline]
    pub unsafe fn SetAllocation_Allocation_allocator_u8(this: *mut Self, allocation: Allocation<u8>) {
        (*(*this).data_.allocated()).allocated_data = allocation.data;
        (*(*this).data_.allocated()).allocated_capacity = allocation.capacity;
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_DeallocateIfAllocated_7500c(this: *mut Self) {
        if Self::GetIsAllocated(this) {
            MallocAdapter::<allocator<u8>>::Deallocate(
                Self::GetAllocator(this),
                Self::inlined_vector_internal_GetAllocatedData_d7f68(this),
                Self::inlined_vector_internal_GetAllocatedCapacity_const_e8bf2(this),
            );
        }
    }

    /// `kOptimalInlinedSize` is an automatically adjusted inlined capacity of the
    /// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    /// the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const inlined_vector_internal_kOptimalInlinedSize_df5d9: usize = 2048;

    pub unsafe fn Insert_CopyValueAdapter_allocator_u8(
        this: *mut Self,
        pos: *const u8,
        mut values: CopyValueAdapter_allocator_u8,
        insert_count: usize,
    ) -> *mut u8 {
        let storage_view = Self::inlined_vector_internal_MakeStorageView_db24e(this);
        let insert_index = __Cr_distance_T_T_73_8171f::<u8>(storage_view.data, pos) as usize;
        let insert_end_index = insert_index.wrapping_add(insert_count);
        let new_size = storage_view.size.wrapping_add(insert_count);
        if new_size > storage_view.capacity {
            let mut allocation_tx = AllocationTransaction::<u8>::new(*Self::GetAllocator(this));
            let _allocation_tx = rt::guard(&raw mut allocation_tx);
            let mut construction_tx = ConstructionTransaction_allocator_u8::new(*Self::GetAllocator(this));
            let mut move_construction_tx = ConstructionTransaction_allocator_u8::new(*Self::GetAllocator(this));
            let mut move_values =
                IteratorValueAdapter_allocator_u8_b14a::new(move_iterator::<*mut u8>::new(storage_view.data));
            let requested_capacity = Self::ComputeCapacity(storage_view.capacity, new_size);
            let new_data = AllocationTransaction::<u8>::inlined_vector_internal_Allocate_usize_1480d(
                &raw mut allocation_tx,
                requested_capacity,
            );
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
            inlined_vector_internal_ConstructElements_T_T_T_usize_130_9b091::<u8>(
                Self::GetAllocator(this),
                new_data.add(insert_end_index),
                &raw mut move_values,
                storage_view.size.wrapping_sub(insert_index),
            );
            ConstructionTransaction_allocator_u8::Commit(&raw mut construction_tx);
            ConstructionTransaction_allocator_u8::Commit(&raw mut move_construction_tx);
            Self::inlined_vector_internal_DeallocateIfAllocated_7500c(this);
            Self::SetAllocation_Allocation_allocator_u8(
                this,
                AllocationTransaction::<u8>::Release(&raw mut allocation_tx),
            );
            Self::SetAllocatedSize(this, new_size);
            new_data.add(insert_index)
        } else {
            let move_construction_destination_index = insert_end_index.max(storage_view.size);
            let mut move_construction_tx = ConstructionTransaction_allocator_u8::new(*Self::GetAllocator(this));
            let mut move_construction_values =
                IteratorValueAdapter_allocator_u8_b14a::new(move_iterator::<*mut u8>::new(
                    storage_view.data.add(move_construction_destination_index.wrapping_sub(insert_count)),
                ));
            let move_construction = Span::<u8, *mut u8>::new_T_usize(
                storage_view.data.add(move_construction_destination_index),
                new_size.wrapping_sub(move_construction_destination_index),
            );
            let move_assignment_values = storage_view.data.add(insert_index);
            let move_assignment = Span::<u8, *mut u8>::new_T_usize(
                storage_view.data.add(insert_end_index),
                move_construction_destination_index.wrapping_sub(insert_end_index),
            );
            let insert_assignment = Span::<u8, *mut u8>::new_T_usize(move_assignment_values, move_construction.size());
            let insert_construction = Span::<u8, *mut u8>::new_T_usize(
                insert_assignment.data().add(insert_assignment.size()),
                insert_count.wrapping_sub(insert_assignment.size()),
            );
            ConstructionTransaction_allocator_u8::Construct_8cad(
                &raw mut move_construction_tx,
                move_construction.data(),
                &raw mut move_construction_values,
                move_construction.size(),
            );
            __Cr_move_backward_T_T_T_128_cd9cb(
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

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Storage_u8_2048_allocator_u8_Data {
    pub inlined: Storage_Inlined<u8, 2048>,
}

impl Storage_u8_2048_allocator_u8_Data {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> *mut Storage_Allocated<u8, 2048> {
        &raw const self.inlined as *mut Storage_Allocated<u8, 2048>
    }
}
