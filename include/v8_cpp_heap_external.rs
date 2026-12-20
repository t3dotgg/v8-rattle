// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-cpp-heap-external.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_CppHeapExternal;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::src::copies::include::v8_internal::CppHeapPointerTagRange;
use crate::src::inspector::v8_console::{V8Console, V8Console_CommandLineAPIData, V8Console_CommandLineAPIScope_Data};

// *
// A JavaScript value that wraps a `cppgc::GarbageCollected<T>` object allocated
// on the managed C++ heap (CppHeap). This type of value is mainly used to
// associate C++ data structures which aren't exposed to JavaScript with
// JavaScript objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapExternal {
    pub _empty: u8,
}

impl CppHeapExternal {
    #[inline]
    pub unsafe fn New_CommandLineAPIData(
        isolate: *mut Isolate,
        value: *mut V8Console_CommandLineAPIData,
        tag: CppHeapPointerTag,
    ) -> Local_CppHeapExternal {
        Self::NewImpl(isolate, value as *mut rt::c_void, tag)
    }

    #[inline]
    pub unsafe fn New_Data(
        isolate: *mut Isolate,
        value: *mut V8Console_CommandLineAPIScope_Data,
        tag: CppHeapPointerTag,
    ) -> Local_CppHeapExternal {
        Self::NewImpl(isolate, value as *mut rt::c_void, tag)
    }

    #[inline]
    pub unsafe fn New_V8Console(
        isolate: *mut Isolate,
        value: *mut V8Console,
        tag: CppHeapPointerTag,
    ) -> Local_CppHeapExternal {
        Self::NewImpl(isolate, value as *mut rt::c_void, tag)
    }

    #[inline]
    pub unsafe fn Value_CommandLineAPIData(
        this: *const Self,
        isolate: *mut Isolate,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut V8Console_CommandLineAPIData {
        Self::ValueImpl(this, isolate, tag_range) as *mut V8Console_CommandLineAPIData
    }

    #[inline]
    pub unsafe fn Value_Data(
        this: *const Self,
        isolate: *mut Isolate,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut V8Console_CommandLineAPIScope_Data {
        Self::ValueImpl(this, isolate, tag_range) as *mut V8Console_CommandLineAPIScope_Data
    }

    #[inline]
    pub unsafe fn Value_V8Console(
        this: *const Self,
        isolate: *mut Isolate,
        tag_range: CppHeapPointerTagRange,
    ) -> *mut V8Console {
        Self::ValueImpl(this, isolate, tag_range) as *mut V8Console
    }
}
