// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-result.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kSystemPointerSize;
use crate::src::objects::casting::{
    Cast_HeapObject_HeapObject_Tagged, internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15,
};
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

pub type AllocationOrigin = i32;
pub mod allocation_origin {
    pub const kGeneratedCode: i32 = 0;
    pub const kRuntime: i32 = 1;
    pub const kGC: i32 = 2;
    pub const kFirstAllocationOrigin: i32 = kGeneratedCode;
    pub const kLastAllocationOrigin: i32 = kGC;
    pub const kNumberOfAllocationOrigins: i32 = kLastAllocationOrigin + 1;
}

/// The result of an allocation attempt. Either represents a successful
/// allocation that can be turned into an object or a failed attempt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResult {
    pub object_: Tagged_HeapObject,
}

impl AllocationResult {
    #[inline]
    pub unsafe fn Failure() -> Self { Self::new() }

    #[inline]
    pub unsafe fn FromObject(heap_object: Tagged_HeapObject) -> Self { Self::new_Tagged_HeapObject(heap_object) }

    /// Empty constructor creates a failed result. The callsite determines which
    /// GC to invoke based on the requested allocation.
    #[inline]
    pub unsafe fn new() -> Self { Self { object_: Tagged_HeapObject::new() } }

    #[inline]
    pub unsafe fn IsFailure(self) -> bool { self.object_.is_null() }

    #[inline]
    pub unsafe fn To<T: Copy>(self, obj: *mut internal_Tagged_c3d49<T>) -> bool {
        if self.IsFailure() {
            return false;
        }
        *obj = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<T>(
            self.object_,
            SourceLocation::CurrentIfDebug(),
        );
        true
    }

    #[inline]
    pub unsafe fn To_HeapObject(self, obj: *mut Tagged_HeapObject) -> bool {
        if self.IsFailure() {
            return false;
        }
        *obj = Cast_HeapObject_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug());
        true
    }

    #[inline]
    pub unsafe fn ToObjectChecked(self) -> Tagged_HeapObject {
        rt::check!(!self.IsFailure(), V8_Fatal, c"!IsFailure()");
        Cast_HeapObject_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ToObject(self) -> Tagged_HeapObject {
        Cast_HeapObject_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn ToAddress(self) -> usize {
        Cast_HeapObject_HeapObject_Tagged(self.object_, SourceLocation::CurrentIfDebug()).address()
    }

    #[inline]
    pub unsafe fn new_Tagged_HeapObject(heap_object: Tagged_HeapObject) -> Self { Self { object_: heap_object } }
}

const _: () = assert!(size_of::<AllocationResult>() == kSystemPointerSize as usize);
