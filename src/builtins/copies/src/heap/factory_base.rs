// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-base-inl.h

use crate::lib::optional::{OptionalMoveBaseSharedObjectConditionalSafePublishGuard, optional_2};
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType};
use crate::src::handles::handles::{Handle, handle_ptr};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::objects::SharedObjectConditionalSafePublishGuard;

impl FactoryBase<Factory> {
    #[inline]
    pub unsafe fn new_heap_number_read_only(this: *mut Self, value: f64) -> Handle<HeapNumber> {
        let mut witness = rt::room!(AllocationWitness);
        Self::allocate_with_witness(
            &raw mut witness,
            this,
            size_of::<HeapNumber>() as i32,
            AllocationType::ReadOnly,
            AllocationAlignment::TaggedAligned,
            AllocationHint::new(),
        );
        rt::scoped!(optional_2<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>, publish_guard = optional_2::<SharedObjectConditionalSafePublishGuard, OptionalMoveBaseSharedObjectConditionalSafePublishGuard>::new());
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), &raw const witness) as *mut HeapNumber;
        HeapNumber::construct(p, &raw const witness, value);
        handle_ptr::<HeapNumber>(p, Self::isolate(this))
    }
}
