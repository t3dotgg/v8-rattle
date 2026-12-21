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
use crate::lib::algorithm::move_backward;
use crate::lib::iterator::{distance, move_iterator};
use crate::lib::memory::{allocator, allocator_traits};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector;
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTupleU8, CompressedTupleUsizeU8,
};
use crate::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    Allocation, AllocationTransaction, IteratorValueAdapter, Storage, StorageAllocated, StorageInlined,
};
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn construct_elements(
    allocator: Ptr<allocator<u8>>,
    construct_first: Ptr<u8>,
    values: Ptr<CopyValueAdapter>,
    construct_size: usize,
) {
    for i in 0..construct_size {
        values.construct_next(*allocator, construct_first.add(i));
    }
}

pub unsafe fn assign_elements(assign_first: Ptr<u8>, values: Ptr<CopyValueAdapter>, assign_size: usize) {
    for i in 0..assign_size {
        values.assign_next(assign_first.add(i));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CopyValueAdapter {
    pub ptr: Ptr<u8>,
}

impl CopyValueAdapter {
    #[inline]
    pub unsafe fn new(p: Ptr<u8>) -> Self { Self { ptr: p } }

    #[inline]
    pub unsafe fn construct_next(&self, allocator: allocator<u8>, construct_at: Ptr<u8>) {
        allocator_traits::<allocator<u8>>::construct_with_arg::<_, Ptr<u8>, _, _, 0, 0, false>(
            allocator,
            construct_at,
            *self.ptr,
        );
    }

    #[inline]
    pub unsafe fn assign_next(&self, assign_at: Ptr<u8>) { *assign_at.m() = *self.ptr; }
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
            allocator_data: CompressedTupleU8::new::<Ptr<allocator<u8>>, Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>(
                allocator,
                Ptr::to(&mut Ptr::null()),
            ),
            size: 0,
        }
    }

    #[inline]
    pub unsafe fn get_allocator(&self) -> Ptr<allocator<u8>> { self.allocator_data.get_mut::<u8, 0>() }

    #[inline]
    pub unsafe fn get_data(&self) -> Ptr<Ptr<u8>> { self.allocator_data.get_mut_1() }

    #[inline]
    pub unsafe fn get_size(&self) -> Ptr<usize> { self.size.p() }

    #[inline]
    pub unsafe fn commit(&self) {
        *self.get_data().m() = Ptr::null();
        *self.get_size().m() = 0;
    }
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct StorageDataU8 {
    pub inlined: StorageInlined<u8, 2048>,
}

impl StorageDataU8 {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> Ptr<StorageAllocated<u8, 2048>> {
        Ptr::new(&raw const self.inlined as *mut StorageAllocated<u8, 2048>)
    }
}

impl Storage<u8, 2048, StorageDataU8> {
    // ---------------------------------------------------------------------------
    // Storage Constructors and Destructor
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().metadata = CompressedTupleUsizeU8::new::<allocator<u8>, u32, u32>(
            rt::zeroed!(allocator<u8>),
            /* size and is_allocated */ 0,
        );
    }

    #[inline]
    pub unsafe fn get_allocated_data_mut(&self) -> Ptr<u8> {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        self.data.allocated().allocated_data
    }

    #[inline]
    pub unsafe fn get_allocated_data(&self) -> Ptr<u8> { self.data.allocated().allocated_data }

    /// ABSL_ATTRIBUTE_NO_SANITIZE_CFI is used because the memory pointed to may be
    /// uninitialized, a common pattern in allocate()+construct() APIs.
    /// https://clang.llvm.org/docs/ControlFlowIntegrity.html#bad-cast-checking
    /// NOTE: When this was written, LLVM documentation did not explicitly
    /// mention that casting `char*` and using `reinterpret_cast` qualifies
    /// as a bad cast.
    #[inline]
    pub unsafe fn get_inlined_data_mut(&self) -> Ptr<u8> { self.data.inlined.inlined_data.p().cast() }

    #[inline]
    pub unsafe fn get_inlined_data(&self) -> Ptr<u8> { self.data.inlined.inlined_data.p().cast() }

    #[inline]
    pub unsafe fn get_allocated_capacity(&self) -> usize { self.data.allocated().allocated_capacity }

    #[inline]
    pub unsafe fn set_allocated_size(&self, size: usize) {
        *self.get_size_and_is_allocated_mut().m() = (size << 1) | 1;
    }

    #[inline]
    pub unsafe fn set_allocation(&self, allocation: Allocation<u8>) {
        self.data.allocated().m().allocated_data = allocation.data;
        self.data.allocated().m().allocated_capacity = allocation.capacity;
    }

    /// `OPTIMAL_INLINED_SIZE` is an automatically adjusted inlined capacity of the
    /// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    /// the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const OPTIMAL_INLINED_SIZE: usize = 2048;

    pub unsafe fn insert(&self, pos: Ptr<u8>, mut values: CopyValueAdapter, insert_count: usize) -> Ptr<u8> {
        let storage_view = self.make_storage_view::<{ Self::OPTIMAL_INLINED_SIZE }>();
        let insert_index = distance(storage_view.data, pos) as usize;
        let insert_end_index = insert_index.wrapping_add(insert_count);
        let new_size = storage_view.size.wrapping_add(insert_count);
        if new_size > storage_view.capacity {
            rt::scoped!(
                AllocationTransaction<u8>,
                allocation_tx = AllocationTransaction::new(*self.get_allocator_mut())
            );
            let construction_tx = ConstructionTransaction::new(*self.get_allocator_mut());
            let move_construction_tx = ConstructionTransaction::new(*self.get_allocator_mut());
            let mut move_values = IteratorValueAdapter::<allocator<u8>, move_iterator<Ptr<u8>>>::new(
                move_iterator::new(storage_view.data),
            );
            let requested_capacity = Self::compute_capacity(storage_view.capacity, new_size);
            let new_data = allocation_tx.allocate(requested_capacity);
            construction_tx.construct(new_data.add(insert_index), values.p(), insert_count);
            move_construction_tx.construct(new_data, move_values.p(), insert_index);
            inlined_vector::construct_elements(
                self.get_allocator_mut(),
                new_data.add(insert_end_index),
                move_values.p(),
                storage_view.size.wrapping_sub(insert_index),
            );
            construction_tx.commit();
            move_construction_tx.commit();
            self.deallocate_if_allocated();
            self.set_allocation(allocation_tx.release());
            self.set_allocated_size(new_size);
            new_data.add(insert_index)
        } else {
            let move_construction_destination_index = insert_end_index.max(storage_view.size);
            let move_construction_tx = ConstructionTransaction::new(*self.get_allocator_mut());
            let mut move_construction_values =
                IteratorValueAdapter::<allocator<u8>, move_iterator<Ptr<u8>>>::new(move_iterator::new(
                    storage_view.data.add(move_construction_destination_index.wrapping_sub(insert_count)),
                ));
            let move_construction = Span::with_array(
                storage_view.data.add(move_construction_destination_index),
                new_size.wrapping_sub(move_construction_destination_index),
            );
            let move_assignment_values = storage_view.data.add(insert_index);
            let move_assignment = Span::with_array(
                storage_view.data.add(insert_end_index),
                move_construction_destination_index.wrapping_sub(insert_end_index),
            );
            let insert_assignment = Span::with_array(move_assignment_values, move_construction.size());
            let insert_construction = Span::with_array(
                insert_assignment.data().add(insert_assignment.size()),
                insert_count.wrapping_sub(insert_assignment.size()),
            );
            move_construction_tx.construct(
                move_construction.data(),
                move_construction_values.p(),
                move_construction.size(),
            );
            move_backward(
                move_assignment_values,
                move_assignment_values.add(move_assignment.size()),
                move_assignment.data().add(move_assignment.size()),
            );
            assign_elements(insert_assignment.data(), values.p(), insert_assignment.size());
            construct_elements(
                self.get_allocator_mut(),
                insert_construction.data(),
                values.p(),
                insert_construction.size(),
            );
            move_construction_tx.commit();
            self.add_size(insert_count);
            storage_view.data.add(insert_index)
        }
    }
}
