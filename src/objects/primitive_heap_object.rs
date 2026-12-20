// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/primitive-heap-object.h

use crate::src::objects::heap_object::HeapObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrimitiveHeapObject {
    pub base: HeapObject,
}

const _: () = assert!(size_of::<PrimitiveHeapObject>() == size_of::<HeapObject>());
