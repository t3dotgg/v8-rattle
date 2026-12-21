// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/primitive-heap-object.h

use crate::src::objects::heap_object::HeapObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveHeapObject {
    pub base: HeapObject,
}

rt::derives!(PrimitiveHeapObject, base: HeapObject);

const _: () = assert!(size_of::<PrimitiveHeapObject>() == size_of::<HeapObject>());
