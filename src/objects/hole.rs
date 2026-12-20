// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/hole.h

use crate::include::v8_internal::KB;
use crate::src::base::build_config::kMinimumOSPageSize;
use crate::src::objects::heap_object::HeapObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hole {
    pub base: HeapObject,
    pub payload_: [i8; Hole::kPayloadSize as usize],
}
// Payload should be a multiple of page size.
const _: () = assert!(Hole::kPayloadSize % kMinimumOSPageSize == 0);

impl Hole {
    /// TODO(leszeks): Make it smaller if able and needed.
    pub const kPayloadSize: i32 = 64 * KB;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentsMarker {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCountersMarker {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionHole {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableHole {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedOut {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseHole {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellHole {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelfReferenceMarker {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaleRegister {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TdzHole {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminationException {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TheHole {
    pub base: Hole,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHole {
    pub base: Hole,
}
