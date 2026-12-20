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

use crate::lib::absl::types::span::Span;
use crate::lib::algorithm::move_backward_3;
use crate::lib::iterator::{distance, move_iterator};
use crate::lib::memory::{allocator, allocator_traits};
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTupleU8, CompressedTupleUsizeU8,
};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    Allocation, AllocationTransaction, IteratorValueAdapter, MallocAdapter, Storage, StorageAllocated, StorageInlined,
    assign_elements, construct_elements,
};

impl MallocAdapter<allocator<u8>> {
    #[inline]
    pub unsafe fn allocate_u8(allocator: *mut allocator<u8>, requested_capacity: usize) -> Allocation<u8> {
        Allocation::<u8> {
            data: allocator_traits::<allocator<u8>>::allocate_allocator_2(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyValueAdapter {
    pub ptr: *const u8,
}

impl CopyValueAdapter {
    #[inline]
    pub unsafe fn new(p: *const u8) -> Self { Self { ptr: p } }

    #[inline]
    pub unsafe fn construct_next(this: *mut Self, allocator: allocator<u8>, construct_at: *mut u8) {
        allocator_traits::<allocator<u8>>::construct_ref_3::<allocator<u8>, u8>(allocator, construct_at, *(*this).ptr);
    }

    #[inline]
    pub unsafe fn assign_next(this: *mut Self, assign_at: *mut u8) { *assign_at = *(*this).ptr; }
}

impl AllocationTransaction<u8> {
    #[inline]
    pub unsafe fn allocate_u8(this: *mut Self, requested_capacity: usize) -> *mut u8 {
        let result = MallocAdapter::<allocator<u8>>::allocate_u8(Self::get_allocator(this), requested_capacity);
        *Self::get_data(this) = result.data;
        *Self::get_capacity(this) = result.capacity;
        result.data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructionTransaction {
    pub allocator_data: CompressedTupleU8,
    pub size: usize,
}

impl ConstructionTransaction {
    #[inline]
    pub unsafe fn new(allocator: allocator<u8>) -> Self {
        Self {
            allocator_data: CompressedTupleU8::new::<*mut *mut rt::c_void, *mut allocator<u8>, *mut rt::c_void>(
                allocator,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            size: 0,
        }
    }

    #[inline]
    pub unsafe fn get_allocator(this: *mut Self) -> *mut allocator<u8> {
        CompressedTupleU8::get_mut::<u8, 0>(&raw mut (*this).allocator_data)
    }

    #[inline]
    pub unsafe fn get_data(this: *mut Self) -> *mut *mut u8 {
        CompressedTupleU8::get_mut_1(&raw mut (*this).allocator_data)
    }

    #[inline]
    pub unsafe fn get_size(this: *mut Self) -> *mut usize { &raw mut (*this).size }

    #[inline]
    pub unsafe fn commit(this: *mut Self) {
        *Self::get_data(this) = std::ptr::null_mut::<u8>();
        *Self::get_size(this) = 0;
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct StorageDataU8 {
    pub inlined: StorageInlined<u8, 2048>,
}

impl StorageDataU8 {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> *mut StorageAllocated<u8, 2048> {
        &raw const self.inlined as *mut StorageAllocated<u8, 2048>
    }
}

impl Storage<u8, 2048, StorageDataU8> {
    // ---------------------------------------------------------------------------
    // Storage Constructors and Destructor
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).metadata = CompressedTupleUsizeU8::new::<u32, allocator<u8>, u32>(
            rt::zeroed!(allocator<u8>),
            /* size and is_allocated */ 0,
        );
    }

    #[inline]
    pub unsafe fn get_allocated_data_mut(this: *mut Self) -> *mut u8 {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        (*(*this).data.allocated()).allocated_data
    }

    #[inline]
    pub unsafe fn get_allocated_data(this: *const Self) -> *const u8 { (*(*this).data.allocated()).allocated_data }

    /// ABSL_ATTRIBUTE_NO_SANITIZE_CFI is used because the memory pointed to may be
    /// uninitialized, a common pattern in allocate()+construct() APIs.
    /// https://clang.llvm.org/docs/ControlFlowIntegrity.html#bad-cast-checking
    /// NOTE: When this was written, LLVM documentation did not explicitly
    /// mention that casting `char*` and using `reinterpret_cast` qualifies
    /// as a bad cast.
    #[inline]
    pub unsafe fn get_inlined_data_mut(this: *mut Self) -> *mut u8 {
        &raw mut (*this).data.inlined.inlined_data as *mut u8
    }

    #[inline]
    pub unsafe fn get_inlined_data(this: *const Self) -> *const u8 {
        &raw const (*this).data.inlined.inlined_data as *const u8
    }

    #[inline]
    pub unsafe fn get_allocated_capacity(this: *const Self) -> usize { (*(*this).data.allocated()).allocated_capacity }

    #[inline]
    pub unsafe fn set_allocated_size(this: *mut Self, size: usize) {
        *Self::get_size_and_is_allocated_mut(this) = (size << 1) | 1;
    }

    #[inline]
    pub unsafe fn set_allocation(this: *mut Self, allocation: Allocation<u8>) {
        (*(*this).data.allocated()).allocated_data = allocation.data;
        (*(*this).data.allocated()).allocated_capacity = allocation.capacity;
    }

    /// `OPTIMAL_INLINED_SIZE` is an automatically adjusted inlined capacity of the
    /// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    /// the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const OPTIMAL_INLINED_SIZE: usize = 2048;

    pub unsafe fn insert(
        this: *mut Self,
        pos: *const u8,
        mut values: CopyValueAdapter,
        insert_count: usize,
    ) -> *mut u8 {
        let storage_view = Self::make_storage_view::<{ Self::OPTIMAL_INLINED_SIZE }>(this);
        let insert_index = distance::<*const u8>(storage_view.data, pos) as usize;
        let insert_end_index = insert_index.wrapping_add(insert_count);
        let new_size = storage_view.size.wrapping_add(insert_count);
        if new_size > storage_view.capacity {
            rt::scoped!(
                AllocationTransaction<u8>,
                allocation_tx = AllocationTransaction::<u8>::new(*Self::get_allocator_mut(this))
            );
            let mut construction_tx = ConstructionTransaction::new(*Self::get_allocator_mut(this));
            let mut move_construction_tx = ConstructionTransaction::new(*Self::get_allocator_mut(this));
            let mut move_values =
                IteratorValueAdapter::<allocator<u8>, move_iterator<*mut u8>>::new(move_iterator::<*mut u8>::new(
                    storage_view.data,
                ));
            let requested_capacity = Self::compute_capacity(storage_view.capacity, new_size);
            let new_data = AllocationTransaction::<u8>::allocate_u8(&raw mut allocation_tx, requested_capacity);
            ConstructionTransaction::construct::<CopyValueAdapter>(
                &raw mut construction_tx,
                new_data.add(insert_index),
                &raw mut values,
                insert_count,
            );
            ConstructionTransaction::construct::<IteratorValueAdapter<allocator<u8>, move_iterator<*mut u8>>>(
                &raw mut move_construction_tx,
                new_data,
                &raw mut move_values,
                insert_index,
            );
            construct_elements::<u8, IteratorValueAdapter<allocator<u8>, move_iterator<*mut u8>>>(
                Self::get_allocator_mut(this),
                new_data.add(insert_end_index),
                &raw mut move_values,
                storage_view.size.wrapping_sub(insert_index),
            );
            ConstructionTransaction::commit(&raw mut construction_tx);
            ConstructionTransaction::commit(&raw mut move_construction_tx);
            Self::deallocate_if_allocated(this);
            Self::set_allocation(this, AllocationTransaction::<u8>::release(&raw mut allocation_tx));
            Self::set_allocated_size(this, new_size);
            new_data.add(insert_index)
        } else {
            let move_construction_destination_index = insert_end_index.max(storage_view.size);
            let mut move_construction_tx = ConstructionTransaction::new(*Self::get_allocator_mut(this));
            let mut move_construction_values =
                IteratorValueAdapter::<allocator<u8>, move_iterator<*mut u8>>::new(move_iterator::<*mut u8>::new(
                    storage_view.data.add(move_construction_destination_index.wrapping_sub(insert_count)),
                ));
            let move_construction = Span::<u8, *mut u8>::with_array(
                storage_view.data.add(move_construction_destination_index),
                new_size.wrapping_sub(move_construction_destination_index),
            );
            let move_assignment_values = storage_view.data.add(insert_index);
            let move_assignment = Span::<u8, *mut u8>::with_array(
                storage_view.data.add(insert_end_index),
                move_construction_destination_index.wrapping_sub(insert_end_index),
            );
            let insert_assignment = Span::<u8, *mut u8>::with_array(move_assignment_values, move_construction.size());
            let insert_construction = Span::<u8, *mut u8>::with_array(
                insert_assignment.data().add(insert_assignment.size()),
                insert_count.wrapping_sub(insert_assignment.size()),
            );
            ConstructionTransaction::construct::<IteratorValueAdapter<allocator<u8>, move_iterator<*mut u8>>>(
                &raw mut move_construction_tx,
                move_construction.data(),
                &raw mut move_construction_values,
                move_construction.size(),
            );
            move_backward_3::<u8>(
                move_assignment_values,
                move_assignment_values.add(move_assignment.size()),
                move_assignment.data().add(move_assignment.size()),
            );
            assign_elements::<u8, CopyValueAdapter>(
                insert_assignment.data(),
                &raw mut values,
                insert_assignment.size(),
            );
            construct_elements::<u8, CopyValueAdapter>(
                Self::get_allocator_mut(this),
                insert_construction.data(),
                &raw mut values,
                insert_construction.size(),
            );
            ConstructionTransaction::commit(&raw mut move_construction_tx);
            Self::add_size(this, insert_count);
            storage_view.data.add(insert_index)
        }
    }
}
