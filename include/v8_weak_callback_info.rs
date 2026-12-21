// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-weak-callback-info.h

use crate::include::v8_isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use std::marker::PhantomData;

pub const INTERNAL_FIELDS_IN_WEAK_CALLBACK: i32 = 2;

pub const EMBEDDER_FIELDS_IN_WEAK_CALLBACK: i32 = 2;

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo<T, U = T> {
    pub isolate: Ptr<Isolate>,
    pub parameter: Ptr<U>,
    pub callback: Ptr<Option<unsafe fn(*const WeakCallbackInfo<T, U>)>>,
    pub embedder_fields: [Ptr<rt::c_void>; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize],
    pub _of: PhantomData<T>,
}

#[cfg(not(feature = "libv8.so"))]
impl WeakCallbackInfo<(), rt::c_void> {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        parameter: Ptr<rt::c_void>,
        embedder_fields: Ptr<Ptr<rt::c_void>>,
        callback: Ptr<Option<unsafe fn(*const Self)>>,
    ) -> Self {
        let mut this =
            Self { isolate, parameter, callback, embedder_fields: rt::room!([Ptr<rt::c_void>; 2]), _of: PhantomData };
        rt::memcpy_inline(
            this.embedder_fields.p().cast::<rt::c_void>(),
            embedder_fields.cast::<rt::c_void>(),
            size_of::<Ptr<rt::c_void>>() * EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize,
        );
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> WeakCallbackInfo<T, U> {
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn get_parameter(&self) -> Ptr<U> { self.parameter }

    /// When a weak callback is first invoked the embedders _must_ Reset() the
    /// handle which triggered the callback. The handle itself is unusable for
    /// anything else. No other V8 API calls may be called in the first callback.
    /// Additional work requires scheduling a second invocation via
    /// `set_second_pass_callback()` which will be called some time after all the
    /// initial callbacks are processed.
    ///
    /// The second pass callback is prohibited from executing JavaScript. Embedders
    /// should schedule another callback in case this is required.
    #[inline]
    pub unsafe fn set_second_pass_callback(&self, callback: Option<unsafe fn(*const Self)>) {
        *self.callback.m() = callback;
    }
}

/// Weakness type for weak handles.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WeakCallbackType {
    /// Passes a user-defined void* parameter back to the callback.
    Parameter,
    /// Passes the first two internal fields of the object back to the callback.
    InternalFields,
}

impl<T: Copy> WeakCallbackInfo<T> {
    #[inline(always)]
    pub unsafe fn get_internal_field(&self, index: i32) -> Ptr<rt::c_void> {
        *self.embedder_fields.p().cast::<Ptr<rt::c_void>>().offset(index as isize)
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_weak_callback_info.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
