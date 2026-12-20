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

use crate::lib::absl::base::internal::hardening::hardening_assert_le_usize;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::absl::types::span::Span;
use crate::lib::iterator::{distance, move_iterator};
use crate::lib::memory::{allocator, allocator_traits};
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    ConstructionTransaction, CopyValueAdapter, StorageDataU8,
};
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroyAdapter {
    pub _empty: u8,
}

impl DestroyAdapter {
    #[inline]
    pub unsafe fn destroy_elements(
        allocator: *mut allocator<Payload>,
        destroy_first: *mut Payload,
        destroy_size: usize,
    ) {
        let mut i = destroy_size;
        while i != 0 {
            i -= 1;
            allocator_traits::<allocator<Payload>>::destroy::<Payload, (), (), 0>(*allocator, destroy_first.add(i));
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
    pub unsafe fn allocate(allocator: *mut allocator<T>, requested_capacity: usize) -> Allocation<T> {
        Allocation::<T> {
            data: allocator_traits::<allocator<T>>::allocate::<T>(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }

    #[inline]
    pub unsafe fn deallocate(allocator: *mut allocator<T>, pointer: *mut T, capacity: usize) {
        allocator_traits::<allocator<T>>::deallocate::<T>(allocator, pointer, capacity);
    }
}

pub unsafe fn construct_elements<T: Copy, ValueAdapter: Copy>(
    allocator: *mut allocator<T>,
    construct_first: *mut T,
    values: *mut ValueAdapter,
    construct_size: usize,
) where
    ValueAdapter: ConstructNext<T>,
{
    for i in 0..construct_size {
        <ValueAdapter as ConstructNext<T>>::construct_next(values, *allocator, construct_first.add(i));
    }
}

pub unsafe fn assign_elements<T: Copy, ValueAdapter: Copy>(
    assign_first: *mut T,
    values: *mut ValueAdapter,
    assign_size: usize,
) where
    ValueAdapter: AssignNext<T>,
{
    for i in 0..assign_size {
        <ValueAdapter as AssignNext<T>>::assign_next(values, assign_first.add(i));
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
    pub it: Iterator_,
    pub _of: std::marker::PhantomData<A>,
}

pub type IteratorValueAdapterSourceLocationPtr = IteratorValueAdapter<allocator<SourceLocation>, *const SourceLocation>;

pub type IteratorValueAdapterSourceLocationPtrMoveIterator =
    IteratorValueAdapter<allocator<SourceLocation>, move_iterator<*mut SourceLocation>>;

pub type IteratorValueAdapterPayloadPtr = IteratorValueAdapter<allocator<Payload>, *const Payload>;

pub type IteratorValueAdapterPayloadPtrMoveIterator =
    IteratorValueAdapter<allocator<Payload>, move_iterator<*mut Payload>>;

#[cfg(feature = "v8")]
pub type IteratorValueAdapterFormatArgImpl = IteratorValueAdapter<allocator<FormatArgImpl>, *const FormatArgImpl>;

pub type IteratorValueAdapterU8 = IteratorValueAdapter<allocator<u8>, move_iterator<*mut u8>>;

impl<T: Copy, Iterator_: Copy> IteratorValueAdapter<allocator<T>, Iterator_> {
    #[inline]
    pub unsafe fn new(it: Iterator_) -> Self { Self { it, _of: std::marker::PhantomData } }
}

impl<T: Copy> IteratorValueAdapter<allocator<T>, *const T> {
    #[inline]
    pub unsafe fn construct_next(this: *mut Self, allocator: allocator<T>, construct_at: *mut T) {
        allocator_traits::<allocator<T>>::construct_ref_3::<allocator<T>, T>(allocator, construct_at, *(*this).it);
        (*this).it = (*this).it.add(1);
    }
}

impl<T: Copy> IteratorValueAdapter<allocator<T>, move_iterator<*mut T>> {
    #[inline]
    pub unsafe fn construct_next_ptr(this: *mut Self, allocator: allocator<T>, construct_at: *mut T) {
        allocator_traits::<allocator<T>>::construct_ref_3::<allocator<T>, T>(
            allocator,
            construct_at,
            *move_iterator::<*mut T>::deref(&raw const (*this).it),
        );
        move_iterator::<*mut T>::inc(&raw mut (*this).it);
    }
}

impl IteratorValueAdapterPayloadPtr {
    #[inline]
    pub unsafe fn construct_next_payload_ptr(
        this: *mut Self,
        allocator: allocator<Payload>,
        construct_at: *mut Payload,
    ) {
        allocator_traits::<allocator<Payload>>::construct_ref_4::<allocator<Payload>, Payload, *const Payload, 0, 0>(
            allocator,
            construct_at,
            (*this).it,
        );
        (*this).it = (*this).it.add(1);
    }
}

impl IteratorValueAdapterPayloadPtrMoveIterator {
    #[inline]
    pub unsafe fn construct_next_payload_ptr_move_iterator(
        this: *mut Self,
        allocator: allocator<Payload>,
        construct_at: *mut Payload,
    ) {
        allocator_traits::<allocator<Payload>>::construct_ref_4::<allocator<Payload>, Payload, *mut Payload, 0, 0>(
            allocator,
            construct_at,
            move_iterator::<*mut Payload>::deref(&raw const (*this).it),
        );
        move_iterator::<*mut Payload>::inc(&raw mut (*this).it);
    }

    #[inline]
    pub unsafe fn assign_next(this: *mut Self, assign_at: *mut Payload) {
        Payload::assign_move(assign_at, move_iterator::<*mut Payload>::deref(&raw const (*this).it));
        move_iterator::<*mut Payload>::inc(&raw mut (*this).it);
    }
}

impl IteratorValueAdapterSourceLocationPtr {
    #[inline]
    pub unsafe fn assign_next(this: *mut Self, assign_at: *mut SourceLocation) {
        *assign_at = *(*this).it;
        (*this).it = (*this).it.add(1);
    }
}

pub trait ConstructNext<T>: Sized {
    unsafe fn construct_next(this: *mut Self, allocator: allocator<T>, construct_at: *mut T);
}

impl ConstructNext<SourceLocation> for IteratorValueAdapterSourceLocationPtr {
    #[inline(always)]
    unsafe fn construct_next(this: *mut Self, allocator: allocator<SourceLocation>, construct_at: *mut SourceLocation) {
        IteratorValueAdapterSourceLocationPtr::construct_next(this, allocator, construct_at)
    }
}

#[cfg(feature = "v8")]
impl ConstructNext<FormatArgImpl> for IteratorValueAdapterFormatArgImpl {
    #[inline(always)]
    unsafe fn construct_next(this: *mut Self, allocator: allocator<FormatArgImpl>, construct_at: *mut FormatArgImpl) {
        IteratorValueAdapterFormatArgImpl::construct_next(this, allocator, construct_at)
    }
}

impl ConstructNext<SourceLocation> for IteratorValueAdapterSourceLocationPtrMoveIterator {
    #[inline(always)]
    unsafe fn construct_next(this: *mut Self, allocator: allocator<SourceLocation>, construct_at: *mut SourceLocation) {
        IteratorValueAdapterSourceLocationPtrMoveIterator::construct_next_ptr(this, allocator, construct_at)
    }
}

impl ConstructNext<u8> for IteratorValueAdapterU8 {
    #[inline(always)]
    unsafe fn construct_next(this: *mut Self, allocator: allocator<u8>, construct_at: *mut u8) {
        IteratorValueAdapterU8::construct_next_ptr(this, allocator, construct_at)
    }
}

impl ConstructNext<Payload> for IteratorValueAdapterPayloadPtr {
    #[inline(always)]
    unsafe fn construct_next(this: *mut Self, allocator: allocator<Payload>, construct_at: *mut Payload) {
        IteratorValueAdapterPayloadPtr::construct_next_payload_ptr(this, allocator, construct_at)
    }
}

impl ConstructNext<Payload> for IteratorValueAdapterPayloadPtrMoveIterator {
    #[inline(always)]
    unsafe fn construct_next(this: *mut Self, allocator: allocator<Payload>, construct_at: *mut Payload) {
        IteratorValueAdapterPayloadPtrMoveIterator::construct_next_payload_ptr_move_iterator(
            this,
            allocator,
            construct_at,
        )
    }
}

pub trait AssignNext<T>: Sized {
    unsafe fn assign_next(this: *mut Self, assign_at: *mut T);
}

impl AssignNext<SourceLocation> for IteratorValueAdapterSourceLocationPtr {
    #[inline(always)]
    unsafe fn assign_next(this: *mut Self, assign_at: *mut SourceLocation) {
        IteratorValueAdapterSourceLocationPtr::assign_next(this, assign_at)
    }
}

impl AssignNext<Payload> for IteratorValueAdapterPayloadPtrMoveIterator {
    #[inline(always)]
    unsafe fn assign_next(this: *mut Self, assign_at: *mut Payload) {
        IteratorValueAdapterPayloadPtrMoveIterator::assign_next(this, assign_at)
    }
}

#[cfg(feature = "unittests")]
impl ConstructNext<u8> for CopyValueAdapter {
    #[inline(always)]
    unsafe fn construct_next(this: *mut Self, allocator: allocator<u8>, construct_at: *mut u8) {
        CopyValueAdapter::construct_next(this, allocator, construct_at)
    }
}

#[cfg(feature = "unittests")]
impl AssignNext<u8> for CopyValueAdapter {
    #[inline(always)]
    unsafe fn assign_next(this: *mut Self, assign_at: *mut u8) { CopyValueAdapter::assign_next(this, assign_at) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTransaction<T> {
    pub allocator_data: CompressedTuple<allocator<T>, *mut T, *mut T, 1>,
    pub capacity: usize,
}

impl<T: Copy> AllocationTransaction<T> {
    #[inline]
    pub unsafe fn new(allocator: allocator<T>) -> Self {
        Self {
            allocator_data: CompressedTuple::<allocator<T>, *mut T, *mut T, 1>::new::<
                *mut *mut rt::c_void,
                *mut allocator<T>,
                *mut rt::c_void,
            >(allocator, &mut std::ptr::null_mut::<rt::c_void>()),
            capacity: 0,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if Self::did_allocate(this) {
            MallocAdapter::<allocator<T>>::deallocate(
                Self::get_allocator(this),
                *Self::get_data(this),
                *Self::get_capacity(this),
            );
        }
    }

    #[inline]
    pub unsafe fn get_allocator(this: *mut Self) -> *mut allocator<T> {
        CompressedTuple::<allocator<T>, *mut T, *mut T, 1>::get::<T, 0>(&raw mut (*this).allocator_data)
    }

    #[inline]
    pub unsafe fn get_data(this: *mut Self) -> *mut *mut T {
        CompressedTuple::<allocator<T>, *mut T, *mut T, 1>::get_1(&raw mut (*this).allocator_data)
    }

    #[inline]
    pub unsafe fn get_capacity(this: *mut Self) -> *mut usize { &raw mut (*this).capacity }

    #[inline]
    pub unsafe fn did_allocate(this: *mut Self) -> bool { !(*Self::get_data(this)).is_null() }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, requested_capacity: usize) -> *mut T {
        let result = MallocAdapter::<allocator<T>>::allocate(Self::get_allocator(this), requested_capacity);
        *Self::get_data(this) = result.data;
        *Self::get_capacity(this) = result.capacity;
        result.data
    }

    #[inline]
    pub unsafe fn release(this: *mut Self) -> Allocation<T> {
        let result = Allocation::<T> { data: *Self::get_data(this), capacity: *Self::get_capacity(this) };
        Self::reset(this);
        result
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        *Self::get_data(this) = std::ptr::null_mut::<T>();
        *Self::get_capacity(this) = 0;
    }
}

impl<T: Copy> rt::Destroy for AllocationTransaction<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationTransaction<T>) { AllocationTransaction::<T>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl ConstructionTransaction {
    #[inline]
    pub unsafe fn construct<ValueAdapter: Copy>(this: *mut Self, data: *mut u8, values: *mut ValueAdapter, size: usize)
    where
        ValueAdapter: ConstructNext<u8>,
    {
        construct_elements::<u8, ValueAdapter>(Self::get_allocator(this), data, values, size);
        *Self::get_data(this) = data;
        *Self::get_size(this) = size;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage<T, const N: usize, U = StorageData<T, N>> {
    pub metadata: CompressedTuple<allocator<T>, usize, usize, 1>,
    pub data: U,
    pub _of: std::marker::PhantomData<T>,
}

pub type StorageSourceLocation = Storage<SourceLocation, 1, StorageDataSourceLocation>;

#[cfg(feature = "v8")]
pub type StorageFormatArgImpl = Storage<FormatArgImpl, 4, StorageData<FormatArgImpl, 4>>;

#[cfg(feature = "unittests")]
pub type StorageU8 = Storage<u8, 2048, StorageDataU8>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageAllocated<T, const N: usize> {
    pub allocated_data: *mut T,
    pub allocated_capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageInlined<T, const N: usize> {
    pub inlined_data: rt::Room<[T; N]>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageDataSourceLocation {
    pub allocated: StorageAllocated<SourceLocation, 1>,
}

impl StorageDataSourceLocation {
    #[inline(always)]
    pub unsafe fn inlined(&self) -> *mut StorageInlined<SourceLocation, 1> {
        &raw const self.allocated as *mut StorageInlined<SourceLocation, 1>
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageData<T, const N: usize> {
    pub inlined: StorageInlined<T, N>,
}

impl<T: Copy, const N: usize> StorageData<T, N> {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> *mut StorageAllocated<T, N> {
        &raw const self.inlined as *mut StorageAllocated<T, N>
    }
}

impl<T: Copy, const N: usize, U: Copy> Storage<T, N, U> {
    #[inline]
    pub unsafe fn next_capacity(current_capacity: usize) -> usize { current_capacity.wrapping_mul(2) }

    #[inline]
    pub unsafe fn compute_capacity(current_capacity: usize, requested_capacity: usize) -> usize {
        Self::next_capacity(current_capacity).max(requested_capacity)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Self: GetAllocatedData<T> + GetAllocatedCapacity,
    {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::get_size_and_is_allocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::deallocate_if_allocated(this);
    }

    // ---------------------------------------------------------------------------
    // Storage Member Accessors
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn get_size_and_is_allocated(this: *mut Self) -> *mut usize {
        CompressedTuple::<allocator<T>, usize, usize, 1>::get_1(&raw mut (*this).metadata)
    }

    #[inline]
    pub unsafe fn get_size_and_is_allocated_const(this: *const Self) -> *const usize {
        CompressedTuple::<allocator<T>, usize, usize, 1>::get_const(&raw const (*this).metadata)
    }

    #[inline]
    pub unsafe fn get_size(this: *const Self) -> usize { *Self::get_size_and_is_allocated_const(this) >> 1 }

    #[inline]
    pub unsafe fn get_is_allocated(this: *const Self) -> bool {
        (*Self::get_size_and_is_allocated_const(this) & 1) != 0
    }

    #[inline]
    pub unsafe fn get_inlined_capacity<const M: usize>(this: *const Self) -> usize { M }

    #[inline]
    pub unsafe fn make_storage_view<const M: usize>(this: *mut Self) -> StorageView<T>
    where
        Self: GetAllocatedData<T> + GetAllocatedCapacity + GetInlinedData_2<T>,
    {
        if Self::get_is_allocated(this) {
            StorageView::<T> {
                data: <Self as GetAllocatedData<T>>::get_allocated_data(this),
                size: Self::get_size(this),
                capacity: <Self as GetAllocatedCapacity>::get_allocated_capacity(this),
            }
        } else {
            StorageView::<T> {
                data: <Self as GetInlinedData_2<T>>::get_inlined_data(this),
                size: Self::get_size(this),
                capacity: Self::get_inlined_capacity::<M>(this),
            }
        }
    }

    #[inline]
    pub unsafe fn get_allocator(this: *mut Self) -> *mut allocator<T> {
        CompressedTuple::<allocator<T>, usize, usize, 1>::get::<T, 0>(&raw mut (*this).metadata)
    }

    #[inline]
    pub unsafe fn get_allocator_const(this: *const Self) -> *const allocator<T> {
        CompressedTuple::<allocator<T>, usize, usize, 1>::get_const_0(&raw const (*this).metadata)
    }

    #[inline]
    pub unsafe fn set_is_allocated(this: *mut Self) { *Self::get_size_and_is_allocated(this) |= 1; }

    #[inline]
    pub unsafe fn add_size(this: *mut Self, count: usize) {
        let p = Self::get_size_and_is_allocated(this);
        *p = (*p).wrapping_add(count << 1);
    }

    #[inline]
    pub unsafe fn deallocate_if_allocated(this: *mut Self)
    where
        Self: GetAllocatedData<T> + GetAllocatedCapacity,
    {
        if Self::get_is_allocated(this) {
            MallocAdapter::<allocator<T>>::deallocate(
                Self::get_allocator(this),
                <Self as GetAllocatedData<T>>::get_allocated_data(this),
                <Self as GetAllocatedCapacity>::get_allocated_capacity(this),
            );
        }
    }
}

impl<T: Copy, U: Copy> Storage<T, 1, U> {
    // ---------------------------------------------------------------------------
    // Storage Constructors and Destructor
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            metadata: CompressedTuple::<allocator<T>, usize, usize, 1>::new::<u32, allocator<T>, u32>(
                rt::zeroed::<allocator<T>>(),
                /* size and is_allocated */ 0,
            ),
            data: rt::room::<U>(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<T: Copy, const N: usize> Storage<T, N, StorageData<T, N>> {
    #[inline]
    pub unsafe fn with_allocator(allocator: allocator<T>) -> Self {
        Self {
            metadata: CompressedTuple::<allocator<T>, usize, usize, 1>::new::<u32, *const allocator<T>, u32>(
                allocator, /* size and is_allocated */ 0,
            ),
            data: rt::room::<StorageData<T, N>>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_allocated_data(this: *mut Self) -> *mut T {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        (*(*this).data.allocated()).allocated_data
    }

    /// ABSL_ATTRIBUTE_NO_SANITIZE_CFI is used because the memory pointed to may be
    /// uninitialized, a common pattern in allocate()+construct() APIs.
    /// https://clang.llvm.org/docs/ControlFlowIntegrity.html#bad-cast-checking
    /// NOTE: When this was written, LLVM documentation did not explicitly
    /// mention that casting `char*` and using `reinterpret_cast` qualifies
    /// as a bad cast.
    #[inline]
    pub unsafe fn get_inlined_data(this: *mut Self) -> *mut T { &raw mut (*this).data.inlined.inlined_data as *mut T }

    #[inline]
    pub unsafe fn get_allocated_capacity(this: *const Self) -> usize { (*(*this).data.allocated()).allocated_capacity }

    #[inline]
    pub unsafe fn set_allocation(this: *mut Self, allocation: Allocation<T>) {
        (*(*this).data.allocated()).allocated_data = allocation.data;
        (*(*this).data.allocated()).allocated_capacity = allocation.capacity;
    }
}

impl Storage<Payload, 1> {
    #[inline]
    pub unsafe fn destroy_payload(this: *mut Self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *Self::get_size_and_is_allocated(this) == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        Self::destroy_contents(this);
    }

    #[inline]
    pub unsafe fn get_allocated_data_const(this: *const Self) -> *const Payload {
        (*(*this).data.allocated()).allocated_data
    }

    #[inline]
    pub unsafe fn get_inlined_data_const(this: *const Self) -> *const Payload {
        &raw const (*this).data.inlined.inlined_data as *const Payload
    }

    #[inline]
    pub unsafe fn subtract_size(this: *mut Self, count: usize) {
        hardening_assert_le_usize(count, Self::get_size(this));
        let p = Self::get_size_and_is_allocated(this);
        *p = (*p).wrapping_sub(count << 1);
    }

    #[inline(never)]
    pub unsafe fn destroy_contents(this: *mut Self) {
        let data: *mut Payload =
            if Self::get_is_allocated(this) { Self::get_allocated_data(this) } else { Self::get_inlined_data(this) };
        DestroyAdapter::destroy_elements(Self::get_allocator(this), data, Self::get_size(this));
        Self::deallocate_if_allocated(this);
    }

    // ---------------------------------------------------------------------------
    // Storage Member Mutators
    // ---------------------------------------------------------------------------

    #[inline(never)]
    pub unsafe fn init_from(this: *mut Self, other: *const Self) {
        let n = Self::get_size(other);
        let src: *const Payload;
        let dst: *mut Payload;
        if !Self::get_is_allocated(other) {
            dst = Self::get_inlined_data(this);
            src = Self::get_inlined_data_const(other);
        } else {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `construct_elements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity =
                Self::compute_capacity(Self::get_inlined_capacity::<{ OPTIMAL_INLINED_SIZE }>(this), n);
            let allocation =
                MallocAdapter::<allocator<Payload>>::allocate(Self::get_allocator(this), requested_capacity);
            Self::set_allocation(this, allocation);
            dst = allocation.data;
            src = Self::get_allocated_data_const(other);
        }
        // Fast path: if the value type is trivially copy constructible and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply memcpy the other vector's elements.
        let mut values = IteratorValueAdapterPayloadPtr::new(src);
        construct_elements::<Payload, IteratorValueAdapterPayloadPtr>(
            Self::get_allocator(this),
            dst,
            &raw mut values,
            n,
        );
        *Self::get_size_and_is_allocated(this) = *Self::get_size_and_is_allocated_const(other);
    }

    pub unsafe fn emplace_back(this: *mut Self, args: *mut Payload) -> *mut Payload {
        let storage_view = Self::make_storage_view::<{ OPTIMAL_INLINED_SIZE }>(this);
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr = storage_view.data.add(n);
            allocator_traits::<allocator<Payload>>::construct_ref_4::<allocator<Payload>, Payload, *mut Payload, 0, 0>(
                *Self::get_allocator(this),
                last_ptr,
                args,
            );
            Self::add_size(this, 1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        Self::emplace_back_slow(this, args)
    }

    #[inline(never)]
    pub unsafe fn emplace_back_slow(this: *mut Self, args: *mut Payload) -> *mut Payload {
        let storage_view = Self::make_storage_view::<{ OPTIMAL_INLINED_SIZE }>(this);
        rt::scoped!(
            AllocationTransaction<Payload>,
            allocation_tx = AllocationTransaction::<Payload>::new(*Self::get_allocator(this))
        );
        let mut move_values =
            IteratorValueAdapterPayloadPtrMoveIterator::new(move_iterator::<*mut Payload>::new(storage_view.data));
        let requested_capacity = Self::next_capacity(storage_view.capacity);
        let construct_data = AllocationTransaction::<Payload>::allocate(&raw mut allocation_tx, requested_capacity);
        let last_ptr = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits::<allocator<Payload>>::construct_ref_4::<allocator<Payload>, Payload, *mut Payload, 0, 0>(
            *Self::get_allocator(this),
            last_ptr,
            args,
        );
        // Move elements from old backing store to new backing store.
        construct_elements::<Payload, IteratorValueAdapterPayloadPtrMoveIterator>(
            Self::get_allocator(this),
            *AllocationTransaction::<Payload>::get_data(&raw mut allocation_tx),
            &raw mut move_values,
            storage_view.size,
        );
        // Destroy elements in old backing store.
        DestroyAdapter::destroy_elements(Self::get_allocator(this), storage_view.data, storage_view.size);
        Self::deallocate_if_allocated(this);
        Self::set_allocation(this, AllocationTransaction::<Payload>::release(&raw mut allocation_tx));
        Self::set_is_allocated(this);
        Self::add_size(this, 1);
        last_ptr
    }

    pub unsafe fn erase(this: *mut Self, from: *const Payload, to: *const Payload) -> *mut Payload {
        let storage_view = Self::make_storage_view::<{ OPTIMAL_INLINED_SIZE }>(this);
        let erase_size = distance::<*const Payload>(from, to) as usize;
        let erase_index = distance::<*const Payload>(storage_view.data, from) as usize;
        let erase_end_index = erase_index.wrapping_add(erase_size);
        // Fast path: if the value type is trivially relocatable and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply destroy the elements in the "erasure window" (which cannot throw)
        // and then memcpy downward to close the window.
        let mut move_values = IteratorValueAdapterPayloadPtrMoveIterator::new(move_iterator::<*mut Payload>::new(
            storage_view.data.add(erase_end_index),
        ));
        assign_elements::<Payload, IteratorValueAdapterPayloadPtrMoveIterator>(
            storage_view.data.add(erase_index),
            &raw mut move_values,
            storage_view.size.wrapping_sub(erase_end_index),
        );
        DestroyAdapter::destroy_elements(
            Self::get_allocator(this),
            storage_view.data.add(storage_view.size.wrapping_sub(erase_size)),
            erase_size,
        );
        Self::subtract_size(this, erase_size);
        storage_view.data.add(erase_index)
    }
}

impl StorageSourceLocation {
    #[inline]
    pub unsafe fn get_allocated_data_source_location(this: *mut Self) -> *mut SourceLocation {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        (*this).data.allocated.allocated_data
    }

    #[inline]
    pub unsafe fn get_allocated_data_const(this: *const Self) -> *const SourceLocation {
        (*this).data.allocated.allocated_data
    }

    #[inline]
    pub unsafe fn get_inlined_data_source_location(this: *mut Self) -> *mut SourceLocation {
        &raw mut (*(*this).data.inlined()).inlined_data as *mut SourceLocation
    }

    #[inline]
    pub unsafe fn get_inlined_data_const(this: *const Self) -> *const SourceLocation {
        &raw mut (*(*this).data.inlined()).inlined_data as *const SourceLocation
    }

    #[inline]
    pub unsafe fn get_allocated_capacity_source_location(this: *const Self) -> usize {
        (*this).data.allocated.allocated_capacity
    }

    #[inline]
    pub unsafe fn set_size(this: *mut Self, size: usize) {
        *Self::get_size_and_is_allocated(this) = (size << 1) | Self::get_is_allocated(this) as usize;
    }

    #[inline]
    pub unsafe fn set_allocation_source_location(this: *mut Self, allocation: Allocation<SourceLocation>) {
        (*this).data.allocated.allocated_data = allocation.data;
        (*this).data.allocated.allocated_capacity = allocation.capacity;
    }

    pub unsafe fn assign(this: *mut Self, mut values: IteratorValueAdapterSourceLocationPtr, new_size: usize) {
        let storage_view = Self::make_storage_view::<{ OPTIMAL_INLINED_SIZE }>(this);
        rt::scoped!(
            AllocationTransaction<SourceLocation>,
            allocation_tx = AllocationTransaction::<SourceLocation>::new(*Self::get_allocator(this))
        );
        let mut assign_loop = Span::<SourceLocation, *mut SourceLocation>::new_source_location();
        let mut construct_loop = Span::<SourceLocation, *mut SourceLocation>::new_source_location();
        let mut destroy_loop = Span::<SourceLocation, *mut SourceLocation>::new_source_location();
        if new_size > storage_view.capacity {
            let requested_capacity = Self::compute_capacity(storage_view.capacity, new_size);
            construct_loop = Span::<SourceLocation, *mut SourceLocation>::with_array(
                AllocationTransaction::<SourceLocation>::allocate(&raw mut allocation_tx, requested_capacity),
                new_size,
            );
            destroy_loop =
                Span::<SourceLocation, *mut SourceLocation>::with_array(storage_view.data, storage_view.size);
        } else if new_size > storage_view.size {
            assign_loop = Span::<SourceLocation, *mut SourceLocation>::with_array(storage_view.data, storage_view.size);
            construct_loop = Span::<SourceLocation, *mut SourceLocation>::with_array(
                storage_view.data.add(storage_view.size),
                new_size.wrapping_sub(storage_view.size),
            );
        } else {
            assign_loop = Span::<SourceLocation, *mut SourceLocation>::with_array(storage_view.data, new_size);
            destroy_loop = Span::<SourceLocation, *mut SourceLocation>::with_array(
                storage_view.data.add(new_size),
                storage_view.size.wrapping_sub(new_size),
            );
        }
        assign_elements::<SourceLocation, IteratorValueAdapterSourceLocationPtr>(
            assign_loop.data(),
            &raw mut values,
            assign_loop.size(),
        );
        construct_elements::<SourceLocation, IteratorValueAdapterSourceLocationPtr>(
            Self::get_allocator(this),
            construct_loop.data(),
            &raw mut values,
            construct_loop.size(),
        );
        if AllocationTransaction::<SourceLocation>::did_allocate(&raw mut allocation_tx) {
            Self::deallocate_if_allocated(this);
            Self::set_allocation_source_location(
                this,
                AllocationTransaction::<SourceLocation>::release(&raw mut allocation_tx),
            );
            Self::set_is_allocated(this);
        }
        Self::set_size(this, new_size);
    }

    pub unsafe fn emplace_back(this: *mut Self, args: *const SourceLocation) -> *mut SourceLocation {
        let storage_view = Self::make_storage_view::<{ OPTIMAL_INLINED_SIZE }>(this);
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr = storage_view.data.add(n);
            allocator_traits::<allocator<SourceLocation>>::construct_ref_3::<allocator<SourceLocation>, SourceLocation>(
                *Self::get_allocator(this),
                last_ptr,
                *args,
            );
            Self::add_size(this, 1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        Self::emplace_back_slow(this, args)
    }

    #[inline(never)]
    pub unsafe fn emplace_back_slow(this: *mut Self, args: *const SourceLocation) -> *mut SourceLocation {
        let storage_view = Self::make_storage_view::<{ OPTIMAL_INLINED_SIZE }>(this);
        rt::scoped!(
            AllocationTransaction<SourceLocation>,
            allocation_tx = AllocationTransaction::<SourceLocation>::new(*Self::get_allocator(this))
        );
        let mut move_values = IteratorValueAdapterSourceLocationPtrMoveIterator::new(move_iterator::<
            *mut SourceLocation,
        >::new(storage_view.data));
        let requested_capacity = Self::next_capacity(storage_view.capacity);
        let construct_data =
            AllocationTransaction::<SourceLocation>::allocate(&raw mut allocation_tx, requested_capacity);
        let last_ptr = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits::<allocator<SourceLocation>>::construct_ref_3::<allocator<SourceLocation>, SourceLocation>(
            *Self::get_allocator(this),
            last_ptr,
            *args,
        );
        // Move elements from old backing store to new backing store.
        construct_elements::<SourceLocation, IteratorValueAdapterSourceLocationPtrMoveIterator>(
            Self::get_allocator(this),
            *AllocationTransaction::<SourceLocation>::get_data(&raw mut allocation_tx),
            &raw mut move_values,
            storage_view.size,
        );
        // Destroy elements in old backing store.
        Self::deallocate_if_allocated(this);
        Self::set_allocation_source_location(
            this,
            AllocationTransaction::<SourceLocation>::release(&raw mut allocation_tx),
        );
        Self::set_is_allocated(this);
        Self::add_size(this, 1);
        last_ptr
    }
}

/// `OPTIMAL_INLINED_SIZE` is an automatically adjusted inlined capacity of the
/// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
/// the user requested `N`) without increasing the size of the `InlinedVector`.
pub const OPTIMAL_INLINED_SIZE: usize = 1;

pub trait GetAllocatedData<T>: Sized {
    unsafe fn get_allocated_data(this: *mut Self) -> *mut T;
}

impl GetAllocatedData<SourceLocation> for StorageSourceLocation {
    #[inline(always)]
    unsafe fn get_allocated_data(this: *mut Self) -> *mut SourceLocation {
        StorageSourceLocation::get_allocated_data_source_location(this)
    }
}

impl<T: Copy, const N: usize> GetAllocatedData<T> for Storage<T, N, StorageData<T, N>> {
    #[inline(always)]
    unsafe fn get_allocated_data(this: *mut Self) -> *mut T {
        Storage::<T, N, StorageData<T, N>>::get_allocated_data(this)
    }
}

#[cfg(feature = "unittests")]
impl GetAllocatedData<u8> for StorageU8 {
    #[inline(always)]
    unsafe fn get_allocated_data(this: *mut Self) -> *mut u8 { StorageU8::get_allocated_data_u8(this) }
}

pub trait GetAllocatedData_2<T>: Sized {
    unsafe fn get_allocated_data(this: *const Self) -> *const T;
}

impl GetAllocatedData_2<SourceLocation> for StorageSourceLocation {
    #[inline(always)]
    unsafe fn get_allocated_data(this: *const Self) -> *const SourceLocation {
        StorageSourceLocation::get_allocated_data_const(this)
    }
}

impl GetAllocatedData_2<Payload> for Storage<Payload, 1> {
    #[inline(always)]
    unsafe fn get_allocated_data(this: *const Self) -> *const Payload {
        <Storage<Payload, 1>>::get_allocated_data_const(this)
    }
}

#[cfg(feature = "unittests")]
impl GetAllocatedData_2<u8> for StorageU8 {
    #[inline(always)]
    unsafe fn get_allocated_data(this: *const Self) -> *const u8 { StorageU8::get_allocated_data_const(this) }
}

pub trait GetInlinedData_2<T>: Sized {
    unsafe fn get_inlined_data(this: *mut Self) -> *mut T;
}

impl GetInlinedData_2<SourceLocation> for StorageSourceLocation {
    #[inline(always)]
    unsafe fn get_inlined_data(this: *mut Self) -> *mut SourceLocation {
        StorageSourceLocation::get_inlined_data_source_location(this)
    }
}

impl<T: Copy, const N: usize> GetInlinedData_2<T> for Storage<T, N, StorageData<T, N>> {
    #[inline(always)]
    unsafe fn get_inlined_data(this: *mut Self) -> *mut T { Storage::<T, N, StorageData<T, N>>::get_inlined_data(this) }
}

#[cfg(feature = "unittests")]
impl GetInlinedData_2<u8> for StorageU8 {
    #[inline(always)]
    unsafe fn get_inlined_data(this: *mut Self) -> *mut u8 { StorageU8::get_inlined_data_u8(this) }
}

pub trait GetInlinedData<T>: Sized {
    unsafe fn get_inlined_data(this: *const Self) -> *const T;
}

impl GetInlinedData<SourceLocation> for StorageSourceLocation {
    #[inline(always)]
    unsafe fn get_inlined_data(this: *const Self) -> *const SourceLocation {
        StorageSourceLocation::get_inlined_data_const(this)
    }
}

impl GetInlinedData<Payload> for Storage<Payload, 1> {
    #[inline(always)]
    unsafe fn get_inlined_data(this: *const Self) -> *const Payload {
        <Storage<Payload, 1>>::get_inlined_data_const(this)
    }
}

#[cfg(feature = "unittests")]
impl GetInlinedData<u8> for StorageU8 {
    #[inline(always)]
    unsafe fn get_inlined_data(this: *const Self) -> *const u8 { StorageU8::get_inlined_data_const(this) }
}

pub trait GetAllocatedCapacity: Sized {
    unsafe fn get_allocated_capacity(this: *const Self) -> usize;
}

impl GetAllocatedCapacity for StorageSourceLocation {
    #[inline(always)]
    unsafe fn get_allocated_capacity(this: *const Self) -> usize {
        StorageSourceLocation::get_allocated_capacity_source_location(this)
    }
}

impl<T: Copy, const N: usize> GetAllocatedCapacity for Storage<T, N, StorageData<T, N>> {
    #[inline(always)]
    unsafe fn get_allocated_capacity(this: *const Self) -> usize {
        Storage::<T, N, StorageData<T, N>>::get_allocated_capacity(this)
    }
}

#[cfg(feature = "unittests")]
impl GetAllocatedCapacity for StorageU8 {
    #[inline(always)]
    unsafe fn get_allocated_capacity(this: *const Self) -> usize { StorageU8::get_allocated_capacity_u8(this) }
}

pub trait EmplaceBack<T, T_2, Args0>: Sized {
    unsafe fn emplace_back(this: *mut Self, args: T) -> *mut T_2;
}

impl EmplaceBack<*const SourceLocation, SourceLocation, *const SourceLocation> for StorageSourceLocation {
    #[inline(always)]
    unsafe fn emplace_back(this: *mut Self, args: *const SourceLocation) -> *mut SourceLocation {
        StorageSourceLocation::emplace_back(this, args)
    }
}

impl EmplaceBack<*mut Payload, Payload, Payload> for Storage<Payload, 1> {
    #[inline(always)]
    unsafe fn emplace_back(this: *mut Self, args: *mut Payload) -> *mut Payload {
        <Storage<Payload, 1>>::emplace_back(this, args)
    }
}
