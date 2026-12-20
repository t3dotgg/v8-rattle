// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-weak-callback-info.h

use crate::include::v8_isolate::Isolate;
use crate::src::inspector::inspected_context::InspectedContext_WeakCallbackData;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::profiler::allocation_tracker::AllocationTracker_ScriptData;
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfiler_Sample;

pub const kInternalFieldsInWeakCallback: i32 = 2;

pub const kEmbedderFieldsInWeakCallback: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_isize {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut isize,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_isize)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_ScriptData {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut AllocationTracker_ScriptData,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_ScriptData)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_Sample {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut SamplingHeapProfiler_Sample,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_Sample)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_WeakCallbackData {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut InspectedContext_WeakCallbackData,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_WeakCallbackData)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_V8DebuggerScript {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut V8DebuggerScript,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_V8DebuggerScript)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_void {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut rt::c_void,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_void)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

impl WeakCallbackInfo_void {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        parameter: *mut rt::c_void,
        embedder_fields: *mut *mut rt::c_void,
        callback: *mut Option<unsafe fn(*const Self)>,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            parameter_: parameter,
            callback_: callback,
            embedder_fields_: rt::room!([*mut rt::c_void; 2]),
        };
        rt::memcpy_inline(
            &raw mut this.embedder_fields_ as *mut rt::c_void,
            embedder_fields as *const rt::c_void,
            size_of::<*mut rt::c_void>() * kEmbedderFieldsInWeakCallback as usize,
        );
        this
    }
}

impl WeakCallbackInfo_isize {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl WeakCallbackInfo_Sample {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl WeakCallbackInfo_WeakCallbackData {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl WeakCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl WeakCallbackInfo_isize {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut isize { (*this).parameter_ }
}

impl WeakCallbackInfo_ScriptData {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut AllocationTracker_ScriptData { (*this).parameter_ }
}

impl WeakCallbackInfo_Sample {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut SamplingHeapProfiler_Sample { (*this).parameter_ }
}

impl WeakCallbackInfo_WeakCallbackData {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut InspectedContext_WeakCallbackData { (*this).parameter_ }
}

impl WeakCallbackInfo_V8DebuggerScript {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut V8DebuggerScript { (*this).parameter_ }
}

impl WeakCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut rt::c_void { (*this).parameter_ }

    // *
    // When a weak callback is first invoked the embedders _must_ Reset() the
    // handle which triggered the callback. The handle itself is unusable for
    // anything else. No other V8 API calls may be called in the first callback.
    // Additional work requires scheduling a second invocation via
    // `SetSecondPassCallback()` which will be called some time after all the
    // initial callbacks are processed.
    //
    // The second pass callback is prohibited from executing JavaScript. Embedders
    // should schedule another callback in case this is required.
    #[inline]
    pub unsafe fn SetSecondPassCallback(this: *const Self, callback: Option<unsafe fn(*const Self)>) {
        *(*this).callback_ = callback;
    }
}

// *
// Weakness type for weak handles.
pub type WeakCallbackType = i32;
pub mod weak_callback_type {
    pub const kParameter: i32 = 0;
    pub const kInternalFields: i32 = 1;
}
