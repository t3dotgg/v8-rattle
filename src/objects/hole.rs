// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/hole.h

use crate::include::v8_internal::KB;
use crate::src::base::build_config::MINIMUM_OS_PAGE_SIZE;
use crate::src::objects::heap_object::HeapObject;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Hole {
    pub base: HeapObject,
    pub payload: [i8; Hole::PAYLOAD_SIZE as usize],
}

rt::derives!(Hole, base: HeapObject);
// Payload should be a multiple of page size.
const _: () = assert!(Hole::PAYLOAD_SIZE % MINIMUM_OS_PAGE_SIZE == 0);

impl Hole {
    /// TODO(leszeks): Make it smaller if able and needed.
    pub const PAYLOAD_SIZE: i32 = 64 * KB;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArgumentsMarker {
    pub base: Hole,
}

rt::derives!(ArgumentsMarker, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockCountersMarker {
    pub base: Hole,
}

rt::derives!(BasicBlockCountersMarker, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExceptionHole {
    pub base: Hole,
}

rt::derives!(ExceptionHole, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableHole {
    pub base: Hole,
}

rt::derives!(HashTableHole, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OptimizedOut {
    pub base: Hole,
}

rt::derives!(OptimizedOut, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseHole {
    pub base: Hole,
}

rt::derives!(PromiseHole, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCellHole {
    pub base: Hole,
}

rt::derives!(PropertyCellHole, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SelfReferenceMarker {
    pub base: Hole,
}

rt::derives!(SelfReferenceMarker, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaleRegister {
    pub base: Hole,
}

rt::derives!(StaleRegister, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TdzHole {
    pub base: Hole,
}

rt::derives!(TdzHole, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TerminationException {
    pub base: Hole,
}

rt::derives!(TerminationException, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TheHole {
    pub base: Hole,
}

rt::derives!(TheHole, base: Hole);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UninitializedHole {
    pub base: Hole,
}

rt::derives!(UninitializedHole, base: Hole);
