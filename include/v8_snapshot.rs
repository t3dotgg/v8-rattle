// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-snapshot.h

use crate::include::v8_context::Context;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_local_handle::Local;
use crate::src::snapshot::snapshot::SnapshotCreatorImpl;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartupData {
    pub data: *const i8,
    pub raw_size: i32,
}

#[cfg(not(feature = "libv8.so"))]
/// Callback and supporting data used in SnapshotCreator to implement embedder
/// logic to serialize internal fields of v8::Objects.
/// Internal fields that directly reference V8 objects are serialized without
/// calling this callback. Internal fields that contain aligned pointers are
/// serialized by this callback if it returns non-zero result. Otherwise it is
/// serialized verbatim.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeInternalFieldsCallback {
    pub callback: Option<unsafe fn(usize, i32, *mut rt::c_void) -> StartupData>,
    pub data: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
impl SerializeInternalFieldsCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, *mut rt::c_void) -> StartupData>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Similar to SerializeInternalFieldsCallback, but works with the embedder data
/// in a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeContextDataCallback {
    pub callback: Option<unsafe fn(usize, i32, *mut rt::c_void) -> StartupData>,
    pub data: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
impl SerializeContextDataCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, *mut rt::c_void) -> StartupData>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Similar to `SerializeInternalFieldsCallback`, but is used exclusively to
/// serialize API wrappers. The pointers for API wrappers always point into the
/// CppHeap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeAPIWrapperCallback {
    pub callback: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void) -> StartupData>,
    pub data: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
impl SerializeAPIWrapperCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void) -> StartupData>,
        data: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data }
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Callback and supporting data used to implement embedder logic to deserialize
/// internal fields of v8::Objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeInternalFieldsCallback {
    pub callback: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
impl DeserializeInternalFieldsCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

#[cfg(not(feature = "libv8.so"))]
/// Similar to DeserializeInternalFieldsCallback, but works with the embedder
/// data in a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeContextDataCallback {
    pub callback: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
impl DeserializeContextDataCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeAPIWrapperCallback {
    pub callback: Option<unsafe fn(usize, StartupData, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

#[cfg(not(feature = "libv8.so"))]
impl DeserializeAPIWrapperCallback {
    #[inline]
    pub unsafe fn new(function: Option<unsafe fn(usize, StartupData, *mut rt::c_void)>, data: *mut rt::c_void) -> Self {
        Self { callback: function, data }
    }
}

/// Helper class to create a snapshot data blob.
///
/// The Isolate used by a SnapshotCreator is owned by it, and will be entered
/// and exited by the constructor and destructor, respectively; The destructor
/// will also destroy the Isolate. Experimental language features, including
/// those available by default, are not available while creating a snapshot.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SnapshotCreator {
    pub impl_: *mut SnapshotCreatorImpl,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionCodeHandling {
    Clear,
    Keep,
}

impl rt::Destroy for SnapshotCreator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotCreator) { SnapshotCreator::destroy(this) }
}

impl SnapshotCreator {
    /// Attach arbitrary V8::Data to the context snapshot, which can be retrieved
    /// via Context::get_data_from_snapshot_once after deserialization. This data does
    /// not survive when a new snapshot is created from an existing snapshot.
    /// \returns the index for retrieval.
    #[inline(always)]
    pub unsafe fn add_data_context<T: Copy>(this: *mut Self, context: Local<Context>, object: Local<T>) -> usize {
        Self::add_data_context_usize(
            this,
            context,
            ValueHelper::value_as_address::<T>(Local::<T>::deref(&raw const object)),
        )
    }

    /// Attach arbitrary V8::Data to the isolate snapshot, which can be retrieved
    /// via Isolate::get_data_from_snapshot_once after deserialization. This data does
    /// not survive when a new snapshot is created from an existing snapshot.
    /// \returns the index for retrieval.
    #[inline(always)]
    pub unsafe fn add_data<T: Copy>(this: *mut Self, object: Local<T>) -> usize {
        Self::add_data_usize(this, ValueHelper::value_as_address::<T>(Local::<T>::deref(&raw const object)))
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_snapshot.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
