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

/// *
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

impl SerializeInternalFieldsCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, *mut rt::c_void) -> StartupData>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

/// *
/// Similar to SerializeInternalFieldsCallback, but works with the embedder data
/// in a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeContextDataCallback {
    pub callback: Option<unsafe fn(usize, i32, *mut rt::c_void) -> StartupData>,
    pub data: *mut rt::c_void,
}

impl SerializeContextDataCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, *mut rt::c_void) -> StartupData>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

/// *
/// Similar to `SerializeInternalFieldsCallback`, but is used exclusively to
/// serialize API wrappers. The pointers for API wrappers always point into the
/// CppHeap.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SerializeAPIWrapperCallback {
    pub callback: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void) -> StartupData>,
    pub data: *mut rt::c_void,
}

impl SerializeAPIWrapperCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, *mut rt::c_void, *mut rt::c_void) -> StartupData>,
        data: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data }
    }
}

/// *
/// Callback and supporting data used to implement embedder logic to deserialize
/// internal fields of v8::Objects.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeInternalFieldsCallback {
    pub callback: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl DeserializeInternalFieldsCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

/// *
/// Similar to DeserializeInternalFieldsCallback, but works with the embedder
/// data in a v8::Context.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeContextDataCallback {
    pub callback: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl DeserializeContextDataCallback {
    #[inline]
    pub unsafe fn new(
        function: Option<unsafe fn(usize, i32, StartupData, *mut rt::c_void)>,
        data_arg: *mut rt::c_void,
    ) -> Self {
        Self { callback: function, data: data_arg }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeAPIWrapperCallback {
    pub callback: Option<unsafe fn(usize, StartupData, *mut rt::c_void)>,
    pub data: *mut rt::c_void,
}

impl DeserializeAPIWrapperCallback {
    #[inline]
    pub unsafe fn new(function: Option<unsafe fn(usize, StartupData, *mut rt::c_void)>, data: *mut rt::c_void) -> Self {
        Self { callback: function, data }
    }
}

/// *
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

impl rt::Destroy for SnapshotCreator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SnapshotCreator) { SnapshotCreator::dtor(this) }
}

pub type SnapshotCreator_FunctionCodeHandling = i32;
pub mod snapshot_creator_function_code_handling {
    pub const kClear: i32 = 0;
    pub const kKeep: i32 = 1;
}

impl SnapshotCreator {
    /// *
    /// Attach arbitrary V8::Data to the context snapshot, which can be retrieved
    /// via Context::GetDataFromSnapshotOnce after deserialization. This data does
    /// not survive when a new snapshot is created from an existing snapshot.
    /// \returns the index for retrieval.
    #[inline(always)]
    pub unsafe fn AddData_Local_Context_T_291<T: Copy>(
        this: *mut Self,
        context: Local<Context>,
        object: Local<T>,
    ) -> usize {
        Self::AddData_Local_Context_usize(
            this,
            context,
            ValueHelper::ValueAsAddress::<T>(Local::<T>::op_deref(&raw const object)),
        )
    }

    /// *
    /// Attach arbitrary V8::Data to the isolate snapshot, which can be retrieved
    /// via Isolate::GetDataFromSnapshotOnce after deserialization. This data does
    /// not survive when a new snapshot is created from an existing snapshot.
    /// \returns the index for retrieval.
    #[inline(always)]
    pub unsafe fn AddData_T<T: Copy>(this: *mut Self, object: Local<T>) -> usize {
        Self::AddData(this, ValueHelper::ValueAsAddress::<T>(Local::<T>::op_deref(&raw const object)))
    }
}
