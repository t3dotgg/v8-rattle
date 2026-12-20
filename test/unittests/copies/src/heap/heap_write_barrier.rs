// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-write-barrier-inl.h

use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::compressed_slots::{CompressedHeapObjectSlot, CompressedMaybeObjectSlot};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_JSObject};

impl WriteBarrier {
    // static
    #[inline]
    pub unsafe fn ForValue_JSObject_Tagged_HeapObject(
        host: Tagged_HeapObject,
        slot: CompressedMaybeObjectSlot,
        value: Tagged_JSObject,
        mode: WriteBarrierMode,
    ) {
        if Self::IsSkipWriteBarrierMode(mode) {
            return;
        }
        let mut value_object = Tagged_HeapObject::new();
        if !value.base.base.GetHeapObject_Tagged_HeapObject_ptr_const(&raw mut value_object) {
            return;
        }
        Self::CombinedWriteBarrierInternal(
            host,
            CompressedHeapObjectSlot::new_CompressedMaybeObjectSlot(slot.base),
            value_object,
            mode,
        );
    }
}
