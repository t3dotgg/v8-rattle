// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-base-inl.h

use crate::src::common::globals::{AllocationHint, kTaggedAligned};
use crate::src::copies::lib::__optional::optional::optional_08e4;
use crate::src::handles::handles::{Handle_HeapNumber, handle_HeapNumber};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::utils::boxed_float::Float64;

impl FactoryBase_Factory {
    #[inline]
    pub unsafe fn NewHeapNumber_4(this: *mut Self, value: f64) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            4,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let mut publish_guard = optional_08e4::new();
        let _publish_guard = rt::guard(&raw mut publish_guard);
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor(p_1, &raw const witness, value);
        handle_HeapNumber(p_1, Self::isolate(this))
    }

    #[inline]
    pub unsafe fn NewHeapNumberFromBits_4(this: *mut Self, bits: usize) -> Handle_HeapNumber {
        let mut witness = rt::room!(AllocationWitness);
        Self::AllocateWithWitness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            4,
            kTaggedAligned,
            AllocationHint::new(),
        );
        let p_1 = HeapObject::op_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::ctor_Float64(p_1, &raw const witness, Float64::FromBits(bits));
        handle_HeapNumber(p_1, Self::isolate(this))
    }
}
