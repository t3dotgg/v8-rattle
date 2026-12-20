// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/allocation-result.h

use crate::src::base::logging::check;
use crate::src::common::globals::SYSTEM_POINTER_SIZE;
use crate::src::objects::casting::{New, cast};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::tagged::TaggedHeapObject;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationOrigin {
    GeneratedCode = 0,
    Runtime = 1,
    GC = 2,
    NumberOfAllocationOrigins,
}

impl AllocationOrigin {
    pub const FIRST_ALLOCATION_ORIGIN: Self = Self::GeneratedCode;

    pub const LAST_ALLOCATION_ORIGIN: Self = Self::GC;
}

impl AllocationOrigin {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::GeneratedCode as i32 || number > Self::NumberOfAllocationOrigins as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// The result of an allocation attempt. Either represents a successful
/// allocation that can be turned into an object or a failed attempt.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationResult {
    pub object: TaggedHeapObject,
}

impl AllocationResult {
    #[inline]
    pub unsafe fn failure() -> Self { Self::new() }

    #[inline]
    pub unsafe fn from_object(heap_object: TaggedHeapObject) -> Self { Self::with_heap_object(heap_object) }

    /// Empty constructor creates a failed result. The callsite determines which
    /// GC to invoke based on the requested allocation.
    #[inline]
    pub unsafe fn new() -> Self { Self { object: TaggedHeapObject::new() } }

    #[inline]
    pub unsafe fn is_failure(self) -> bool { self.object.is_null() }

    #[inline]
    pub unsafe fn to<T: Copy, T_2: Copy>(self, obj: *mut T) -> bool
    where
        T: New<usize>,
    {
        if self.is_failure() {
            return false;
        }
        *obj = cast::<TaggedHeapObject, T, T_2, HeapObject>(self.object);
        true
    }

    #[inline]
    pub unsafe fn to_object_checked(self) -> TaggedHeapObject {
        check!(!self.is_failure(), c"!IsFailure()");
        cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject>(self.object)
    }

    #[inline]
    pub unsafe fn to_object(self) -> TaggedHeapObject {
        cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject>(self.object)
    }

    #[inline]
    pub unsafe fn to_address(self) -> usize {
        cast::<TaggedHeapObject, TaggedHeapObject, HeapObject, HeapObject>(self.object).address()
    }

    #[inline]
    pub unsafe fn with_heap_object(heap_object: TaggedHeapObject) -> Self { Self { object: heap_object } }
}

const _: () = assert!(size_of::<AllocationResult>() == SYSTEM_POINTER_SIZE as usize);
