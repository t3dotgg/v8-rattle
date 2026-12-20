// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/slots-atomic-inl.h

use crate::src::base::atomic_utils::AsAtomicImpl;
use crate::src::common::globals::kTaggedSize;
use crate::src::objects::compressed_slots::{CompressedMaybeObjectSlot, CompressedObjectSlot};
use crate::src::objects::slots::SlotBase_AtomicSlot_u32_4;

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
    pub base: SlotBase_AtomicSlot_u32_4,
}

/// This class is a stand-in for "Address&" that uses custom atomic
/// read/write operations for the actual memory accesses.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomicSlot_Reference {
    pub address_: *mut u32,
}

impl AtomicSlot_Reference {
    #[inline]
    pub unsafe fn new(address: *mut u32) -> Self { Self { address_: address } }

    #[inline]
    pub unsafe fn op_assign_Reference_ref(this: *mut Self, other: Self) -> *mut Self {
        AsAtomicImpl::<i32>::Relaxed_Store_u32((*this).address_, AsAtomicImpl::<i32>::Relaxed_Load_u32(other.address_));
        this
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, value: u32) -> *mut Self {
        AsAtomicImpl::<i32>::Relaxed_Store_u32((*this).address_, value);
        this
    }

    /// Values of type AtomicSlot::reference must be implicitly convertible
    /// to AtomicSlot::value_type.
    #[inline]
    pub unsafe fn to_u32(self) -> u32 { AsAtomicImpl::<i32>::Relaxed_Load_u32(self.address_) }

    #[inline]
    pub unsafe fn swap(this: *mut Self, other: *mut Self) {
        let tmp = (*this).value();
        AsAtomicImpl::<i32>::Relaxed_Store_u32((*this).address_, (*other).value());
        AsAtomicImpl::<i32>::Relaxed_Store_u32((*other).address_, tmp);
    }

    #[inline]
    pub unsafe fn value(self) -> u32 { AsAtomicImpl::<i32>::Relaxed_Load_u32(self.address_) }
}

impl AtomicSlot {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { base: SlotBase_AtomicSlot_u32_4::new(address) } }

    #[inline]
    pub unsafe fn new_CompressedObjectSlot(slot: CompressedObjectSlot) -> Self {
        Self { base: SlotBase_AtomicSlot_u32_4::new(slot.base.address()) }
    }

    #[inline]
    pub unsafe fn new_CompressedMaybeObjectSlot(slot: CompressedMaybeObjectSlot) -> Self {
        Self { base: SlotBase_AtomicSlot_u32_4::new(slot.base.address()) }
    }

    #[inline]
    pub unsafe fn op_deref(self) -> AtomicSlot_Reference { AtomicSlot_Reference::new(self.base.address() as *mut u32) }

    #[inline]
    pub unsafe fn op_index(self, i: i32) -> AtomicSlot_Reference {
        AtomicSlot_Reference::new(self.base.address().wrapping_add(i.wrapping_mul(kTaggedSize) as usize) as *mut u32)
    }
}

#[inline]
pub unsafe fn swap(mut lhs: AtomicSlot_Reference, mut rhs: AtomicSlot_Reference) {
    AtomicSlot_Reference::swap(&raw mut lhs, &raw mut rhs);
}

#[inline]
pub unsafe fn op_sub(a: AtomicSlot, b: AtomicSlot) -> i32 {
    a.base.address().wrapping_sub(b.base.address()) as i32 / kTaggedSize
}
