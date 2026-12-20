// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-weak-callback-info.h

use crate::include::v8_isolate::Isolate;
use crate::test_::unittests::heap::global_handles_unittest::FlagAndHandles;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo_FlagAndHandles {
    pub isolate_: *mut Isolate,
    pub parameter_: *mut FlagAndHandles,
    pub callback_: *mut Option<unsafe fn(*const WeakCallbackInfo_FlagAndHandles)>,
    pub embedder_fields_: [*mut rt::c_void; 2],
}

impl WeakCallbackInfo_FlagAndHandles {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline(always)]
    pub unsafe fn GetParameter(this: *const Self) -> *mut FlagAndHandles { (*this).parameter_ }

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
