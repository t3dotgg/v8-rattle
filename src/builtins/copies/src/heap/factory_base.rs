// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-base-inl.h

use crate::lib::optional::OptionalSharedObjectConditionalSafePublishGuard;
use crate::src::common::globals::{AllocationAlignment, AllocationHint, AllocationType};
use crate::src::handles::handles::{Handle_2, handle_ptr};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use rt::{Place as _, Ptr, Text as _};

impl FactoryBase<Factory> {
    #[inline]
    pub unsafe fn new_heap_number_read_only(&self, value: f64) -> Handle_2<HeapNumber> {
        rt::local!(AllocationWitness, mut witness = self.allocate_with_witness(size_of::<HeapNumber>() as i32, AllocationType::ReadOnly, AllocationAlignment::TaggedAligned, AllocationHint::new()));
        rt::scoped!(
            OptionalSharedObjectConditionalSafePublishGuard,
            publish_guard = OptionalSharedObjectConditionalSafePublishGuard::new()
        );
        let p = HeapObject::operator_new(size_of::<HeapNumber>(), witness.p()).cast::<HeapNumber>();
        p.construct(witness.p(), value);
        handle_ptr(p, self.isolate())
    }
}
