// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-weak-callback-info.h
// What libv8.so has in another form than include/v8_weak_callback_info.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfo<T> {
    pub isolate: Ptr<Isolate>,
    pub parameter: Ptr<T>,
    pub callback: Ptr<Option<unsafe fn(*const WeakCallbackInfo<T>)>>,
    pub embedder_fields: [Ptr<rt::c_void>; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackInfoVoid {
    pub isolate: Ptr<Isolate>,
    pub parameter: Ptr<rt::c_void>,
    pub callback: Ptr<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>,
    pub embedder_fields: [Ptr<rt::c_void>; EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize],
}

impl WeakCallbackInfoVoid {
    #[inline]
    pub unsafe fn new(
        isolate: Ptr<Isolate>,
        parameter: Ptr<rt::c_void>,
        embedder_fields: Ptr<Ptr<rt::c_void>>,
        callback: Ptr<Option<unsafe extern "C" fn(*const Self)>>,
    ) -> Self {
        let mut this = Self { isolate, parameter, callback, embedder_fields: rt::room!([Ptr<rt::c_void>; 2]) };
        rt::memcpy_inline(
            this.embedder_fields.p().cast::<rt::c_void>(),
            embedder_fields.cast::<rt::c_void>(),
            size_of::<Ptr<rt::c_void>>() * EMBEDDER_FIELDS_IN_WEAK_CALLBACK as usize,
        );
        this
    }

    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn get_parameter(&self) -> Ptr<rt::c_void> { self.parameter }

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
    pub unsafe fn set_second_pass_callback(&self, callback: Option<unsafe extern "C" fn(*const Self)>) {
        *self.callback.m() = callback;
    }
}

impl<T: Copy> WeakCallbackInfo<T> {
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn get_parameter(&self) -> Ptr<T> { self.parameter }

    #[inline]
    pub unsafe fn set_second_pass_callback(&self, callback: Option<unsafe fn(*const Self)>) {
        *self.callback.m() = callback;
    }
}

impl WeakCallbackType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Parameter as i32 || number > Self::InternalFields as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
