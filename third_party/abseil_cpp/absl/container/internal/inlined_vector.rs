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

use crate::lib::__iterator::distance::__Cr_distance_T_T_73_8171f;
use crate::lib::__iterator::move_iterator::move_iterator;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::third_party::abseil_cpp::absl::base::internal::hardening::HardeningAssertLE_usize_usize;
use crate::lib::third_party::abseil_cpp::absl::types::source_location::SourceLocation;
use crate::lib::third_party::abseil_cpp::absl::types::span::Span;
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::Storage_u8_2048_allocator_u8_Data;
#[cfg(feature = "v8")]
use crate::lib::third_party::abseil_cpp::absl::strings::internal::str_format::arg::FormatArgImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroyAdapter_allocator_Payload_0 {
    pub _empty: u8,
}

impl DestroyAdapter_allocator_Payload_0 {
    #[inline]
    pub unsafe fn DestroyElements(
        allocator: *mut allocator<Payload>,
        destroy_first: *mut Payload,
        destroy_size: usize,
    ) {
        let mut i = destroy_size;
        while i != 0 {
            i = i.wrapping_sub(1);
            allocator_traits::<allocator<Payload>>::destroy_Payload_0(*allocator, destroy_first.add(i));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocation<T> {
    pub data: *mut T,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MallocAdapter<A> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<A>,
}

impl<T: Copy> MallocAdapter<allocator<T>> {
    #[inline]
    pub unsafe fn Allocate(allocator: *mut allocator<T>, requested_capacity: usize) -> Allocation<T> {
        Allocation::<T> {
            data: allocator_traits::<allocator<T>>::__Cr_allocate_T_usize_1ae15(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }

    #[inline]
    pub unsafe fn Deallocate(allocator: *mut allocator<T>, pointer: *mut T, capacity: usize) {
        allocator_traits::<allocator<T>>::__Cr_deallocate_T_T_usize_3a201(allocator, pointer, capacity);
    }
}

pub unsafe fn inlined_vector_internal_ConstructElements_T_T_T_usize_130_54d63<T: Copy>(
    allocator: *mut allocator<T>,
    construct_first: *mut T,
    values: *mut IteratorValueAdapter<allocator<T>, *const T>,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter::<allocator<T>, *const T>::inlined_vector_internal_ConstructNext_T_T_eeed5(
            values,
            *allocator,
            construct_first.add(i),
        );
    }
}

pub unsafe fn inlined_vector_internal_ConstructElements_T_T_T_usize_130_9b091<T: Copy>(
    allocator: *mut allocator<T>,
    construct_first: *mut T,
    values: *mut IteratorValueAdapter<allocator<T>, move_iterator<*mut T>>,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter::<allocator<T>, move_iterator<*mut T>>::inlined_vector_internal_ConstructNext_T_T_27e57(
            values,
            *allocator,
            construct_first.add(i),
        );
    }
}

pub unsafe fn ConstructElements_2b57(
    allocator: *mut allocator<Payload>,
    construct_first: *mut Payload,
    values: *mut IteratorValueAdapter_b89a,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_b89a::inlined_vector_internal_ConstructNext_allocator_Payload_ref_Payload_ptr_9594b(
            values,
            *allocator,
            construct_first.add(i),
        );
    }
}

pub unsafe fn ConstructElements_08d4(
    allocator: *mut allocator<Payload>,
    construct_first: *mut Payload,
    values: *mut IteratorValueAdapter_edbd,
    construct_size: usize,
) {
    for i in 0..construct_size {
        IteratorValueAdapter_edbd::inlined_vector_internal_ConstructNext_allocator_Payload_ref_Payload_ptr_03b5a(
            values,
            *allocator,
            construct_first.add(i),
        );
    }
}

pub unsafe fn AssignElements_43eb(
    assign_first: *mut SourceLocation,
    values: *mut IteratorValueAdapter_290d,
    assign_size: usize,
) {
    for i in 0..assign_size {
        IteratorValueAdapter_290d::AssignNext_SourceLocation_ptr(values, assign_first.add(i));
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
pub struct StorageView<T> {
    pub data: *mut T,
    pub size: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter<A, Iterator_> {
    pub it_: Iterator_,
    pub _of: std::marker::PhantomData<A>,
}

pub type IteratorValueAdapter_290d = IteratorValueAdapter<allocator<SourceLocation>, *const SourceLocation>;

pub type IteratorValueAdapter_88a2 =
    IteratorValueAdapter<allocator<SourceLocation>, move_iterator<*mut SourceLocation>>;

pub type IteratorValueAdapter_b89a = IteratorValueAdapter<allocator<Payload>, *const Payload>;

pub type IteratorValueAdapter_edbd = IteratorValueAdapter<allocator<Payload>, move_iterator<*mut Payload>>;

#[cfg(feature = "v8")]
pub type IteratorValueAdapter_7d5f = IteratorValueAdapter<allocator<FormatArgImpl>, *const FormatArgImpl>;

pub type IteratorValueAdapter_allocator_u8_b14a = IteratorValueAdapter<allocator<u8>, move_iterator<*mut u8>>;

impl<T: Copy, Iterator_: Copy> IteratorValueAdapter<allocator<T>, Iterator_> {
    #[inline]
    pub unsafe fn new(it: Iterator_) -> Self { Self { it_: it, _of: std::marker::PhantomData } }
}

impl<T: Copy> IteratorValueAdapter<allocator<T>, *const T> {
    #[inline]
    pub unsafe fn inlined_vector_internal_ConstructNext_T_T_eeed5(
        this: *mut Self,
        allocator: allocator<T>,
        construct_at: *mut T,
    ) {
        allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_17111::<allocator<T>, T>(
            allocator,
            construct_at,
            *(*this).it_,
        );
        (*this).it_ = (*this).it_.add(1);
    }
}

impl<T: Copy> IteratorValueAdapter<allocator<T>, move_iterator<*mut T>> {
    #[inline]
    pub unsafe fn inlined_vector_internal_ConstructNext_T_T_27e57(
        this: *mut Self,
        allocator: allocator<T>,
        construct_at: *mut T,
    ) {
        allocator_traits::<allocator<T>>::__Cr_construct_T_T_T_361_17111::<allocator<T>, T>(
            allocator,
            construct_at,
            *move_iterator::<*mut T>::__Cr_op_deref_const_990fd(&raw const (*this).it_),
        );
        move_iterator::<*mut T>::__Cr_op_inc_4a153(&raw mut (*this).it_);
    }
}

impl IteratorValueAdapter_b89a {
    #[inline]
    pub unsafe fn inlined_vector_internal_ConstructNext_allocator_Payload_ref_Payload_ptr_9594b(
        this: *mut Self,
        allocator: allocator<Payload>,
        construct_at: *mut Payload,
    ) {
        allocator_traits::<allocator<Payload>>::construct_Payload_Payload_ref_0(allocator, construct_at, (*this).it_);
        (*this).it_ = (*this).it_.add(1);
    }
}

impl IteratorValueAdapter_edbd {
    #[inline]
    pub unsafe fn inlined_vector_internal_ConstructNext_allocator_Payload_ref_Payload_ptr_03b5a(
        this: *mut Self,
        allocator: allocator<Payload>,
        construct_at: *mut Payload,
    ) {
        allocator_traits::<allocator<Payload>>::construct_Payload_Payload_0(
            allocator,
            construct_at,
            move_iterator::<*mut Payload>::__Cr_op_deref_const_990fd(&raw const (*this).it_),
        );
        move_iterator::<*mut Payload>::__Cr_op_inc_4a153(&raw mut (*this).it_);
    }

    #[inline]
    pub unsafe fn AssignNext(this: *mut Self, assign_at: *mut Payload) {
        Payload::op_assign(assign_at, move_iterator::<*mut Payload>::__Cr_op_deref_const_990fd(&raw const (*this).it_));
        move_iterator::<*mut Payload>::__Cr_op_inc_4a153(&raw mut (*this).it_);
    }
}

impl IteratorValueAdapter_290d {
    #[inline]
    pub unsafe fn AssignNext_SourceLocation_ptr(this: *mut Self, assign_at: *mut SourceLocation) {
        *assign_at = *(*this).it_;
        (*this).it_ = (*this).it_.add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTransaction<T> {
    pub allocator_data_: CompressedTuple<allocator<T>, *mut T, *mut T, 1>,
    pub capacity_: usize,
}

impl<T: Copy> rt::Destroy for AllocationTransaction<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationTransaction<T>) { AllocationTransaction::<T>::dtor(this) }
}

impl<T: Copy> AllocationTransaction<T> {
    #[inline]
    pub unsafe fn new(allocator: allocator<T>) -> Self {
        Self {
            allocator_data_: CompressedTuple::<allocator<T>, *mut T, *mut T, 1>::new_mutrtcvoid_ref(
                allocator,
                &mut std::ptr::null_mut::<rt::c_void>(),
            ),
            capacity_: 0,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if Self::DidAllocate(this) {
            MallocAdapter::<allocator<T>>::Deallocate(
                Self::GetAllocator(this),
                *Self::GetData(this),
                *Self::GetCapacity(this),
            );
        }
    }

    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator<T> {
        CompressedTuple::<allocator<T>, *mut T, *mut T, 1>::container_internal_get_242_a6bd5::<T, 0>(
            &raw mut (*this).allocator_data_,
        )
    }

    #[inline]
    pub unsafe fn GetData(this: *mut Self) -> *mut *mut T {
        CompressedTuple::<allocator<T>, *mut T, *mut T, 1>::container_internal_get_242_be4b9(
            &raw mut (*this).allocator_data_,
        )
    }

    #[inline]
    pub unsafe fn GetCapacity(this: *mut Self) -> *mut usize { &raw mut (*this).capacity_ }

    #[inline]
    pub unsafe fn DidAllocate(this: *mut Self) -> bool { !(*Self::GetData(this)).is_null() }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, requested_capacity: usize) -> *mut T {
        let result = MallocAdapter::<allocator<T>>::Allocate(Self::GetAllocator(this), requested_capacity);
        *Self::GetData(this) = result.data;
        *Self::GetCapacity(this) = result.capacity;
        result.data
    }

    #[inline]
    pub unsafe fn Release(this: *mut Self) -> Allocation<T> {
        let result = Allocation::<T> { data: *Self::GetData(this), capacity: *Self::GetCapacity(this) };
        Self::Reset(this);
        result
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        *Self::GetData(this) = std::ptr::null_mut::<T>();
        *Self::GetCapacity(this) = 0;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage<T, const N: usize, U> {
    pub metadata_: CompressedTuple<allocator<T>, usize, usize, 1>,
    pub data_: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type Storage_SourceLocation_1_5f41 = Storage<SourceLocation, 1, Storage_SourceLocation_1_5f41_Data>;

pub type Storage_Payload_1_allocator_Payload = Storage<Payload, 1, Storage_Payload_1_allocator_Payload_Data>;

#[cfg(feature = "v8")]
pub type Storage_FormatArgImpl_4_d87f = Storage<FormatArgImpl, 4, Storage_FormatArgImpl_4_d87f_Data>;

#[cfg(feature = "unittests")]
pub type Storage_u8_2048_allocator_u8 = Storage<u8, 2048, Storage_u8_2048_allocator_u8_Data>;

impl<T: Copy, const N: usize, U: Copy> Storage<T, N, U> {
    #[inline]
    pub unsafe fn NextCapacity(current_capacity: usize) -> usize { current_capacity.wrapping_mul(2) }

    #[inline]
    pub unsafe fn ComputeCapacity(current_capacity: usize, requested_capacity: usize) -> usize {
        Self::NextCapacity(current_capacity).max(requested_capacity)
    }

    // ---------------------------------------------------------------------------
    // Storage Member Accessors
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn GetSizeAndIsAllocated(this: *mut Self) -> *mut usize {
        CompressedTuple::<allocator<T>, usize, usize, 1>::container_internal_get_242_be4b9(&raw mut (*this).metadata_)
    }

    #[inline]
    pub unsafe fn GetSizeAndIsAllocated_const(this: *const Self) -> *const usize {
        CompressedTuple::<allocator<T>, usize, usize, 1>::container_internal_get_const_247_4569d(
            &raw const (*this).metadata_,
        )
    }

    #[inline]
    pub unsafe fn GetSize(this: *const Self) -> usize { *Self::GetSizeAndIsAllocated_const(this) >> 1 }

    #[inline]
    pub unsafe fn GetIsAllocated(this: *const Self) -> bool { (*Self::GetSizeAndIsAllocated_const(this) & 1) != 0 }

    #[inline]
    pub unsafe fn GetInlinedCapacity<const M: usize>(this: *const Self) -> usize { M }

    #[inline]
    pub unsafe fn GetAllocator(this: *mut Self) -> *mut allocator<T> {
        CompressedTuple::<allocator<T>, usize, usize, 1>::container_internal_get_242_a6bd5::<T, 0>(
            &raw mut (*this).metadata_,
        )
    }

    #[inline]
    pub unsafe fn GetAllocator_const(this: *const Self) -> *const allocator<T> {
        CompressedTuple::<allocator<T>, usize, usize, 1>::container_internal_get_const_247_fab45(
            &raw const (*this).metadata_,
        )
    }

    #[inline]
    pub unsafe fn SetIsAllocated(this: *mut Self) { *Self::GetSizeAndIsAllocated(this) |= 1; }

    #[inline]
    pub unsafe fn AddSize(this: *mut Self, count: usize) {
        let p_1 = Self::GetSizeAndIsAllocated(this);
        *p_1 = (*p_1).wrapping_add(count << 1);
    }
}

impl<T: Copy, U: Copy> Storage<T, 1, U> {
    // ---------------------------------------------------------------------------
    // Storage Constructors and Destructor
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            metadata_: CompressedTuple::<allocator<T>, usize, usize, 1>::new(
                rt::zeroed::<allocator<T>>(),
                /* size and is_allocated */ 0,
            ),
            data_: rt::room::<U>(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, const N: usize, const M: usize> Storage<T, N, Storage_Data<T, N, M>> {
    #[inline]
    pub unsafe fn new_T(allocator: allocator<T>) -> Self {
        Self {
            metadata_: CompressedTuple::<allocator<T>, usize, usize, 1>::new(
                allocator, /* size and is_allocated */ 0,
            ),
            data_: rt::room::<Storage_Data<T, N, M>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedData_53147(this: *mut Self) -> *mut T {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        (*(*this).data_.allocated()).allocated_data
    }

    /// ABSL_ATTRIBUTE_NO_SANITIZE_CFI is used because the memory pointed to may be
    /// uninitialized, a common pattern in allocate()+construct() APIs.
    /// https://clang.llvm.org/docs/ControlFlowIntegrity.html#bad-cast-checking
    /// NOTE: When this was written, LLVM documentation did not explicitly
    /// mention that casting `char*` and using `reinterpret_cast` qualifies
    /// as a bad cast.
    #[inline]
    pub unsafe fn inlined_vector_internal_GetInlinedData_9f8d7(this: *mut Self) -> *mut T {
        &raw mut (*this).data_.inlined.inlined_data as *mut T
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedCapacity_const_b9de3(this: *const Self) -> usize {
        (*(*this).data_.allocated()).allocated_capacity
    }

    #[inline]
    pub unsafe fn SetAllocation(this: *mut Self, allocation: Allocation<T>) {
        (*(*this).data_.allocated()).allocated_data = allocation.data;
        (*(*this).data_.allocated()).allocated_capacity = allocation.capacity;
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_DeallocateIfAllocated_e58a1(this: *mut Self) {
        if Self::GetIsAllocated(this) {
            MallocAdapter::<allocator<T>>::Deallocate(
                Self::GetAllocator(this),
                Self::inlined_vector_internal_GetAllocatedData_53147(this),
                Self::inlined_vector_internal_GetAllocatedCapacity_const_b9de3(this),
            );
        }
    }
}

impl Storage_SourceLocation_1_5f41 {
    #[inline]
    pub unsafe fn inlined_vector_internal_dtor_fbaef(this: *mut Self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::GetSizeAndIsAllocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::inlined_vector_internal_DeallocateIfAllocated_f535e(this);
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedData_ca2da(this: *mut Self) -> *mut SourceLocation {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        (*this).data_.allocated.allocated_data
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedData_const_c405e(this: *const Self) -> *const SourceLocation {
        (*this).data_.allocated.allocated_data
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetInlinedData_cde70(this: *mut Self) -> *mut SourceLocation {
        &raw mut (*(*this).data_.inlined()).inlined_data as *mut SourceLocation
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetInlinedData_const_b4dee(this: *const Self) -> *const SourceLocation {
        &raw const (*(*this).data_.inlined()).inlined_data as *const SourceLocation
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedCapacity_const_665cf(this: *const Self) -> usize {
        (*this).data_.allocated.allocated_capacity
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_MakeStorageView_b3a3e(this: *mut Self) -> StorageView<SourceLocation> {
        if Self::GetIsAllocated(this) {
            StorageView::<SourceLocation> {
                data: Self::inlined_vector_internal_GetAllocatedData_ca2da(this),
                size: Self::GetSize(this),
                capacity: Self::inlined_vector_internal_GetAllocatedCapacity_const_665cf(this),
            }
        } else {
            StorageView::<SourceLocation> {
                data: Self::inlined_vector_internal_GetInlinedData_cde70(this),
                size: Self::GetSize(this),
                capacity: Self::GetInlinedCapacity::<{ kOptimalInlinedSize }>(this),
            }
        }
    }

    #[inline]
    pub unsafe fn SetSize(this: *mut Self, size: usize) {
        *Self::GetSizeAndIsAllocated(this) = (size << 1) | Self::GetIsAllocated(this) as usize;
    }

    #[inline]
    pub unsafe fn SetAllocation_Allocation_allocator_SourceLocation(
        this: *mut Self,
        allocation: Allocation<SourceLocation>,
    ) {
        (*this).data_.allocated.allocated_data = allocation.data;
        (*this).data_.allocated.allocated_capacity = allocation.capacity;
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_DeallocateIfAllocated_f535e(this: *mut Self) {
        if Self::GetIsAllocated(this) {
            MallocAdapter::<allocator<SourceLocation>>::Deallocate(
                Self::GetAllocator(this),
                Self::inlined_vector_internal_GetAllocatedData_ca2da(this),
                Self::inlined_vector_internal_GetAllocatedCapacity_const_665cf(this),
            );
        }
    }

    pub unsafe fn Assign_2f33(this: *mut Self, mut values: IteratorValueAdapter_290d, new_size: usize) {
        let storage_view = Self::inlined_vector_internal_MakeStorageView_b3a3e(this);
        let mut allocation_tx = AllocationTransaction::<SourceLocation>::new(*Self::GetAllocator(this));
        let _allocation_tx = rt::guard(&raw mut allocation_tx);
        let mut assign_loop = Span::<SourceLocation, *mut SourceLocation>::absl_new_9b8cf();
        let mut construct_loop = Span::<SourceLocation, *mut SourceLocation>::absl_new_9b8cf();
        let mut destroy_loop = Span::<SourceLocation, *mut SourceLocation>::absl_new_9b8cf();
        if new_size > storage_view.capacity {
            let requested_capacity = Self::ComputeCapacity(storage_view.capacity, new_size);
            construct_loop = Span::<SourceLocation, *mut SourceLocation>::new_T_usize(
                AllocationTransaction::<SourceLocation>::Allocate(&raw mut allocation_tx, requested_capacity),
                new_size,
            );
            destroy_loop =
                Span::<SourceLocation, *mut SourceLocation>::new_T_usize(storage_view.data, storage_view.size);
        } else if new_size > storage_view.size {
            assign_loop =
                Span::<SourceLocation, *mut SourceLocation>::new_T_usize(storage_view.data, storage_view.size);
            construct_loop = Span::<SourceLocation, *mut SourceLocation>::new_T_usize(
                storage_view.data.add(storage_view.size),
                new_size.wrapping_sub(storage_view.size),
            );
        } else {
            assign_loop = Span::<SourceLocation, *mut SourceLocation>::new_T_usize(storage_view.data, new_size);
            destroy_loop = Span::<SourceLocation, *mut SourceLocation>::new_T_usize(
                storage_view.data.add(new_size),
                storage_view.size.wrapping_sub(new_size),
            );
        }
        AssignElements_43eb(assign_loop.data(), &raw mut values, assign_loop.size());
        inlined_vector_internal_ConstructElements_T_T_T_usize_130_54d63::<SourceLocation>(
            Self::GetAllocator(this),
            construct_loop.data(),
            &raw mut values,
            construct_loop.size(),
        );
        if AllocationTransaction::<SourceLocation>::DidAllocate(&raw mut allocation_tx) {
            Self::inlined_vector_internal_DeallocateIfAllocated_f535e(this);
            Self::SetAllocation_Allocation_allocator_SourceLocation(
                this,
                AllocationTransaction::<SourceLocation>::Release(&raw mut allocation_tx),
            );
            Self::SetIsAllocated(this);
        }
        Self::SetSize(this, new_size);
    }

    pub unsafe fn EmplaceBack_SourceLocation_ref(this: *mut Self, args: *const SourceLocation) -> *mut SourceLocation {
        let storage_view = Self::inlined_vector_internal_MakeStorageView_b3a3e(this);
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr = storage_view.data.add(n);
            allocator_traits::<allocator<SourceLocation>>::__Cr_construct_T_T_T_361_17111::<
                allocator<SourceLocation>,
                SourceLocation,
            >(*Self::GetAllocator(this), last_ptr, *args);
            Self::AddSize(this, 1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        Self::EmplaceBackSlow_SourceLocation_ref(this, args)
    }

    #[inline(never)]
    pub unsafe fn EmplaceBackSlow_SourceLocation_ref(
        this: *mut Self,
        args: *const SourceLocation,
    ) -> *mut SourceLocation {
        let storage_view = Self::inlined_vector_internal_MakeStorageView_b3a3e(this);
        let mut allocation_tx = AllocationTransaction::<SourceLocation>::new(*Self::GetAllocator(this));
        let _allocation_tx = rt::guard(&raw mut allocation_tx);
        let mut move_values =
            IteratorValueAdapter_88a2::new(move_iterator::<*mut SourceLocation>::new(storage_view.data));
        let requested_capacity = Self::NextCapacity(storage_view.capacity);
        let construct_data =
            AllocationTransaction::<SourceLocation>::Allocate(&raw mut allocation_tx, requested_capacity);
        let last_ptr = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits::<allocator<SourceLocation>>::__Cr_construct_T_T_T_361_17111::<
            allocator<SourceLocation>,
            SourceLocation,
        >(*Self::GetAllocator(this), last_ptr, *args);
        // Move elements from old backing store to new backing store.
        inlined_vector_internal_ConstructElements_T_T_T_usize_130_9b091::<SourceLocation>(
            Self::GetAllocator(this),
            *AllocationTransaction::<SourceLocation>::GetData(&raw mut allocation_tx),
            &raw mut move_values,
            storage_view.size,
        );
        // Destroy elements in old backing store.
        Self::inlined_vector_internal_DeallocateIfAllocated_f535e(this);
        Self::SetAllocation_Allocation_allocator_SourceLocation(
            this,
            AllocationTransaction::<SourceLocation>::Release(&raw mut allocation_tx),
        );
        Self::SetIsAllocated(this);
        Self::AddSize(this, 1);
        last_ptr
    }
}

impl Storage_Payload_1_allocator_Payload {
    #[inline]
    pub unsafe fn inlined_vector_internal_dtor_098a7(this: *mut Self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::GetSizeAndIsAllocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::DestroyContents(this);
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetAllocatedData_const_78bd4(this: *const Self) -> *const Payload {
        (*(*this).data_.allocated()).allocated_data
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_GetInlinedData_const_09ba3(this: *const Self) -> *const Payload {
        &raw const (*this).data_.inlined.inlined_data as *const Payload
    }

    #[inline]
    pub unsafe fn inlined_vector_internal_MakeStorageView_981e9(this: *mut Self) -> StorageView<Payload> {
        if Self::GetIsAllocated(this) {
            StorageView::<Payload> {
                data: Self::inlined_vector_internal_GetAllocatedData_53147(this),
                size: Self::GetSize(this),
                capacity: Self::inlined_vector_internal_GetAllocatedCapacity_const_b9de3(this),
            }
        } else {
            StorageView::<Payload> {
                data: Self::inlined_vector_internal_GetInlinedData_9f8d7(this),
                size: Self::GetSize(this),
                capacity: Self::GetInlinedCapacity::<{ kOptimalInlinedSize }>(this),
            }
        }
    }

    #[inline]
    pub unsafe fn SubtractSize(this: *mut Self, count: usize) {
        HardeningAssertLE_usize_usize(count, Self::GetSize(this));
        let p_1 = Self::GetSizeAndIsAllocated(this);
        *p_1 = (*p_1).wrapping_sub(count << 1);
    }

    #[inline(never)]
    pub unsafe fn DestroyContents(this: *mut Self) {
        let data: *mut Payload = if Self::GetIsAllocated(this) {
            Self::inlined_vector_internal_GetAllocatedData_53147(this)
        } else {
            Self::inlined_vector_internal_GetInlinedData_9f8d7(this)
        };
        DestroyAdapter_allocator_Payload_0::DestroyElements(Self::GetAllocator(this), data, Self::GetSize(this));
        Self::inlined_vector_internal_DeallocateIfAllocated_e58a1(this);
    }

    // ---------------------------------------------------------------------------
    // Storage Member Mutators
    // ---------------------------------------------------------------------------

    #[inline(never)]
    pub unsafe fn InitFrom(this: *mut Self, other: *const Self) {
        let n = Self::GetSize(other);
        let src: *const Payload;
        let dst: *mut Payload;
        if !Self::GetIsAllocated(other) {
            dst = Self::inlined_vector_internal_GetInlinedData_9f8d7(this);
            src = Self::inlined_vector_internal_GetInlinedData_const_09ba3(other);
        } else {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `ConstructElements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity =
                Self::ComputeCapacity(Self::GetInlinedCapacity::<{ kOptimalInlinedSize }>(this), n);
            let allocation =
                MallocAdapter::<allocator<Payload>>::Allocate(Self::GetAllocator(this), requested_capacity);
            Self::SetAllocation(this, allocation);
            dst = allocation.data;
            src = Self::inlined_vector_internal_GetAllocatedData_const_78bd4(other);
        }
        // Fast path: if the value type is trivially copy constructible and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply memcpy the other vector's elements.
        let mut values = IteratorValueAdapter_b89a::new(src);
        ConstructElements_2b57(Self::GetAllocator(this), dst, &raw mut values, n);
        *Self::GetSizeAndIsAllocated(this) = *Self::GetSizeAndIsAllocated_const(other);
    }

    pub unsafe fn EmplaceBack_Payload(this: *mut Self, args: *mut Payload) -> *mut Payload {
        let storage_view = Self::inlined_vector_internal_MakeStorageView_981e9(this);
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr = storage_view.data.add(n);
            allocator_traits::<allocator<Payload>>::construct_Payload_Payload_0(
                *Self::GetAllocator(this),
                last_ptr,
                args,
            );
            Self::AddSize(this, 1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        Self::EmplaceBackSlow_Payload(this, args)
    }

    #[inline(never)]
    pub unsafe fn EmplaceBackSlow_Payload(this: *mut Self, args: *mut Payload) -> *mut Payload {
        let storage_view = Self::inlined_vector_internal_MakeStorageView_981e9(this);
        let mut allocation_tx = AllocationTransaction::<Payload>::new(*Self::GetAllocator(this));
        let _allocation_tx = rt::guard(&raw mut allocation_tx);
        let mut move_values = IteratorValueAdapter_edbd::new(move_iterator::<*mut Payload>::new(storage_view.data));
        let requested_capacity = Self::NextCapacity(storage_view.capacity);
        let construct_data = AllocationTransaction::<Payload>::Allocate(&raw mut allocation_tx, requested_capacity);
        let last_ptr = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits::<allocator<Payload>>::construct_Payload_Payload_0(*Self::GetAllocator(this), last_ptr, args);
        // Move elements from old backing store to new backing store.
        ConstructElements_08d4(
            Self::GetAllocator(this),
            *AllocationTransaction::<Payload>::GetData(&raw mut allocation_tx),
            &raw mut move_values,
            storage_view.size,
        );
        // Destroy elements in old backing store.
        DestroyAdapter_allocator_Payload_0::DestroyElements(
            Self::GetAllocator(this),
            storage_view.data,
            storage_view.size,
        );
        Self::inlined_vector_internal_DeallocateIfAllocated_e58a1(this);
        Self::SetAllocation(this, AllocationTransaction::<Payload>::Release(&raw mut allocation_tx));
        Self::SetIsAllocated(this);
        Self::AddSize(this, 1);
        last_ptr
    }

    pub unsafe fn Erase(this: *mut Self, from: *const Payload, to: *const Payload) -> *mut Payload {
        let storage_view = Self::inlined_vector_internal_MakeStorageView_981e9(this);
        let erase_size = __Cr_distance_T_T_73_8171f::<Payload>(from, to) as usize;
        let erase_index = __Cr_distance_T_T_73_8171f::<Payload>(storage_view.data, from) as usize;
        let erase_end_index = erase_index.wrapping_add(erase_size);
        // Fast path: if the value type is trivially relocatable and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply destroy the elements in the "erasure window" (which cannot throw)
        // and then memcpy downward to close the window.
        let mut move_values =
            IteratorValueAdapter_edbd::new(move_iterator::<*mut Payload>::new(storage_view.data.add(erase_end_index)));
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_Allocated<T, const N: usize> {
    pub allocated_data: *mut T,
    pub allocated_capacity: usize,
}

/// `kOptimalInlinedSize` is an automatically adjusted inlined capacity of the
/// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
/// the user requested `N`) without increasing the size of the `InlinedVector`.
pub const kOptimalInlinedSize: usize = 1;

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct Storage_Inlined<T, const N: usize, const M: usize> {
    pub inlined_data: [u8; M],
    pub _of: std::marker::PhantomData<T>,
}

pub type Storage_SourceLocation_1_5f41_Inlined = Storage_Inlined<SourceLocation, 1, 16>;

pub type Storage_Payload_1_allocator_Payload_Inlined = Storage_Inlined<Payload, 1, 40>;

#[cfg(feature = "v8")]
pub type Storage_FormatArgImpl_4_d87f_Inlined = Storage_Inlined<FormatArgImpl, 4, 64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_SourceLocation_1_5f41_Data {
    pub allocated: Storage_Allocated<SourceLocation, 1>,
}

impl Storage_SourceLocation_1_5f41_Data {
    #[inline(always)]
    pub unsafe fn inlined(&self) -> *mut Storage_SourceLocation_1_5f41_Inlined {
        &raw const *self as *mut Storage_SourceLocation_1_5f41_Inlined
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage_Data<T, const N: usize, const M: usize> {
    pub inlined: Storage_Inlined<T, N, M>,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy, const N: usize, const M: usize> Storage_Data<T, N, M> {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> *mut Storage_Allocated<T, N> { &raw const *self as *mut Storage_Allocated<T, N> }
}

pub type Storage_Payload_1_allocator_Payload_Data = Storage_Data<Payload, 1, 40>;

#[cfg(feature = "v8")]
pub type Storage_FormatArgImpl_4_d87f_Data = Storage_Data<FormatArgImpl, 4, 64>;
