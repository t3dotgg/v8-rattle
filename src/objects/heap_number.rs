// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/heap-number-inl.h, src/objects/heap-number.h

use crate::src::base::macros::bit_cast;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::primitive_heap_object::PrimitiveHeapObject;
use crate::src::objects::tagged_field::UnalignedDoubleMember;
use crate::src::utils::boxed_float::Float64;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumber {
    pub base: PrimitiveHeapObject,
    pub value: UnalignedDoubleMember,
}

impl HeapNumber {
    pub const EXPONENT_MASK: u32 = 0x7ff00000;

    pub const MANTISSA_BITS: i32 = 52;

    pub const EXPONENT_BIAS: i32 = 1023;

    pub const EXPONENT_SHIFT: i32 = 20;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHeapNumber {
    pub base: HeapObject,
    pub value: UnalignedDoubleMember,
}

impl UninitializedHeapNumber {
    #[inline]
    pub unsafe fn set_value_as_bits(this: *mut Self, bits: usize) {
        UnalignedDoubleMember::set_value(&raw mut (*this).value, bit_cast::<usize, f64>(&raw const bits));
    }
}

impl HeapNumber {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, value: f64) {
        PrimitiveHeapObject::construct(
            this as *mut PrimitiveHeapObject,
            AllocationWitness::roots(witness).heap_number_map(),
        );
        UnalignedDoubleMember::construct_from_f64(&raw mut (*this).value, value);
    }

    #[inline]
    pub unsafe fn construct_float64(this: *mut Self, witness: *const AllocationWitness, value: Float64) {
        PrimitiveHeapObject::construct(
            this as *mut PrimitiveHeapObject,
            AllocationWitness::roots(witness).heap_number_map(),
        );
        UnalignedDoubleMember::construct(&raw mut (*this).value, value);
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> f64 { UnalignedDoubleMember::value(&raw const (*this).value) }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: f64) {
        UnalignedDoubleMember::set_value(&raw mut (*this).value, value);
    }

    #[inline]
    pub unsafe fn value_as_bits(this: *const Self) -> usize {
        UnalignedDoubleMember::value_as_bits(&raw const (*this).value)
    }

    #[inline]
    pub unsafe fn set_value_as_bits(this: *mut Self, bits: usize) {
        UnalignedDoubleMember::set_value_as_bits(&raw mut (*this).value, bits);
    }
}

impl UninitializedHeapNumber {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        HeapObject::construct(
            this as *mut HeapObject,
            AllocationWitness::roots(witness).uninitialized_heap_number_map(),
        );
        UnalignedDoubleMember::construct_from_f64(&raw mut (*this).value, 0.0);
    }
}
