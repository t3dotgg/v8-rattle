// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/cpp-heap-external-object.h

use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapExternalObject {
    pub base: HeapObject,
    pub cpp_heap_wrappable: CppHeapPointerMember,
}

rt::derives!(CppHeapExternalObject, base: HeapObject);

impl CppHeapExternalObject {
    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;
}
