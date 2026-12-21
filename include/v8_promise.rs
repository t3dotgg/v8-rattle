// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-promise.h

use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_value::Value;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

// Defined using gn arg `v8_promise_internal_field_count`.

/// An instance of the built-in Promise constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Promise {
    pub _empty: u8,
}

/// State of the promise. Each value corresponds to one of the possible values
/// of the [[PromiseState]] field.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromiseState {
    Pending,
    Fulfilled,
    Rejected,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseResolver {
    pub _empty: u8,
}

impl PromiseState {
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Rejected as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl Promise {
    pub const EMBEDDER_FIELD_COUNT: i32 = 0;
}

rt::derives!(Promise as Object);

impl PromiseHookType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Init as i32 || number > Self::After as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromiseHookType {
    Init,
    Resolve,
    Before,
    After,
}

/// --- Promise Reject Callback ---
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PromiseRejectEvent {
    PromiseRejectWithNoHandler = 0,
    PromiseHandlerAddedAfterReject = 1,
    DeprecatedPromiseRejectAfterResolved = 2,
    DeprecatedPromiseResolveAfterResolved = 3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseRejectMessage {
    pub promise: Local<Promise>,
    pub event: PromiseRejectEvent,
    pub value: Local<Value>,
}

impl PromiseRejectMessage {
    #[inline]
    pub unsafe fn new(promise: Local<Promise>, event: PromiseRejectEvent, value: Local<Value>) -> Self {
        Self { promise, event, value }
    }

    #[inline(always)]
    pub unsafe fn get_promise(&self) -> Local<Promise> { self.promise }

    #[inline(always)]
    pub unsafe fn get_event(&self) -> PromiseRejectEvent { self.event }

    #[inline(always)]
    pub unsafe fn get_value(&self) -> Local<Value> { self.value }
}
