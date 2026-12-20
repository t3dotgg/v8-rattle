// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-promise.h

use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;

// Defined using gn arg `v8_promise_internal_field_count`.

/// *
/// An instance of the built-in Promise constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Promise {
    pub _empty: u8,
}

/// *
/// State of the promise. Each value corresponds to one of the possible values
/// of the [[PromiseState]] field.
pub type Promise_PromiseState = u32;
impl Promise {
    pub const kPending: Promise_PromiseState = 0;
    pub const kFulfilled: Promise_PromiseState = 1;
    pub const kRejected: Promise_PromiseState = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Promise_Resolver {
    pub _empty: u8,
}

impl Promise {
    pub const kEmbedderFieldCount: i32 = 0;
}

/// *
/// PromiseHook with type kInit is called when a new promise is
/// created. When a new promise is created as part of the chain in the
/// case of Promise.then or in the intermediate promises created by
/// Promise.{race, all}/AsyncFunctionAwait, we pass the parent promise
/// otherwise we pass undefined.
///
/// PromiseHook with type kResolve is called at the beginning of
/// resolve or reject function defined by CreateResolvingFunctions.
///
/// PromiseHook with type kBefore is called at the beginning of the
/// PromiseReactionJob.
///
/// PromiseHook with type kAfter is called right at the end of the
/// PromiseReactionJob.
pub type PromiseHookType = i32;
pub mod promise_hook_type {
    pub const kInit: i32 = 0;
    pub const kResolve: i32 = 1;
    pub const kBefore: i32 = 2;
    pub const kAfter: i32 = 3;
}

/// --- Promise Reject Callback ---
pub type PromiseRejectEvent = u32;
pub const kPromiseRejectWithNoHandler: PromiseRejectEvent = 0;
pub const kPromiseHandlerAddedAfterReject: PromiseRejectEvent = 1;
pub const kDeprecatedPromiseRejectAfterResolved: PromiseRejectEvent = 2;
pub const kDeprecatedPromiseResolveAfterResolved: PromiseRejectEvent = 3;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseRejectMessage {
    pub promise_: Local<Promise>,
    pub event_: PromiseRejectEvent,
    pub value_: Local<Value>,
}

impl PromiseRejectMessage {
    #[inline]
    pub unsafe fn new(promise: Local<Promise>, event: PromiseRejectEvent, value: Local<Value>) -> Self {
        Self { promise_: promise, event_: event, value_: value }
    }

    #[inline(always)]
    pub unsafe fn GetPromise(this: *const Self) -> Local<Promise> { (*this).promise_ }

    #[inline(always)]
    pub unsafe fn GetEvent(this: *const Self) -> PromiseRejectEvent { (*this).event_ }

    #[inline(always)]
    pub unsafe fn GetValue(this: *const Self) -> Local<Value> { (*this).value_ }
}
