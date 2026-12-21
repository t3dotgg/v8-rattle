// Copyright 2020 the V8 project authors. All rights reserved.
// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/gc-callbacks-inl.h, src/heap/gc-callbacks.h
// What libv8.so has in another form than src/heap/gc_callbacks.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksCallbackData {
    pub callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
    pub isolate: Ptr<Isolate>,
    pub gc_type: GCType,
    pub user_data: Ptr<rt::c_void>,
}

impl GCCallbacksCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        user_data: Ptr<rt::c_void>,
    ) -> Self {
        Self { callback, isolate, gc_type, user_data }
    }
}

impl GCCallbacks {
    #[inline]
    pub unsafe fn add(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: Ptr<Isolate>,
        gc_type: GCType,
        data: Ptr<rt::c_void>,
    ) {
        self.callbacks.emplace_back_gc_type(callback, isolate, gc_type, data);
    }

    #[inline]
    pub unsafe fn remove(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let it = self.find_callback(callback, data);
        *it.deref().m() = *self.callbacks.back_mut();
        self.callbacks.pop_back();
    }

    #[inline]
    pub unsafe fn find_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) -> __wrap_iter<Ptr<GCCallbacksCallbackData>> {
        find_if_wrap_iter_wrap_iter(
            self.callbacks.begin_mut(),
            self.callbacks.end_mut(),
            move |callback_data: Ptr<GCCallbacksCallbackData>| {
                rt::fn_address(callback_data.callback) == rt::fn_address(callback) && callback_data.user_data == data
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepointCallbackData {
    pub callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub user_data: Ptr<rt::c_void>,
    pub gc_type: GCCallbacksInSafepointGCType,
}

impl GCCallbacksInSafepointCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        user_data: Ptr<rt::c_void>,
        gc_type: GCCallbacksInSafepointGCType,
    ) -> Self {
        Self { callback, user_data, gc_type }
    }
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn add(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        self.callbacks.emplace_back_gc_type(callback, data, gc_type);
    }

    #[inline]
    pub unsafe fn remove(&self, callback: Option<unsafe extern "C" fn(*mut rt::c_void)>, data: Ptr<rt::c_void>) {
        let it = self.find_callback(callback, data);
        it.deref().assign(self.callbacks.back_mut());
        self.callbacks.pop_back();
    }
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn find_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) -> __wrap_iter<Ptr<GCCallbacksInSafepointCallbackData>> {
        find_if_wrap_iter_wrap_iter(
            self.callbacks.begin_mut(),
            self.callbacks.end_mut(),
            move |callback_data: Ptr<GCCallbacksInSafepointCallbackData>| {
                rt::fn_address(callback_data.callback) == rt::fn_address(callback) && callback_data.user_data == data
            },
        )
    }
}
