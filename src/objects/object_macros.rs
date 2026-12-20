// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-macros.h

macro_rules! field_addr {
    ($p:expr, $offset:expr) => {
        crate::src::objects::heap_object::HeapObject::ptr(
            $p.arrow() as *const crate::src::objects::heap_object::HeapObject
        )
        .wrapping_add($offset)
        .wrapping_sub(crate::include::v8_internal::HEAP_OBJECT_TAG as usize)
    };
}
pub(crate) use field_addr;

macro_rules! write_barrier {
    ($object:expr, $offset:expr, $value:expr) => {
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        crate::src::heap::heap_write_barrier::WriteBarrier::for_value_object(
            $object,
            crate::src::objects::heap_object::HeapObject::raw_maybe_weak_field($object.arrow(), $offset),
            $value,
            crate::src::objects::objects::WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    };
}
pub(crate) use write_barrier;
