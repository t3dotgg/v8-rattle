// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-weak-callback-info.h

use crate::include::v8_isolate::Isolate;
use crate::test_::cctest::test_api::{
    FlagAndPersistent, PhantomStdMapTraits_i32_Object_WeakCallbackDataType, TwoPassCallbackData,
    WeakCallCounterAndPersistent_Value,
};
use crate::test_::cctest::test_heap_profiler::TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData;
use crate::test_::shared::copies::include::v8_persistent_handle::Persistent_Object;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_WeakCallbackDataType {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut PhantomStdMapTraits_i32_Object_WeakCallbackDataType,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_WeakCallbackDataType)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_TwoPassCallbackData {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut TwoPassCallbackData,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_TwoPassCallbackData)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_FlagAndPersistent {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut FlagAndPersistent,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_FlagAndPersistent)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_ac86 {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut WeakCallCounterAndPersistent_Value,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_ac86)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_WeakData {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_WeakData)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_Persistent_Object {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut Persistent_Object,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_Persistent_Object)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

impl WeakCallbackInfo_TwoPassCallbackData {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl WeakCallbackInfo_Persistent_Object {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }
}

impl WeakCallbackInfo_WeakCallbackDataType {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut PhantomStdMapTraits_i32_Object_WeakCallbackDataType {
        (*this).parameter_
    }
}

impl WeakCallbackInfo_TwoPassCallbackData {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut TwoPassCallbackData { (*this).parameter_ }
}

impl WeakCallbackInfo_FlagAndPersistent {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut FlagAndPersistent { (*this).parameter_ }
}

impl WeakCallbackInfo_ac86 {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut WeakCallCounterAndPersistent_Value { (*this).parameter_ }
}

impl WeakCallbackInfo_WeakData {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut TestHeapSnapshotDeleteDuringTakeSnapshot_WeakData {
        (*this).parameter_
    }
}

impl WeakCallbackInfo_Persistent_Object {
    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut Persistent_Object { (*this).parameter_ }
}

impl WeakCallbackInfo_WeakCallbackDataType {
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

impl WeakCallbackInfo_TwoPassCallbackData {
    #[inline]
    pub unsafe fn SetSecondPassCallback(this: *const Self, callback: Option<unsafe fn(*const Self)>) {
        *(*this).callback_ = callback;
    }
}

impl WeakCallbackInfo_FlagAndPersistent {
    #[inline]
    pub unsafe fn SetSecondPassCallback(this: *const Self, callback: Option<unsafe fn(*const Self)>) {
        *(*this).callback_ = callback;
    }
}

impl WeakCallbackInfo_Persistent_Object {
    #[inline]
    pub unsafe fn SetSecondPassCallback(this: *const Self, callback: Option<unsafe fn(*const Self)>) {
        *(*this).callback_ = callback;
    }
}

impl WeakCallbackInfo_WeakCallbackDataType {
    #[inline(always)]
    pub unsafe fn GetInternalField(this: *const Self, index: i32) -> *mut rt::c_void {
        *(&raw const (*this).embedder_fields_ as *const *mut rt::c_void).offset(index as isize)
    }
}

impl WeakCallbackInfo_Persistent_Object {
    #[inline(always)]
    pub unsafe fn GetInternalField(this: *const Self, index: i32) -> *mut rt::c_void {
        *(&raw const (*this).embedder_fields_ as *const *mut rt::c_void).offset(index as isize)
    }
}
