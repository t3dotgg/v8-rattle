// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/slots-atomic-inl.h

use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::slots::{New, SlotBase};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_of_impl::Deref;

/// This class is intended to be used as a wrapper for elements of an array
/// that is passed in to STL functions such as std::sort. It ensures that
/// elements accesses are atomic.
/// Usage example:
///   FixedArray array;
///   AtomicSlot start(array->GetFirstElementAddress());
///   std::sort(start, start + given_length,
///             [](Tagged_t a, Tagged_t b) {
///               // Decompress a and b if necessary.
///               return my_comparison(a, b);
///             });
/// Note how the comparator operates on Tagged_t values, representing the raw
/// data found at the given heap location, so you probably want to construct
/// an Object from it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicSlot {
    pub base: SlotBase<AtomicSlot, u32, 4>,
}

/// This class is a stand-in for "Address&" that uses custom atomic
/// read/write operations for the actual memory accesses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicSlotReference {
    pub address: *mut u32,
}

impl AtomicSlotReference {
    #[inline]
    pub unsafe fn new(address: *mut u32) -> Self { Self { address } }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: Self) -> *mut Self {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(
            (*this).address,
            AsAtomic32::relaxed_load_u32(other.address),
        );
        this
    }

    #[inline]
    pub unsafe fn assign_u32(this: *mut Self, value: u32) -> *mut Self {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>((*this).address, value);
        this
    }

    /// Values of type AtomicSlot::reference must be implicitly convertible
    /// to AtomicSlot::value_type.
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { AsAtomic32::relaxed_load_u32(self.address) }

    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp = (*this).value();
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>((*this).address, (*other).value());
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>((*other).address, tmp);
    }

    #[inline]
    pub unsafe fn value(self) -> u32 { AsAtomic32::relaxed_load_u32(self.address) }
}

impl AtomicSlot {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase::new(address) } }

    #[inline]
    pub unsafe fn from_compressed_object_slot(slot: CompressedObjectSlot) -> Self {
        Self { base: SlotBase::new(slot.base.address()) }
    }

    #[inline]
    pub unsafe fn from_compressed_maybe_object_slot(slot: CompressedMaybeObjectSlot) -> Self {
        Self { base: SlotBase::new(slot.base.address()) }
    }

    #[inline]
    pub unsafe fn deref(self) -> AtomicSlotReference { AtomicSlotReference::new(self.base.address() as *mut u32) }

    #[inline]
    pub unsafe fn index(self, i: i32) -> AtomicSlotReference {
        AtomicSlotReference::new(self.base.address().wrapping_add(i.wrapping_mul(TAGGED_SIZE) as usize) as *mut u32)
    }
}

#[inline]
pub unsafe fn swap(mut lhs: AtomicSlotReference, mut rhs: AtomicSlotReference) {
    AtomicSlotReference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn sub(a: AtomicSlot, b: AtomicSlot) -> i32 {
    a.base.address().wrapping_sub(b.base.address()) as i32 / TAGGED_SIZE
}

rt::forward!(AtomicSlot as New: new(address: usize) -> Self = Self::new);
rt::forward!(AtomicSlot as Deref<AtomicSlotReference, 0>: deref(this: Self) -> AtomicSlotReference = Self::deref);
