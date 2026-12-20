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

use crate::copies::lib::__iterator::distance::distance_const_Payload_ptr;
use crate::copies::lib::third_party::abseil_cpp::absl::base::internal::hardening::HardeningAssertLE_usize_usize;
use crate::lib::__iterator::move_iterator::{move_iterator_Payload_ptr, move_iterator_SourceLocation_ptr};
use crate::lib::__memory::allocator::{allocator_Payload, allocator_SourceLocation};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_Payload, allocator_traits_allocator_SourceLocation,
};
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span_SourceLocation;
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::{
    CompressedTuple_a027, CompressedTuple_allocator_Payload_Payload_ptr, CompressedTuple_allocator_Payload_usize,
    CompressedTuple_allocator_SourceLocation_usize,
};
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroyAdapter_allocator_Payload_0 {
    pub _empty: u8,
}

impl DestroyAdapter_allocator_Payload_0 {
    #[inline]
    pub unsafe fn DestroyElements(allocator: *mut allocator_Payload, destroy_first: *mut Payload, destroy_size: usize) {
        let mut i = destroy_size;
        while i != 0 {
            i = i.wrapping_sub(1);
            allocator_traits_allocator_Payload::destroy_Payload_0(*allocator, destroy_first.add(i));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocation_allocator_SourceLocation {
    pub data: *mut SourceLocation,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocation_allocator_Payload {
    pub data: *mut Payload,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MallocAdapter_allocator_SourceLocation_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MallocAdapter_allocator_Payload_0 {
    pub _empty: u8,
}

impl MallocAdapter_allocator_SourceLocation_0 {
    #[inline]
    pub unsafe fn Allocate(
        allocator: *mut allocator_SourceLocation,
        requested_capacity: usize,
    ) -> Allocation_allocator_SourceLocation {
        Allocation_allocator_SourceLocation {
            data: allocator_traits_allocator_SourceLocation::allocate(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }
}

impl MallocAdapter_allocator_Payload_0 {
    #[inline]
    pub unsafe fn Allocate(
        allocator: *mut allocator_Payload,
        requested_capacity: usize,
    ) -> Allocation_allocator_Payload {
        Allocation_allocator_Payload {
            data: allocator_traits_allocator_Payload::allocate(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }
}

impl MallocAdapter_allocator_SourceLocation_0 {
    #[inline]
    pub unsafe fn Deallocate(allocator: *mut allocator_SourceLocation, pointer: *mut SourceLocation, capacity: usize) {
        allocator_traits_allocator_SourceLocation::deallocate(allocator, pointer, capacity);
    }
}

impl MallocAdapter_allocator_Payload_0 {
    #[inline]
    pub unsafe fn Deallocate(allocator: *mut allocator_Payload, pointer: *mut Payload, capacity: usize) {
        allocator_traits_allocator_Payload::deallocate(allocator, pointer, capacity);
    }
}

pub unsafe fn ConstructElements_23e3(
    allocator: *mut allocator_SourceLocation,
    construct_first: *mut SourceLocation,
    values: *mut IteratorValueAdapter_290d,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_290d::ConstructNext(values, *allocator, construct_first.add(i));
    }
}

pub unsafe fn ConstructElements_7af5(
    allocator: *mut allocator_SourceLocation,
    construct_first: *mut SourceLocation,
    values: *mut IteratorValueAdapter_88a2,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_88a2::ConstructNext(values, *allocator, construct_first.add(i));
    }
}

pub unsafe fn ConstructElements_2b57(
    allocator: *mut allocator_Payload,
    construct_first: *mut Payload,
    values: *mut IteratorValueAdapter_b89a,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_b89a::ConstructNext(values, *allocator, construct_first.add(i));
    }
}

pub unsafe fn ConstructElements_08d4(
    allocator: *mut allocator_Payload,
    construct_first: *mut Payload,
    values: *mut IteratorValueAdapter_edbd,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_edbd::ConstructNext(values, *allocator, construct_first.add(i));
    }
}

pub unsafe fn AssignElements_43eb(
    assign_first: *mut SourceLocation,
    values: *mut IteratorValueAdapter_290d,
    assign_size: usize,
) {
    for i in 0..assign_size {
        IteratorValueAdapter_290d::AssignNext(values, assign_first.add(i));
    }
}

pub unsafe fn AssignElements_b079(
    assign_first: *mut Payload,
    values: *mut IteratorValueAdapter_edbd,
    assign_size: usize,
) {
    for i in 0..assign_size {
        IteratorValueAdapter_edbd::AssignNext(values, assign_first.add(i));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageView_allocator_SourceLocation {
    pub data: *mut SourceLocation,
    pub size: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageView_allocator_Payload {
    pub data: *mut Payload,
    pub size: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter_290d {
    pub it_: *const SourceLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter_88a2 {
    pub it_: move_iterator_SourceLocation_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter_b89a {
    pub it_: *const Payload,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter_edbd {
    pub it_: move_iterator_Payload_ptr,
}

impl IteratorValueAdapter_290d {
    #[inline]
    pub unsafe fn new(it: *const SourceLocation) -> Self { Self { it_: it } }
}

impl IteratorValueAdapter_88a2 {
    #[inline]
    pub unsafe fn new(it: move_iterator_SourceLocation_ptr) -> Self { Self { it_: it } }
}

impl IteratorValueAdapter_b89a {
    #[inline]
    pub unsafe fn new(it: *const Payload) -> Self { Self { it_: it } }
}

impl IteratorValueAdapter_edbd {
    #[inline]
    pub unsafe fn new(it: move_iterator_Payload_ptr) -> Self { Self { it_: it } }
}

impl IteratorValueAdapter_290d {
    #[inline]
    pub unsafe fn ConstructNext(
        this: *mut Self,
        allocator: allocator_SourceLocation,
        construct_at: *mut SourceLocation,
    ) {
        allocator_traits_allocator_SourceLocation::construct_SourceLocation_e927(allocator, construct_at, *(*this).it_);
        (*this).it_ = (*this).it_.add(1);
    }
}

impl IteratorValueAdapter_88a2 {
    #[inline]
    pub unsafe fn ConstructNext(
        this: *mut Self,
        allocator: allocator_SourceLocation,
        construct_at: *mut SourceLocation,
    ) {
        allocator_traits_allocator_SourceLocation::construct_SourceLocation_SourceLocation_0(
            allocator,
            construct_at,
            *move_iterator_SourceLocation_ptr::op_deref(&raw const (*this).it_),
        );
        move_iterator_SourceLocation_ptr::op_inc(&raw mut (*this).it_);
    }
}

impl IteratorValueAdapter_b89a {
    #[inline]
    pub unsafe fn ConstructNext(this: *mut Self, allocator: allocator_Payload, construct_at: *mut Payload) {
        allocator_traits_allocator_Payload::construct_Payload_Payload_ref_0(allocator, construct_at, (*this).it_);
        (*this).it_ = (*this).it_.add(1);
    }
}

impl IteratorValueAdapter_edbd {
    #[inline]
    pub unsafe fn ConstructNext(this: *mut Self, allocator: allocator_Payload, construct_at: *mut Payload) {
        allocator_traits_allocator_Payload::construct_Payload_Payload_0(
            allocator,
            construct_at,
            move_iterator_Payload_ptr::op_deref(&raw const (*this).it_),
        );
        move_iterator_Payload_ptr::op_inc(&raw mut (*this).it_);
    }
}

impl IteratorValueAdapter_290d {
    #[inline]
    pub unsafe fn AssignNext(this: *mut Self, assign_at: *mut SourceLocation) {
        *assign_at = *(*this).it_;
        (*this).it_ = (*this).it_.add(1);
    }
}

impl IteratorValueAdapter_edbd {
    #[inline]
    pub unsafe fn AssignNext(this: *mut Self, assign_at: *mut Payload) {
        Payload::op_assign(assign_at, move_iterator_Payload_ptr::op_deref(&raw const (*this).it_));
        move_iterator_Payload_ptr::op_inc(&raw mut (*this).it_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTransaction_allocator_SourceLocation {
    pub allocator_data_: CompressedTuple_a027,
    pub capacity_: usize,
}

impl rt::Destroy for AllocationTransaction_allocator_SourceLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationTransaction_allocator_SourceLocation) {
        AllocationTransaction_allocator_SourceLocation::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTransaction_allocator_Payload {
    pub allocator_data_: CompressedTuple_allocator_Payload_Payload_ptr,
    pub capacity_: usize,
}

impl rt::Destroy for AllocationTransaction_allocator_Payload {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationTransaction_allocator_Payload) {
        AllocationTransaction_allocator_Payload::dtor(this)
    }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn new(allocator: allocator_SourceLocation) -> Self {
        Self {
            allocator_data_: CompressedTuple_a027::new_8fe6(allocator, &mut std::ptr::null_mut::<rt::c_void>()),
            capacity_: 0,
        }
    }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn new(allocator: allocator_Payload) -> Self {
        Self {
            allocator_data_: CompressedTuple_allocator_Payload_Payload_ptr::new_9ebc(
                allocator,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            capacity_: 0,
        }
    }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::DidAllocate(this) {
            MallocAdapter_allocator_SourceLocation_0::Deallocate(
                Self::GetAllocator(this),
                *Self::GetData(this),
                *Self::GetCapacity(this),
            );
        }
    }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::DidAllocate(this) {
            MallocAdapter_allocator_Payload_0::Deallocate(
                Self::GetAllocator(this),
                *Self::GetData(this),
                *Self::GetCapacity(this),
            );
        }
    }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_SourceLocation {
        CompressedTuple_a027::get_0(&raw mut (*this).allocator_data_)
    }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_Payload {
        CompressedTuple_allocator_Payload_Payload_ptr::get_0(&raw mut (*this).allocator_data_)
    }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn GetData(this: *mut Self) -> *mut *mut SourceLocation {
        CompressedTuple_a027::get_1(&raw mut (*this).allocator_data_)
    }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn GetData(this: *mut Self) -> *mut *mut Payload {
        CompressedTuple_allocator_Payload_Payload_ptr::get_1(&raw mut (*this).allocator_data_)
    }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn GetCapacity(this: *mut Self) -> *mut usize { &raw mut (*this).capacity_ }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn GetCapacity(this: *mut Self) -> *mut usize { &raw mut (*this).capacity_ }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn DidAllocate(this: *mut Self) -> bool { !(*Self::GetData(this)).is_null() }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn DidAllocate(this: *mut Self) -> bool { !(*Self::GetData(this)).is_null() }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn Allocate(this: *mut Self, requested_capacity: usize) -> *mut SourceLocation {
        let result = MallocAdapter_allocator_SourceLocation_0::Allocate(Self::GetAllocator(this), requested_capacity);
        *Self::GetData(this) = result.data;
        *Self::GetCapacity(this) = result.capacity;
        result.data
    }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn Allocate(this: *mut Self, requested_capacity: usize) -> *mut Payload {
        let result = MallocAdapter_allocator_Payload_0::Allocate(Self::GetAllocator(this), requested_capacity);
        *Self::GetData(this) = result.data;
        *Self::GetCapacity(this) = result.capacity;
        result.data
    }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> Allocation_allocator_SourceLocation {
        let result =
            Allocation_allocator_SourceLocation { data: *Self::GetData(this), capacity: *Self::GetCapacity(this) };
        Self::Reset(this);
        result
    }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> Allocation_allocator_Payload {
        let result = Allocation_allocator_Payload { data: *Self::GetData(this), capacity: *Self::GetCapacity(this) };
        Self::Reset(this);
        result
    }
}

impl AllocationTransaction_allocator_SourceLocation {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        *Self::GetData(this) = std::ptr::null_mut::<SourceLocation>();
        *Self::GetCapacity(this) = 0;
    }
}

impl AllocationTransaction_allocator_Payload {
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        *Self::GetData(this) = std::ptr::null_mut::<Payload>();
        *Self::GetCapacity(this) = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_SourceLocation_1_5f41 {
    pub metadata_: CompressedTuple_allocator_SourceLocation_usize,
    pub data_: Storage_SourceLocation_1_5f41_Data,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_Payload_1_allocator_Payload {
    pub metadata_: CompressedTuple_allocator_Payload_usize,
    pub data_: Storage_Payload_1_allocator_Payload_Data,
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn NextCapacity(current_capacity: usize) -> usize { current_capacity.wrapping_mul(2) }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn NextCapacity(current_capacity: usize) -> usize { current_capacity.wrapping_mul(2) }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn ComputeCapacity(current_capacity: usize, requested_capacity: usize) -> usize {
        Self::NextCapacity(current_capacity).max(requested_capacity)
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn ComputeCapacity(current_capacity: usize, requested_capacity: usize) -> usize {
        Self::NextCapacity(current_capacity).max(requested_capacity)
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            metadata_: CompressedTuple_allocator_SourceLocation_usize::new_allocator_SourceLocation_u32_1(
                rt::zeroed!(allocator_SourceLocation),
                0,
            ),
            data_: rt::room!(Storage_SourceLocation_1_5f41_Data),
        }
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            metadata_: CompressedTuple_allocator_Payload_usize::new_allocator_Payload_u32_1(
                rt::zeroed!(allocator_Payload),
                0,
            ),
            data_: rt::room!(Storage_Payload_1_allocator_Payload_Data),
        }
    }

    #[inline]
    pub unsafe fn new_allocator_Payload_ref(allocator: allocator_Payload) -> Self {
        Self {
            metadata_: CompressedTuple_allocator_Payload_usize::new_allocator_Payload_ref_u32_1(allocator, 0),
            data_: rt::room!(Storage_Payload_1_allocator_Payload_Data),
        }
    }
}

impl Storage_SourceLocation_1_5f41 {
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
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::GetSizeAndIsAllocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::DestroyContents(this);
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetSizeAndIsAllocated(this: *mut Self) -> *mut usize {
        CompressedTuple_allocator_SourceLocation_usize::get_1(&raw mut (*this).metadata_)
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetSizeAndIsAllocated(this: *mut Self) -> *mut usize {
        CompressedTuple_allocator_Payload_usize::get_1(&raw mut (*this).metadata_)
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetSizeAndIsAllocated_const(this: *const Self) -> *const usize {
        CompressedTuple_allocator_SourceLocation_usize::get_1_const(&raw const (*this).metadata_)
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetSizeAndIsAllocated_const(this: *const Self) -> *const usize {
        CompressedTuple_allocator_Payload_usize::get_1_const(&raw const (*this).metadata_)
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize { *Self::GetSizeAndIsAllocated_const(this) >> 1 }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize { *Self::GetSizeAndIsAllocated_const(this) >> 1 }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetIsAllocated(this: *const Self) -> bool { (*Self::GetSizeAndIsAllocated_const(this) & 1) != 0 }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetIsAllocated(this: *const Self) -> bool { (*Self::GetSizeAndIsAllocated_const(this) & 1) != 0 }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetAllocatedData(this: *mut Self) -> *mut SourceLocation { (*this).data_.allocated.allocated_data }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetAllocatedData(this: *mut Self) -> *mut Payload { (*(*this).data_.allocated()).allocated_data }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetAllocatedData_const(this: *const Self) -> *const SourceLocation {
        (*this).data_.allocated.allocated_data
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetAllocatedData_const(this: *const Self) -> *const Payload {
        (*(*this).data_.allocated()).allocated_data
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetInlinedData(this: *mut Self) -> *mut SourceLocation {
        &raw mut (*(*this).data_.inlined()).inlined_data as *mut SourceLocation
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetInlinedData(this: *mut Self) -> *mut Payload {
        &raw mut (*this).data_.inlined.inlined_data as *mut Payload
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetInlinedData_const(this: *const Self) -> *const SourceLocation {
        &raw const (*(*this).data_.inlined()).inlined_data as *const SourceLocation
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetInlinedData_const(this: *const Self) -> *const Payload {
        &raw const (*this).data_.inlined.inlined_data as *const Payload
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetAllocatedCapacity(this: *const Self) -> usize { (*this).data_.allocated.allocated_capacity }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetAllocatedCapacity(this: *const Self) -> usize { (*(*this).data_.allocated()).allocated_capacity }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetInlinedCapacity(this: *const Self) -> usize { Self::kOptimalInlinedSize }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetInlinedCapacity(this: *const Self) -> usize { Self::kOptimalInlinedSize }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn MakeStorageView(this: *mut Self) -> StorageView_allocator_SourceLocation {
        if Self::GetIsAllocated(this) {
            StorageView_allocator_SourceLocation {
                data: Self::GetAllocatedData(this),
                size: Self::GetSize(this),
                capacity: Self::GetAllocatedCapacity(this),
            }
        } else {
            StorageView_allocator_SourceLocation {
                data: Self::GetInlinedData(this),
                size: Self::GetSize(this),
                capacity: Self::GetInlinedCapacity(this),
            }
        }
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn MakeStorageView(this: *mut Self) -> StorageView_allocator_Payload {
        if Self::GetIsAllocated(this) {
            StorageView_allocator_Payload {
                data: Self::GetAllocatedData(this),
                size: Self::GetSize(this),
                capacity: Self::GetAllocatedCapacity(this),
            }
        } else {
            StorageView_allocator_Payload {
                data: Self::GetInlinedData(this),
                size: Self::GetSize(this),
                capacity: Self::GetInlinedCapacity(this),
            }
        }
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_SourceLocation {
        CompressedTuple_allocator_SourceLocation_usize::get_0(&raw mut (*this).metadata_)
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator_Payload {
        CompressedTuple_allocator_Payload_usize::get_0(&raw mut (*this).metadata_)
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn GetAllocator_const(this: *const Self) -> *const allocator_SourceLocation {
        CompressedTuple_allocator_SourceLocation_usize::get_0_const(&raw const (*this).metadata_)
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn GetAllocator_const(this: *const Self) -> *const allocator_Payload {
        CompressedTuple_allocator_Payload_usize::get_0_const(&raw const (*this).metadata_)
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn SetIsAllocated(this: *mut Self) { *Self::GetSizeAndIsAllocated(this) |= 1; }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn SetIsAllocated(this: *mut Self) { *Self::GetSizeAndIsAllocated(this) |= 1; }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn SetSize(this: *mut Self, size: usize) {
        *Self::GetSizeAndIsAllocated(this) = (size << 1) | Self::GetIsAllocated(this) as usize;
    }

    #[inline]
    pub unsafe fn AddSize(this: *mut Self, count: usize) {
        let p_1 = Self::GetSizeAndIsAllocated(this);
        *p_1 = (*p_1).wrapping_add(count << 1);
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn AddSize(this: *mut Self, count: usize) {
        let p_1 = Self::GetSizeAndIsAllocated(this);
        *p_1 = (*p_1).wrapping_add(count << 1);
    }

    #[inline]
    pub unsafe fn SubtractSize(this: *mut Self, count: usize) {
        HardeningAssertLE_usize_usize(count, Self::GetSize(this));
        let p_1 = Self::GetSizeAndIsAllocated(this);
        *p_1 = (*p_1).wrapping_sub(count << 1);
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn SetAllocation(this: *mut Self, allocation: Allocation_allocator_SourceLocation) {
        (*this).data_.allocated.allocated_data = allocation.data;
        (*this).data_.allocated.allocated_capacity = allocation.capacity;
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn SetAllocation(this: *mut Self, allocation: Allocation_allocator_Payload) {
        (*(*this).data_.allocated()).allocated_data = allocation.data;
        (*(*this).data_.allocated()).allocated_capacity = allocation.capacity;
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn DeallocateIfAllocated(this: *mut Self) {
        if Self::GetIsAllocated(this) {
            MallocAdapter_allocator_SourceLocation_0::Deallocate(
                Self::GetAllocator(this),
                Self::GetAllocatedData(this),
                Self::GetAllocatedCapacity(this),
            );
        }
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn DeallocateIfAllocated(this: *mut Self) {
        if Self::GetIsAllocated(this) {
            MallocAdapter_allocator_Payload_0::Deallocate(
                Self::GetAllocator(this),
                Self::GetAllocatedData(this),
                Self::GetAllocatedCapacity(this),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_SourceLocation_1_5f41_Allocated {
    pub allocated_data: *mut SourceLocation,
    pub allocated_capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_Payload_1_allocator_Payload_Allocated {
    pub allocated_data: *mut Payload,
    pub allocated_capacity: usize,
}

impl Storage_SourceLocation_1_5f41 {
    // `kOptimalInlinedSize` is an automatically adjusted inlined capacity of the
    // `InlinedVector`. Sometimes, it is possible to increase the capacity (from
    // the user requested `N`) without increasing the size of the `InlinedVector`.
    pub const kOptimalInlinedSize: usize = 1;
}

impl Storage_Payload_1_allocator_Payload {
    pub const kOptimalInlinedSize: usize = 1;
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Storage_SourceLocation_1_5f41_Inlined {
    pub inlined_data: [u8; 16],
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Storage_Payload_1_allocator_Payload_Inlined {
    pub inlined_data: [u8; 40],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_SourceLocation_1_5f41_Data {
    pub allocated: Storage_SourceLocation_1_5f41_Allocated,
}

impl Storage_SourceLocation_1_5f41_Data {
    #[inline(always)]
    pub unsafe fn inlined(&self) -> *mut Storage_SourceLocation_1_5f41_Inlined {
        &raw const *self as *mut Storage_SourceLocation_1_5f41_Inlined
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_Payload_1_allocator_Payload_Data {
    pub inlined: Storage_Payload_1_allocator_Payload_Inlined,
}

impl Storage_Payload_1_allocator_Payload_Data {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> *mut Storage_Payload_1_allocator_Payload_Allocated {
        &raw const *self as *mut Storage_Payload_1_allocator_Payload_Allocated
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline(never)]
    pub unsafe fn DestroyContents(this: *mut Self) {
        let data: *mut Payload =
            if Self::GetIsAllocated(this) { Self::GetAllocatedData(this) } else { Self::GetInlinedData(this) };
        DestroyAdapter_allocator_Payload_0::DestroyElements(Self::GetAllocator(this), data, Self::GetSize(this));
        Self::DeallocateIfAllocated(this);
    }

    #[inline(never)]
    pub unsafe fn InitFrom(this: *mut Self, other: *const Self) {
        let n = Self::GetSize(other);
        let mut src = std::ptr::null::<Payload>();
        let mut dst = std::ptr::null_mut::<Payload>();
        if !Self::GetIsAllocated(other) {
            dst = Self::GetInlinedData(this);
            src = Self::GetInlinedData_const(other);
        } else {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `ConstructElements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity = Self::ComputeCapacity(Self::GetInlinedCapacity(this), n);
            let allocation = MallocAdapter_allocator_Payload_0::Allocate(Self::GetAllocator(this), requested_capacity);
            Self::SetAllocation(this, allocation);
            dst = allocation.data;
            src = Self::GetAllocatedData_const(other);
        }
        // Fast path: if the value type is trivially copy constructible and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply memcpy the other vector's elements.
        let mut values = IteratorValueAdapter_b89a::new(src);
        ConstructElements_2b57(Self::GetAllocator(this), dst, &raw mut values, n);
        *Self::GetSizeAndIsAllocated(this) = *Self::GetSizeAndIsAllocated_const(other);
    }
}

impl Storage_SourceLocation_1_5f41 {
    pub unsafe fn Assign_2f33(this: *mut Self, mut values: IteratorValueAdapter_290d, new_size: usize) {
        let storage_view = Self::MakeStorageView(this);
        let mut allocation_tx = AllocationTransaction_allocator_SourceLocation::new(*Self::GetAllocator(this));
        let _allocation_tx = rt::guard(&raw mut allocation_tx);
        let mut assign_loop = Span_SourceLocation::new();
        let mut construct_loop = Span_SourceLocation::new();
        let mut destroy_loop = Span_SourceLocation::new();
        if new_size > storage_view.capacity {
            let requested_capacity = Self::ComputeCapacity(storage_view.capacity, new_size);
            construct_loop = Span_SourceLocation::new_SourceLocation_ptr(
                AllocationTransaction_allocator_SourceLocation::Allocate(&raw mut allocation_tx, requested_capacity),
                new_size,
            );
            destroy_loop = Span_SourceLocation::new_SourceLocation_ptr(storage_view.data, storage_view.size);
        } else if new_size > storage_view.size {
            assign_loop = Span_SourceLocation::new_SourceLocation_ptr(storage_view.data, storage_view.size);
            construct_loop = Span_SourceLocation::new_SourceLocation_ptr(
                storage_view.data.add(storage_view.size),
                new_size.wrapping_sub(storage_view.size),
            );
        } else {
            assign_loop = Span_SourceLocation::new_SourceLocation_ptr(storage_view.data, new_size);
            destroy_loop = Span_SourceLocation::new_SourceLocation_ptr(
                storage_view.data.add(new_size),
                storage_view.size.wrapping_sub(new_size),
            );
        }
        AssignElements_43eb(assign_loop.data(), &raw mut values, assign_loop.size());
        ConstructElements_23e3(Self::GetAllocator(this), construct_loop.data(), &raw mut values, construct_loop.size());
        if AllocationTransaction_allocator_SourceLocation::DidAllocate(&raw mut allocation_tx) {
            Self::DeallocateIfAllocated(this);
            Self::SetAllocation(this, AllocationTransaction_allocator_SourceLocation::Release(&raw mut allocation_tx));
            Self::SetIsAllocated(this);
        }
        Self::SetSize(this, new_size);
    }

    pub unsafe fn EmplaceBack_SourceLocation_ref(this: *mut Self, args: *const SourceLocation) -> *mut SourceLocation {
        let storage_view = Self::MakeStorageView(this);
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr: *mut SourceLocation = storage_view.data.add(n);
            allocator_traits_allocator_SourceLocation::construct_SourceLocation_e927(
                *Self::GetAllocator(this),
                last_ptr,
                *args,
            );
            Self::AddSize(this, 1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        Self::EmplaceBackSlow_SourceLocation_ref(this, args)
    }
}

impl Storage_Payload_1_allocator_Payload {
    pub unsafe fn EmplaceBack_Payload(this: *mut Self, args: *mut Payload) -> *mut Payload {
        let storage_view = Self::MakeStorageView(this);
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr: *mut Payload = storage_view.data.add(n);
            allocator_traits_allocator_Payload::construct_Payload_Payload_0(*Self::GetAllocator(this), last_ptr, args);
            Self::AddSize(this, 1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        Self::EmplaceBackSlow_Payload(this, args)
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline(never)]
    pub unsafe fn EmplaceBackSlow_SourceLocation_ref(
        this: *mut Self,
        args: *const SourceLocation,
    ) -> *mut SourceLocation {
        let storage_view = Self::MakeStorageView(this);
        let mut allocation_tx = AllocationTransaction_allocator_SourceLocation::new(*Self::GetAllocator(this));
        let _allocation_tx = rt::guard(&raw mut allocation_tx);
        let mut move_values = IteratorValueAdapter_88a2::new(move_iterator_SourceLocation_ptr::new(storage_view.data));
        let requested_capacity = Self::NextCapacity(storage_view.capacity);
        let construct_data =
            AllocationTransaction_allocator_SourceLocation::Allocate(&raw mut allocation_tx, requested_capacity);
        let last_ptr: *mut SourceLocation = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits_allocator_SourceLocation::construct_SourceLocation_e927(
            *Self::GetAllocator(this),
            last_ptr,
            *args,
        );
        ConstructElements_7af5(
            Self::GetAllocator(this),
            *AllocationTransaction_allocator_SourceLocation::GetData(&raw mut allocation_tx),
            &raw mut move_values,
            storage_view.size,
        );
        // Destroy elements in old backing store.
        Self::DeallocateIfAllocated(this);
        Self::SetAllocation(this, AllocationTransaction_allocator_SourceLocation::Release(&raw mut allocation_tx));
        Self::SetIsAllocated(this);
        Self::AddSize(this, 1);
        last_ptr
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline(never)]
    pub unsafe fn EmplaceBackSlow_Payload(this: *mut Self, args: *mut Payload) -> *mut Payload {
        let storage_view = Self::MakeStorageView(this);
        let mut allocation_tx = AllocationTransaction_allocator_Payload::new(*Self::GetAllocator(this));
        let _allocation_tx = rt::guard(&raw mut allocation_tx);
        let mut move_values = IteratorValueAdapter_edbd::new(move_iterator_Payload_ptr::new(storage_view.data));
        let requested_capacity = Self::NextCapacity(storage_view.capacity);
        let construct_data =
            AllocationTransaction_allocator_Payload::Allocate(&raw mut allocation_tx, requested_capacity);
        let last_ptr: *mut Payload = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits_allocator_Payload::construct_Payload_Payload_0(*Self::GetAllocator(this), last_ptr, args);
        ConstructElements_08d4(
            Self::GetAllocator(this),
            *AllocationTransaction_allocator_Payload::GetData(&raw mut allocation_tx),
            &raw mut move_values,
            storage_view.size,
        );
        // Destroy elements in old backing store.
        DestroyAdapter_allocator_Payload_0::DestroyElements(
            Self::GetAllocator(this),
            storage_view.data,
            storage_view.size,
        );
        Self::DeallocateIfAllocated(this);
        Self::SetAllocation(this, AllocationTransaction_allocator_Payload::Release(&raw mut allocation_tx));
        Self::SetIsAllocated(this);
        Self::AddSize(this, 1);
        last_ptr
    }

    pub unsafe fn Erase(this: *mut Self, from: *const Payload, to: *const Payload) -> *mut Payload {
        let storage_view = Self::MakeStorageView(this);
        let erase_size = distance_const_Payload_ptr(from, to) as usize;
        let erase_index = distance_const_Payload_ptr(storage_view.data, from) as usize;
        let erase_end_index: usize = erase_index.wrapping_add(erase_size);
        // Fast path: if the value type is trivially relocatable and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply destroy the elements in the "erasure window" (which cannot throw)
        // and then memcpy downward to close the window.
        let mut move_values =
            IteratorValueAdapter_edbd::new(move_iterator_Payload_ptr::new(storage_view.data.add(erase_end_index)));
        AssignElements_b079(
            storage_view.data.add(erase_index),
            &raw mut move_values,
            storage_view.size.wrapping_sub(erase_end_index),
        );
        DestroyAdapter_allocator_Payload_0::DestroyElements(
            Self::GetAllocator(this),
            storage_view.data.add(storage_view.size.wrapping_sub(erase_size)),
            erase_size,
        );
        Self::SubtractSize(this, erase_size);
        storage_view.data.add(erase_index)
    }
}
