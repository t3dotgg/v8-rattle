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
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapNumber {
    pub base: PrimitiveHeapObject,
    pub value: UnalignedDoubleMember,
}

rt::derives!(HeapNumber, base: PrimitiveHeapObject);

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

rt::derives!(UninitializedHeapNumber, base: HeapObject);

impl UninitializedHeapNumber {
    #[inline]
    pub unsafe fn set_value_as_bits(&self, bits: usize) { self.value.set_value(bit_cast::<f64, _>(bits.p())); }
}

impl HeapNumber {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, value: f64) {
        PrimitiveHeapObject::construct(self, witness.roots().heap_number_map());
        self.value.construct_from_f64(value);
    }

    #[inline]
    pub unsafe fn construct_float64(&self, witness: Ptr<AllocationWitness>, value: Float64) {
        PrimitiveHeapObject::construct(self, witness.roots().heap_number_map());
        self.value.construct(value);
    }

    #[inline]
    pub unsafe fn value(&self) -> f64 { self.value.value() }

    pub unsafe fn value_raw(p0: *const Self) -> f64 { (*p0).value() }

    #[inline]
    pub unsafe fn set_value(&self, value: f64) { self.value.set_value(value); }

    #[inline]
    pub unsafe fn value_as_bits(&self) -> usize { self.value.value_as_bits() }

    #[inline]
    pub unsafe fn set_value_as_bits(&self, bits: usize) { self.value.set_value_as_bits(bits); }
}

impl UninitializedHeapNumber {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        HeapObject::construct(self, witness.roots().uninitialized_heap_number_map());
        self.value.construct_from_f64(0.0);
    }
}
