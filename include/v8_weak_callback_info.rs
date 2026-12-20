// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-weak-callback-info.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Persistent;

pub const kInternalFieldsInWeakCallback: i32 = 2;

pub const kEmbedderFieldsInWeakCallback: i32 = 2;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo<T, U> {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut U,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo<T, U>)>,
    pub embedder_fields_: [*mut rt::c_void; kEmbedderFieldsInWeakCallback as usize],
    pub _of: std::marker::PhantomData<T>,
}

pub type WeakCallbackInfo_Persistent_Object = WeakCallbackInfo<Persistent<Object>, Persistent<Object>>;

impl WeakCallbackInfo<(), rt::c_void> {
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
            _of: std::marker::PhantomData,
        };
        rt::memcpy_inline(
            &raw mut this.embedder_fields_ as *mut rt::c_void,
            embedder_fields as *const rt::c_void,
            size_of::<*mut rt::c_void>() * kEmbedderFieldsInWeakCallback as usize,
        );
        this
    }
}

impl<T: Copy, U: Copy> WeakCallbackInfo<T, U> {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut U { (*this).parameter_ }

    /// *
    /// When a weak callback is first invoked the embedders _must_ Reset() the
    /// handle which triggered the callback. The handle itself is unusable for
    /// anything else. No other V8 API calls may be called in the first callback.
    /// Additional work requires scheduling a second invocation via
    /// `SetSecondPassCallback()` which will be called some time after all the
    /// initial callbacks are processed.
    ///
    /// The second pass callback is prohibited from executing JavaScript. Embedders
    /// should schedule another callback in case this is required.
    #[inline]
    pub unsafe fn SetSecondPassCallback(this: *const Self, callback: Option<unsafe fn(*const Self)>) {
        *(*this).callback_ = callback;
    }
}

/// *
/// Weakness type for weak handles.
pub type WeakCallbackType = i32;
pub mod weak_callback_type {
    /// *
    /// Passes a user-defined void* parameter back to the callback.
    pub const kParameter: i32 = 0;
    /// *
    /// Passes the first two internal fields of the object back to the callback.
    pub const kInternalFields: i32 = 1;
}

impl<T: Copy> WeakCallbackInfo<T, T> {
    #[inline(always)]
    pub unsafe fn GetInternalField(this: *const Self, index: i32) -> *mut rt::c_void {
        *(&raw const (*this).embedder_fields_ as *const *mut rt::c_void).offset(index as isize)
    }
}
