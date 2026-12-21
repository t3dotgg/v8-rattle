// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-snapshot.h
// What libv8.so has in another form than include/v8_snapshot.rs, or alone.

use super::*;

/// Callback and supporting data used in SnapshotCreator to implement embedder
/// logic to serialize internal fields of v8::Objects.
/// Internal fields that directly reference V8 objects are serialized without
/// calling this callback. Internal fields that contain aligned pointers are
/// serialized by this callback if it returns non-zero result. Otherwise it is
/// serialized verbatim.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeInternalFieldsCallback {
    pub callback: Option<unsafe extern "C" fn(u64, i32, *mut rt::c_void) -> rt::Words<u64, u64>>,
    pub data: Ptr<rt::c_void>,
}

impl SerializeInternalFieldsCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe extern "C" fn(u64, i32, *mut rt::c_void) -> rt::Words<u64, u64>>,
        data_arg: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

/// Similar to SerializeInternalFieldsCallback, but works with the embedder data
/// in a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeContextDataCallback {
    pub callback: Option<unsafe extern "C" fn(u64, i32, *mut rt::c_void) -> rt::Words<u64, u64>>,
    pub data: Ptr<rt::c_void>,
}

impl SerializeContextDataCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe extern "C" fn(u64, i32, *mut rt::c_void) -> rt::Words<u64, u64>>,
        data_arg: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

/// Similar to `SerializeInternalFieldsCallback`, but is used exclusively to
/// serialize API wrappers. The pointers for API wrappers always point into the
/// CppHeap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeAPIWrapperCallback {
    pub callback: Option<unsafe extern "C" fn(u64, *mut rt::c_void, *mut rt::c_void) -> rt::Words<u64, u64>>,
    pub data: Ptr<rt::c_void>,
}

impl SerializeAPIWrapperCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe extern "C" fn(u64, *mut rt::c_void, *mut rt::c_void) -> rt::Words<u64, u64>>,
        data: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback: function, data }
    }
}

/// Callback and supporting data used to implement embedder logic to deserialize
/// internal fields of v8::Objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeInternalFieldsCallback {
    pub callback: Option<unsafe extern "C" fn(u64, i32, rt::Words<u64, u64>, *mut rt::c_void)>,
    pub data: Ptr<rt::c_void>,
}

impl DeserializeInternalFieldsCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe extern "C" fn(u64, i32, rt::Words<u64, u64>, *mut rt::c_void)>,
        data_arg: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

/// Similar to DeserializeInternalFieldsCallback, but works with the embedder
/// data in a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeContextDataCallback {
    pub callback: Option<unsafe extern "C" fn(u64, i32, rt::Words<u64, u64>, *mut rt::c_void)>,
    pub data: Ptr<rt::c_void>,
}

impl DeserializeContextDataCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe extern "C" fn(u64, i32, rt::Words<u64, u64>, *mut rt::c_void)>,
        data_arg: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeAPIWrapperCallback {
    pub callback: Option<unsafe extern "C" fn(u64, rt::Words<u64, u64>, *mut rt::c_void)>,
    pub data: Ptr<rt::c_void>,
}

impl DeserializeAPIWrapperCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe extern "C" fn(u64, rt::Words<u64, u64>, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback: function, data }
    }
}

impl FunctionCodeHandling {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Clear as i32 || number > Self::Keep as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
