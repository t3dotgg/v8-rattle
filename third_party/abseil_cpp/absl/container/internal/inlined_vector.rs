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

use std::marker::PhantomData;
use crate::lib::absl::base::internal::hardening::hardening_assert_le_usize;
use crate::lib::absl::types::source_location::SourceLocation;
use crate::lib::absl::types::span::Span;
use crate::lib::iterator::{distance, move_iterator};
use crate::lib::memory::{ConstructAtChunkSourceChunk, allocator, allocator_traits};
use crate::third_party::abseil_cpp::absl::container::inlined_vector::{
    Destroy, EmplaceBack, GetAllocatedData, GetAllocatedData_2, GetInlinedData, GetInlinedData_2,
};
use crate::third_party::abseil_cpp::absl::container::internal::compressed_tuple::CompressedTuple;
use crate::third_party::abseil_cpp::absl::status::internal::status_internal::Payload;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::abseil_cpp::absl::container::internal::inlined_vector::{
    ConstructionTransaction, CopyValueAdapter, StorageDataU8,
};
#[cfg(feature = "v8")]
use crate::lib::absl::strings::internal::str_format::arg::FormatArgImpl;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DestroyAdapter {
    pub _empty: u8,
}

impl DestroyAdapter {
    #[inline]
    pub unsafe fn destroy_elements(
        allocator: Ptr<allocator<Payload>>,
        destroy_first: Ptr<Payload>,
        destroy_size: usize,
    ) {
        let mut i = destroy_size;
        while i != 0 {
            i -= 1;
            allocator_traits::<allocator<Payload>>::destroy::<Payload, allocator<Payload>, ()>(
                *allocator,
                destroy_first.add(i),
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Allocation<T> {
    pub data: Ptr<T>,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MallocAdapter<A> {
    pub _empty: u8,
    pub _of: PhantomData<A>,
}

impl<T: Copy> MallocAdapter<allocator<T>> {
    #[inline]
    pub unsafe fn allocate(allocator: Ptr<allocator<T>>, requested_capacity: usize) -> Allocation<T> {
        Allocation::<T> {
            data: allocator_traits::<allocator<T>>::allocate(allocator, requested_capacity),
            capacity: requested_capacity,
        }
    }

    #[inline]
    pub unsafe fn deallocate(allocator: Ptr<allocator<T>>, pointer: Ptr<T>, capacity: usize) {
        allocator_traits::<allocator<T>>::deallocate(allocator, pointer, capacity);
    }
}

pub unsafe fn construct_elements<T: Copy, U: Copy>(
    allocator: Ptr<allocator<T>>,
    construct_first: Ptr<T>,
    values: Ptr<IteratorValueAdapter<allocator<T>, U>>,
    construct_size: usize,
) where
    IteratorValueAdapter<allocator<T>, U>: ConstructNext<T>,
{
    for i in 0..construct_size {
        <IteratorValueAdapter<allocator<T>, U> as ConstructNext<T>>::construct_next(
            &values,
            *allocator,
            construct_first.add(i),
        );
    }
}

pub trait ConstructNext<T>: Sized {
    unsafe fn construct_next(&self, allocator: allocator<T>, construct_at: Ptr<T>);
}

impl<T: Copy, U: Copy> ConstructElements<T, IteratorValueAdapter<allocator<T>, U>> for Ptr<allocator<T>>
where
    IteratorValueAdapter<allocator<T>, U>: ConstructNext<T>,
{
    #[inline(always)]
    unsafe fn construct_elements(
        allocator: Self,
        construct_first: Ptr<T>,
        values: Ptr<IteratorValueAdapter<allocator<T>, U>>,
        construct_size: usize,
    ) {
        construct_elements::<T, U>(allocator, construct_first, values, construct_size)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<allocator<u8>> as ConstructElements<u8, CopyValueAdapter>: construct_elements(allocator: Self, construct_first: Ptr<u8>, values: Ptr<CopyValueAdapter>, construct_size: usize) = inlined_vector::construct_elements);

pub unsafe fn assign_elements<T: Copy, U: Copy>(
    assign_first: Ptr<T>,
    values: Ptr<IteratorValueAdapter<allocator<T>, U>>,
    assign_size: usize,
) where
    IteratorValueAdapter<allocator<T>, U>: AssignNext<T>,
{
    for i in 0..assign_size {
        <IteratorValueAdapter<allocator<T>, U> as AssignNext<T>>::assign_next(&values, assign_first.add(i));
    }
}

pub trait AssignNext<T>: Sized {
    unsafe fn assign_next(&self, assign_at: Ptr<T>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageView<T> {
    pub data: Ptr<T>,
    pub size: usize,
    pub capacity: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IteratorValueAdapter<A, Iterator_> {
    pub it: Iterator_,
    pub _of: PhantomData<A>,
}

impl<T: Copy, Iterator_: Copy> IteratorValueAdapter<allocator<T>, Iterator_> {
    #[inline]
    pub unsafe fn new(it: Iterator_) -> Self { Self { it, _of: PhantomData } }
}

impl<T: Copy> IteratorValueAdapter<allocator<T>, Ptr<T>> {
    #[inline]
    pub unsafe fn construct_next(&self, allocator: allocator<T>, construct_at: Ptr<T>)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<T, Ptr<T>, 0, 0, false>,
    {
        allocator_traits::<allocator<T>>::construct_with_arg::<_, Ptr<T>, _, _, 0, 0, false>(
            allocator,
            construct_at,
            *self.it,
        );
        self.m().it = self.it.add(1);
    }
}

impl<T: Copy> IteratorValueAdapter<allocator<T>, move_iterator<Ptr<T>>> {
    #[inline]
    pub unsafe fn construct_next(&self, allocator: allocator<T>, construct_at: Ptr<T>)
    where
        Ptr<T>: ConstructAtChunkSourceChunk<T, T, 0, 0, false>,
    {
        allocator_traits::<allocator<T>>::construct_with_arg::<_, T, _, _, 0, 0, false>(
            allocator,
            construct_at,
            *self.it.deref::<T>(),
        );
        self.it.inc();
    }
}

impl IteratorValueAdapter<allocator<Payload>, Ptr<Payload>> {
    #[inline]
    pub unsafe fn construct_next_2(&self, allocator: allocator<Payload>, construct_at: Ptr<Payload>) {
        allocator_traits::<allocator<Payload>>::construct_with_arg::<_, Ptr<Payload>, _, _, 0, 0, false>(
            allocator,
            construct_at,
            self.it,
        );
        self.m().it = self.it.add(1);
    }
}

impl IteratorValueAdapter<allocator<Payload>, move_iterator<Ptr<Payload>>> {
    #[inline]
    pub unsafe fn construct_next_move_iterator(&self, allocator: allocator<Payload>, construct_at: Ptr<Payload>) {
        allocator_traits::<allocator<Payload>>::construct_with_arg::<_, Payload, _, _, 0, 0, false>(
            allocator,
            construct_at,
            self.it.deref::<Payload>(),
        );
        self.it.inc();
    }

    #[inline]
    pub unsafe fn assign_next(&self, assign_at: Ptr<Payload>) {
        assign_at.assign_move(self.it.deref::<Payload>());
        self.it.inc();
    }
}

impl IteratorValueAdapter<allocator<SourceLocation>, Ptr<SourceLocation>> {
    #[inline]
    pub unsafe fn assign_next(&self, assign_at: Ptr<SourceLocation>) {
        *assign_at.m() = *self.it;
        self.m().it = self.it.add(1);
    }
}

rt::forward!(IteratorValueAdapter<allocator<SourceLocation>, Ptr<SourceLocation>> as ConstructNext<SourceLocation>: construct_next(&self, allocator: allocator<SourceLocation>, construct_at: Ptr<SourceLocation>) = Self::construct_next);
#[cfg(feature = "v8")]
rt::forward!(IteratorValueAdapter<allocator<FormatArgImpl>, Ptr<FormatArgImpl>> as ConstructNext<FormatArgImpl>: construct_next(&self, allocator: allocator<FormatArgImpl>, construct_at: Ptr<FormatArgImpl>) = Self::construct_next);
rt::forward!(IteratorValueAdapter<allocator<SourceLocation>, move_iterator<Ptr<SourceLocation>>> as ConstructNext<SourceLocation>: construct_next(&self, allocator: allocator<SourceLocation>, construct_at: Ptr<SourceLocation>) = Self::construct_next);
rt::forward!(IteratorValueAdapter<allocator<u8>, move_iterator<Ptr<u8>>> as ConstructNext<u8>: construct_next(&self, allocator: allocator<u8>, construct_at: Ptr<u8>) = Self::construct_next);
rt::forward!(IteratorValueAdapter<allocator<Payload>, Ptr<Payload>> as ConstructNext<Payload>: construct_next(&self, allocator: allocator<Payload>, construct_at: Ptr<Payload>) = Self::construct_next_2);
rt::forward!(IteratorValueAdapter<allocator<Payload>, move_iterator<Ptr<Payload>>> as ConstructNext<Payload>: construct_next(&self, allocator: allocator<Payload>, construct_at: Ptr<Payload>) = Self::construct_next_move_iterator);
rt::forward!(IteratorValueAdapter<allocator<SourceLocation>, Ptr<SourceLocation>> as AssignNext<SourceLocation>: assign_next(&self, assign_at: Ptr<SourceLocation>) = Self::assign_next);
rt::forward!(IteratorValueAdapter<allocator<Payload>, move_iterator<Ptr<Payload>>> as AssignNext<Payload>: assign_next(&self, assign_at: Ptr<Payload>) = Self::assign_next);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationTransaction<T> {
    pub allocator_data: CompressedTuple<allocator<T>, Ptr<T>, Ptr<T>, 1>,
    pub capacity: usize,
}

impl<T: Copy> AllocationTransaction<T> {
    #[inline]
    pub unsafe fn new(allocator: allocator<T>) -> Self {
        Self {
            allocator_data: CompressedTuple::new::<Ptr<allocator<T>>, Ptr<rt::c_void>, Ptr<Ptr<rt::c_void>>>(
                allocator,
                Ptr::to(&mut Ptr::null()),
            ),
            capacity: 0,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.did_allocate() {
            MallocAdapter::deallocate(self.get_allocator(), *self.get_data(), *self.get_capacity());
        }
    }

    #[inline]
    pub unsafe fn get_allocator(&self) -> Ptr<allocator<T>> { self.allocator_data.get_mut::<T, 0>() }

    #[inline]
    pub unsafe fn get_data(&self) -> Ptr<Ptr<T>> { self.allocator_data.get_mut_1() }

    #[inline]
    pub unsafe fn get_capacity(&self) -> Ptr<usize> { self.capacity.p() }

    #[inline]
    pub unsafe fn did_allocate(&self) -> bool { !(*self.get_data()).is_null() }

    #[inline]
    pub unsafe fn allocate(&self, requested_capacity: usize) -> Ptr<T> {
        let result = MallocAdapter::allocate(self.get_allocator(), requested_capacity);
        *self.get_data().m() = result.data;
        *self.get_capacity().m() = result.capacity;
        result.data
    }

    #[inline]
    pub unsafe fn release(&self) -> Allocation<T> {
        let result = Allocation::<T> { data: *self.get_data(), capacity: *self.get_capacity() };
        self.reset();
        result
    }

    #[inline]
    pub unsafe fn reset(&self) {
        *self.get_data().m() = Ptr::null();
        *self.get_capacity().m() = 0;
    }
}

impl<T: Copy> rt::Destroy for AllocationTransaction<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllocationTransaction<T>) { AllocationTransaction::<T>::destroy(&*this) }
}

#[cfg(feature = "unittests")]
impl ConstructionTransaction {
    #[inline]
    pub unsafe fn construct<ValueAdapter: Copy>(&self, data: Ptr<u8>, values: Ptr<ValueAdapter>, size: usize)
    where
        Ptr<allocator<u8>>: ConstructElements<u8, ValueAdapter>,
    {
        <Ptr<allocator<u8>> as ConstructElements<u8, ValueAdapter>>::construct_elements(
            self.get_allocator(),
            data,
            values,
            size,
        );
        *self.get_data().m() = data;
        *self.get_size().m() = size;
    }
}

pub trait ConstructElements<T, ValueAdapter>: Sized {
    unsafe fn construct_elements(
        allocator: Self,
        construct_first: Ptr<T>,
        values: Ptr<ValueAdapter>,
        construct_size: usize,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Storage<T, const N: usize, U = StorageData<T, N>> {
    pub metadata: CompressedTuple<allocator<T>, usize, usize, 1>,
    pub data: U,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "v8")]
pub type StorageFormatArgImpl = Storage<FormatArgImpl, 4, StorageData<FormatArgImpl, 4>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageAllocated<T, const N: usize> {
    pub allocated_data: Ptr<T>,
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
    pub unsafe fn inlined(&self) -> Ptr<StorageInlined<SourceLocation, 1>> {
        Ptr::new(&raw const self.allocated as *mut StorageInlined<SourceLocation, 1>)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StorageData<T, const N: usize> {
    pub inlined: StorageInlined<T, N>,
}

impl<T: Copy, const N: usize> StorageData<T, N> {
    #[inline(always)]
    pub unsafe fn allocated(&self) -> Ptr<StorageAllocated<T, N>> {
        Ptr::new(&raw const self.inlined as *mut StorageAllocated<T, N>)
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
    pub unsafe fn destroy(&self)
    where
        Self: GetAllocatedData<T> + GetAllocatedCapacity,
    {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *self.get_size_and_is_allocated_mut() == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        self.deallocate_if_allocated();
    }

    // ---------------------------------------------------------------------------
    // Storage Member Accessors
    // ---------------------------------------------------------------------------

    #[inline]
    pub unsafe fn get_size_and_is_allocated_mut(&self) -> Ptr<usize> { self.metadata.get_mut_1() }

    #[inline]
    pub unsafe fn get_size_and_is_allocated(&self) -> Ptr<usize> { self.metadata.get() }

    #[inline]
    pub unsafe fn get_size(&self) -> usize { *self.get_size_and_is_allocated() >> 1 }

    #[inline]
    pub unsafe fn get_is_allocated(&self) -> bool { (*self.get_size_and_is_allocated() & 1) != 0 }

    #[inline]
    pub unsafe fn get_inlined_capacity<const M: usize>(&self) -> usize { M }

    #[inline]
    pub unsafe fn make_storage_view<const M: usize>(&self) -> StorageView<T>
    where
        Self: GetAllocatedData<T> + GetAllocatedCapacity + GetInlinedData_2<T>,
    {
        if self.get_is_allocated() {
            StorageView::<T> {
                data: <Self as GetAllocatedData<T>>::get_allocated_data(self),
                size: self.get_size(),
                capacity: <Self as GetAllocatedCapacity>::get_allocated_capacity(self),
            }
        } else {
            StorageView::<T> {
                data: <Self as GetInlinedData_2<T>>::get_inlined_data(self),
                size: self.get_size(),
                capacity: self.get_inlined_capacity::<M>(),
            }
        }
    }

    #[inline]
    pub unsafe fn get_allocator_mut(&self) -> Ptr<allocator<T>> { self.metadata.get_mut::<T, 0>() }

    #[inline]
    pub unsafe fn get_allocator(&self) -> Ptr<allocator<T>> { self.metadata.get_0() }

    #[inline]
    pub unsafe fn set_is_allocated(&self) { *self.get_size_and_is_allocated_mut().m() |= 1; }

    #[inline]
    pub unsafe fn add_size(&self, count: usize) {
        let p = self.get_size_and_is_allocated_mut();
        *p.m() = (*p).wrapping_add(count << 1);
    }

    #[inline]
    pub unsafe fn deallocate_if_allocated(&self)
    where
        Self: GetAllocatedData<T> + GetAllocatedCapacity,
    {
        if self.get_is_allocated() {
            MallocAdapter::deallocate(
                self.get_allocator_mut(),
                <Self as GetAllocatedData<T>>::get_allocated_data(self),
                <Self as GetAllocatedCapacity>::get_allocated_capacity(self),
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
            metadata: CompressedTuple::<allocator<T>, usize, usize, 1>::new::<allocator<T>, u32, u32>(
                rt::zeroed::<allocator<T>>(),
                /* size and is_allocated */ 0,
            ),
            data: rt::room::<U>(),
            _of: PhantomData,
        }
    }
}

impl<T: Copy, const N: usize> Storage<T, N, StorageData<T, N>> {
    #[inline]
    pub unsafe fn with_allocator(allocator: allocator<T>) -> Self {
        Self {
            metadata: CompressedTuple::new::<Ptr<allocator<T>>, u32, u32>(
                allocator, /* size and is_allocated */ 0,
            ),
            data: rt::room::<StorageData<T, N>>(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn get_allocated_data_mut(&self) -> Ptr<T> {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        self.data.allocated().allocated_data
    }

    /// ABSL_ATTRIBUTE_NO_SANITIZE_CFI is used because the memory pointed to may be
    /// uninitialized, a common pattern in allocate()+construct() APIs.
    /// https://clang.llvm.org/docs/ControlFlowIntegrity.html#bad-cast-checking
    /// NOTE: When this was written, LLVM documentation did not explicitly
    /// mention that casting `char*` and using `reinterpret_cast` qualifies
    /// as a bad cast.
    #[inline]
    pub unsafe fn get_inlined_data_mut(&self) -> Ptr<T> { self.data.inlined.inlined_data.p().cast() }

    #[inline]
    pub unsafe fn get_allocated_capacity(&self) -> usize { self.data.allocated().allocated_capacity }

    #[inline]
    pub unsafe fn set_allocation(&self, allocation: Allocation<T>) {
        self.data.allocated().m().allocated_data = allocation.data;
        self.data.allocated().m().allocated_capacity = allocation.capacity;
    }
}

impl Storage<Payload, 1> {
    #[inline]
    pub unsafe fn destroy_payload(&self) {
        // Fast path: if we are empty and not allocated, there's nothing to do.
        if *self.get_size_and_is_allocated_mut() == 0 {
            return;
        }
        // Fast path: if no destructors need to be run and we know the allocator
        // doesn't do anything fancy, then all we need to do is deallocate (and
        // maybe not even that).
        self.destroy_contents();
    }

    #[inline]
    pub unsafe fn get_allocated_data(&self) -> Ptr<Payload> { self.data.allocated().allocated_data }

    #[inline]
    pub unsafe fn get_inlined_data(&self) -> Ptr<Payload> { self.data.inlined.inlined_data.p().cast() }

    #[inline]
    pub unsafe fn subtract_size(&self, count: usize) {
        hardening_assert_le_usize(count, self.get_size());
        let p = self.get_size_and_is_allocated_mut();
        *p.m() = (*p).wrapping_sub(count << 1);
    }

    #[inline(never)]
    pub unsafe fn destroy_contents(&self) {
        let data: Ptr<Payload> =
            if self.get_is_allocated() { self.get_allocated_data_mut() } else { self.get_inlined_data_mut() };
        DestroyAdapter::destroy_elements(self.get_allocator_mut(), data, self.get_size());
        self.deallocate_if_allocated();
    }

    // ---------------------------------------------------------------------------
    // Storage Member Mutators
    // ---------------------------------------------------------------------------

    #[inline(never)]
    pub unsafe fn init_from(&self, other: Ptr<Self>) {
        let n = other.get_size();
        let src: Ptr<Payload>;
        let dst: Ptr<Payload>;
        if !other.get_is_allocated() {
            dst = self.get_inlined_data_mut();
            src = other.get_inlined_data();
        } else {
            // Because this is only called from the `InlinedVector` constructors, it's
            // safe to take on the allocation with size `0`. If `ConstructElements(...)`
            // throws, deallocation will be automatically handled by `~Storage()`.
            let requested_capacity = Self::compute_capacity(self.get_inlined_capacity::<{ OPTIMAL_INLINED_SIZE }>(), n);
            let allocation = MallocAdapter::allocate(self.get_allocator_mut(), requested_capacity);
            self.set_allocation(allocation);
            dst = allocation.data;
            src = other.get_allocated_data();
        }
        // Fast path: if the value type is trivially copy constructible and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply memcpy the other vector's elements.
        let mut values = IteratorValueAdapter::<allocator<Payload>, Ptr<Payload>>::new(src);
        construct_elements(self.get_allocator_mut(), dst, values.p(), n);
        *self.get_size_and_is_allocated_mut().m() = *other.get_size_and_is_allocated();
    }

    pub unsafe fn emplace_back(&self, args: Ptr<Payload>) -> Ptr<Payload> {
        let storage_view = self.make_storage_view::<{ OPTIMAL_INLINED_SIZE }>();
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr = storage_view.data.add(n);
            allocator_traits::<allocator<Payload>>::construct_with_arg::<_, Payload, _, _, 0, 0, false>(
                *self.get_allocator_mut(),
                last_ptr,
                args,
            );
            self.add_size(1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        self.emplace_back_slow(args)
    }

    #[inline(never)]
    pub unsafe fn emplace_back_slow(&self, args: Ptr<Payload>) -> Ptr<Payload> {
        let storage_view = self.make_storage_view::<{ OPTIMAL_INLINED_SIZE }>();
        rt::scoped!(
            AllocationTransaction<Payload>,
            allocation_tx = AllocationTransaction::new(*self.get_allocator_mut())
        );
        let mut move_values = IteratorValueAdapter::<allocator<Payload>, move_iterator<Ptr<Payload>>>::new(
            move_iterator::new(storage_view.data),
        );
        let requested_capacity = Self::next_capacity(storage_view.capacity);
        let construct_data = allocation_tx.allocate(requested_capacity);
        let last_ptr = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits::<allocator<Payload>>::construct_with_arg::<_, Payload, _, _, 0, 0, false>(
            *self.get_allocator_mut(),
            last_ptr,
            args,
        );
        // Move elements from old backing store to new backing store.
        construct_elements(self.get_allocator_mut(), *allocation_tx.get_data(), move_values.p(), storage_view.size);
        // Destroy elements in old backing store.
        DestroyAdapter::destroy_elements(self.get_allocator_mut(), storage_view.data, storage_view.size);
        self.deallocate_if_allocated();
        self.set_allocation(allocation_tx.release());
        self.set_is_allocated();
        self.add_size(1);
        last_ptr
    }

    pub unsafe fn erase(&self, from: Ptr<Payload>, to: Ptr<Payload>) -> Ptr<Payload> {
        let storage_view = self.make_storage_view::<{ OPTIMAL_INLINED_SIZE }>();
        let erase_size = distance(from, to) as usize;
        let erase_index = distance(storage_view.data, from) as usize;
        let erase_end_index = erase_index.wrapping_add(erase_size);
        // Fast path: if the value type is trivially relocatable and we know
        // the allocator doesn't do anything fancy, then we know it is legal for us to
        // simply destroy the elements in the "erasure window" (which cannot throw)
        // and then memcpy downward to close the window.
        let mut move_values = IteratorValueAdapter::<allocator<Payload>, move_iterator<Ptr<Payload>>>::new(
            move_iterator::new(storage_view.data.add(erase_end_index)),
        );
        assign_elements(
            storage_view.data.add(erase_index),
            move_values.p(),
            storage_view.size.wrapping_sub(erase_end_index),
        );
        DestroyAdapter::destroy_elements(
            self.get_allocator_mut(),
            storage_view.data.add(storage_view.size.wrapping_sub(erase_size)),
            erase_size,
        );
        self.subtract_size(erase_size);
        storage_view.data.add(erase_index)
    }
}

impl Storage<SourceLocation, 1, StorageDataSourceLocation> {
    #[inline]
    pub unsafe fn get_allocated_data_mut(&self) -> Ptr<SourceLocation> {
        // GCC 12 has a false-positive -Wmaybe-uninitialized warning here.

        self.data.allocated.allocated_data
    }

    #[inline]
    pub unsafe fn get_allocated_data(&self) -> Ptr<SourceLocation> { self.data.allocated.allocated_data }

    #[inline]
    pub unsafe fn get_inlined_data_mut(&self) -> Ptr<SourceLocation> { self.data.inlined().inlined_data.p().cast() }

    #[inline]
    pub unsafe fn get_inlined_data(&self) -> Ptr<SourceLocation> { self.data.inlined().inlined_data.p().cast() }

    #[inline]
    pub unsafe fn get_allocated_capacity(&self) -> usize { self.data.allocated.allocated_capacity }

    #[inline]
    pub unsafe fn set_size(&self, size: usize) {
        *self.get_size_and_is_allocated_mut().m() = (size << 1) | self.get_is_allocated() as usize;
    }

    #[inline]
    pub unsafe fn set_allocation(&self, allocation: Allocation<SourceLocation>) {
        self.m().data.allocated.allocated_data = allocation.data;
        self.m().data.allocated.allocated_capacity = allocation.capacity;
    }

    pub unsafe fn assign(
        &self,
        mut values: IteratorValueAdapter<allocator<SourceLocation>, Ptr<SourceLocation>>,
        new_size: usize,
    ) {
        let storage_view = self.make_storage_view::<{ OPTIMAL_INLINED_SIZE }>();
        rt::scoped!(
            AllocationTransaction<SourceLocation>,
            allocation_tx = AllocationTransaction::new(*self.get_allocator_mut())
        );
        let mut assign_loop = Span::<SourceLocation>::new();
        let mut construct_loop = Span::<SourceLocation>::new();
        let mut destroy_loop = Span::<SourceLocation>::new();
        if new_size > storage_view.capacity {
            let requested_capacity = Self::compute_capacity(storage_view.capacity, new_size);
            construct_loop = Span::with_array(allocation_tx.allocate(requested_capacity), new_size);
            destroy_loop = Span::with_array(storage_view.data, storage_view.size);
        } else if new_size > storage_view.size {
            assign_loop = Span::with_array(storage_view.data, storage_view.size);
            construct_loop =
                Span::with_array(storage_view.data.add(storage_view.size), new_size.wrapping_sub(storage_view.size));
        } else {
            assign_loop = Span::with_array(storage_view.data, new_size);
            destroy_loop = Span::with_array(storage_view.data.add(new_size), storage_view.size.wrapping_sub(new_size));
        }
        assign_elements(assign_loop.data(), values.p(), assign_loop.size());
        construct_elements(self.get_allocator_mut(), construct_loop.data(), values.p(), construct_loop.size());
        if allocation_tx.did_allocate() {
            self.deallocate_if_allocated();
            self.set_allocation(allocation_tx.release());
            self.set_is_allocated();
        }
        self.set_size(new_size);
    }

    pub unsafe fn emplace_back(&self, args: Ptr<SourceLocation>) -> Ptr<SourceLocation> {
        let storage_view = self.make_storage_view::<{ OPTIMAL_INLINED_SIZE }>();
        let n = storage_view.size;
        if n != storage_view.capacity {
            // Fast path; new element fits.
            let last_ptr = storage_view.data.add(n);
            allocator_traits::<allocator<SourceLocation>>::construct_with_arg::<
                _,
                Ptr<SourceLocation>,
                _,
                _,
                0,
                0,
                false,
            >(*self.get_allocator_mut(), last_ptr, *args);
            self.add_size(1);
            return last_ptr;
        }
        // TODO(b/173712035): Annotate with musttail attribute to prevent regression.
        self.emplace_back_slow(args)
    }

    #[inline(never)]
    pub unsafe fn emplace_back_slow(&self, args: Ptr<SourceLocation>) -> Ptr<SourceLocation> {
        let storage_view = self.make_storage_view::<{ OPTIMAL_INLINED_SIZE }>();
        rt::scoped!(
            AllocationTransaction<SourceLocation>,
            allocation_tx = AllocationTransaction::new(*self.get_allocator_mut())
        );
        let mut move_values =
            IteratorValueAdapter::<allocator<SourceLocation>, move_iterator<Ptr<SourceLocation>>>::new(
                move_iterator::new(storage_view.data),
            );
        let requested_capacity = Self::next_capacity(storage_view.capacity);
        let construct_data = allocation_tx.allocate(requested_capacity);
        let last_ptr = construct_data.add(storage_view.size);
        // Construct new element.
        allocator_traits::<allocator<SourceLocation>>::construct_with_arg::<_, Ptr<SourceLocation>, _, _, 0, 0, false>(
            *self.get_allocator_mut(),
            last_ptr,
            *args,
        );
        // Move elements from old backing store to new backing store.
        construct_elements(self.get_allocator_mut(), *allocation_tx.get_data(), move_values.p(), storage_view.size);
        // Destroy elements in old backing store.
        self.deallocate_if_allocated();
        self.set_allocation(allocation_tx.release());
        self.set_is_allocated();
        self.add_size(1);
        last_ptr
    }
}

/// `OPTIMAL_INLINED_SIZE` is an automatically adjusted inlined capacity of the
/// `InlinedVector`. Sometimes, it is possible to increase the capacity (from
/// the user requested `N`) without increasing the size of the `InlinedVector`.
pub const OPTIMAL_INLINED_SIZE: usize = 1;

rt::forward!(Storage<SourceLocation, 1, StorageDataSourceLocation> as Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "v8")]
rt::forward!(StorageFormatArgImpl as Destroy: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(Storage<u8, 2048, StorageDataU8> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(Storage<Payload, 1> as Destroy: destroy(&self) = Self::destroy_payload);
rt::forward!(Storage<SourceLocation, 1, StorageDataSourceLocation> as GetAllocatedData<SourceLocation>: get_allocated_data(&self) -> Ptr<SourceLocation> = Self::get_allocated_data_mut);

impl<T: Copy, const N: usize> GetAllocatedData<T> for Storage<T, N, StorageData<T, N>> {
    #[inline(always)]
    unsafe fn get_allocated_data(&self) -> Ptr<T> { Storage::<T, N, StorageData<T, N>>::get_allocated_data_mut(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(Storage<u8, 2048, StorageDataU8> as GetAllocatedData<u8>: get_allocated_data(&self) -> Ptr<u8> = Self::get_allocated_data_mut);
rt::forward!(Storage<SourceLocation, 1, StorageDataSourceLocation> as GetAllocatedData_2<SourceLocation>: get_allocated_data(&self) -> Ptr<SourceLocation> = Self::get_allocated_data);
rt::forward!(Storage<Payload, 1> as GetAllocatedData_2<Payload>: get_allocated_data(&self) -> Ptr<Payload> = Self::get_allocated_data);
#[cfg(feature = "unittests")]
rt::forward!(Storage<u8, 2048, StorageDataU8> as GetAllocatedData_2<u8>: get_allocated_data(&self) -> Ptr<u8> = Self::get_allocated_data);
rt::forward!(Storage<SourceLocation, 1, StorageDataSourceLocation> as GetInlinedData_2<SourceLocation>: get_inlined_data(&self) -> Ptr<SourceLocation> = Self::get_inlined_data_mut);

impl<T: Copy, const N: usize> GetInlinedData_2<T> for Storage<T, N, StorageData<T, N>> {
    #[inline(always)]
    unsafe fn get_inlined_data(&self) -> Ptr<T> { Storage::<T, N, StorageData<T, N>>::get_inlined_data_mut(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(Storage<u8, 2048, StorageDataU8> as GetInlinedData_2<u8>: get_inlined_data(&self) -> Ptr<u8> = Self::get_inlined_data_mut);
rt::forward!(Storage<SourceLocation, 1, StorageDataSourceLocation> as GetInlinedData<SourceLocation>: get_inlined_data(&self) -> Ptr<SourceLocation> = Self::get_inlined_data);
rt::forward!(Storage<Payload, 1> as GetInlinedData<Payload>: get_inlined_data(&self) -> Ptr<Payload> = Self::get_inlined_data);
#[cfg(feature = "unittests")]
rt::forward!(Storage<u8, 2048, StorageDataU8> as GetInlinedData<u8>: get_inlined_data(&self) -> Ptr<u8> = Self::get_inlined_data);
rt::forward!(Storage<SourceLocation, 1, StorageDataSourceLocation> as GetAllocatedCapacity: get_allocated_capacity(&self) -> usize = Self::get_allocated_capacity);

impl<T: Copy, const N: usize> GetAllocatedCapacity for Storage<T, N, StorageData<T, N>> {
    #[inline(always)]
    unsafe fn get_allocated_capacity(&self) -> usize {
        Storage::<T, N, StorageData<T, N>>::get_allocated_capacity(self)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Storage<u8, 2048, StorageDataU8> as GetAllocatedCapacity: get_allocated_capacity(&self) -> usize = Self::get_allocated_capacity);

pub trait GetAllocatedCapacity: Sized {
    unsafe fn get_allocated_capacity(&self) -> usize;
}

rt::forward!(Storage<SourceLocation, 1, StorageDataSourceLocation> as EmplaceBack<SourceLocation, Ptr<SourceLocation>>: emplace_back(&self, args: Ptr<SourceLocation>) -> Ptr<SourceLocation> = Self::emplace_back);
rt::forward!(Storage<Payload, 1> as EmplaceBack<Payload, Payload>: emplace_back(&self, args: Ptr<Payload>) -> Ptr<Payload> = Self::emplace_back);
