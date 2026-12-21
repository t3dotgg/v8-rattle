// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-macros.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

macro_rules! field_addr {
    ($p:expr, $offset:expr) => {
        $p.ptr().wrapping_add($offset).wrapping_sub(crate::include::v8_internal::HEAP_OBJECT_TAG as usize)
    };
}
pub(crate) use field_addr;

macro_rules! write_barrier {
    ($object:expr, $offset:expr, $value:expr) => {
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        crate::src::heap::heap_write_barrier::WriteBarrier::for_value_object(
            $object,
            $object.raw_maybe_weak_field($offset),
            $value,
            crate::src::objects::objects::WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    };
}
pub(crate) use write_barrier;
