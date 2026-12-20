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
    pub isolate: *mut Isolate,
    pub gc_type: GCType,
    pub user_data: *mut rt::c_void,
}

impl GCCallbacksCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: *mut Isolate,
        gc_type: GCType,
        user_data: *mut rt::c_void,
    ) -> Self {
        Self { callback, isolate, gc_type, user_data }
    }
}

impl GCCallbacks {
    #[inline]
    pub unsafe fn add(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        isolate: *mut Isolate,
        gc_type: GCType,
        data: *mut rt::c_void,
    ) {
        vector::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::emplace_back_fn(
            &raw mut (*this).callbacks,
            callback,
            isolate,
            gc_type,
            data,
        );
    }

    #[inline]
    pub unsafe fn remove(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = Self::find_callback(this, callback, data);
        *it.deref() = *vector::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::back_mut(
            &raw mut (*this).callbacks,
        );
        vector::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::pop_back(&raw mut (*this).callbacks);
    }

    #[inline]
    pub unsafe fn find_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut Isolate, GCType, GCCallbackFlags, *mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __wrap_iter<*mut GCCallbacksCallbackData> {
        find_if_callback_data(
            vector::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::begin_mut(
                &raw mut (*this).callbacks,
            ),
            vector::<GCCallbacksCallbackData, allocator<GCCallbacksCallbackData>>::end_mut(&raw mut (*this).callbacks),
            move |callback_data: *mut GCCallbacksCallbackData| {
                rt::fn_address((*callback_data).callback) == rt::fn_address(callback)
                    && (*callback_data).user_data == data
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GCCallbacksInSafepointCallbackData {
    pub callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    pub user_data: *mut rt::c_void,
    pub gc_type: GCCallbacksInSafepointGCType,
}

impl GCCallbacksInSafepointCallbackData {
    #[inline]
    pub unsafe fn new(
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        user_data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) -> Self {
        Self { callback, user_data, gc_type }
    }
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn add(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
        gc_type: GCCallbacksInSafepointGCType,
    ) {
        vector::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::emplace_back_fn(
            &raw mut (*this).callbacks,
            callback,
            data,
            gc_type,
        );
    }

    #[inline]
    pub unsafe fn remove(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) {
        let it = Self::find_callback(this, callback, data);
        GCCallbacksInSafepointCallbackData::assign(
            it.deref(),
            vector::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::back_mut(
                &raw mut (*this).callbacks,
            ),
        );
        vector::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::pop_back(
            &raw mut (*this).callbacks,
        );
    }
}

impl GCCallbacksInSafepoint {
    #[inline]
    pub unsafe fn find_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*mut rt::c_void)>,
        data: *mut rt::c_void,
    ) -> __wrap_iter<*mut GCCallbacksInSafepointCallbackData> {
        find_if_callback_data_2(
            vector::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::begin_mut(
                &raw mut (*this).callbacks,
            ),
            vector::<GCCallbacksInSafepointCallbackData, allocator<GCCallbacksInSafepointCallbackData>>::end_mut(
                &raw mut (*this).callbacks,
            ),
            move |callback_data: *mut GCCallbacksInSafepointCallbackData| {
                rt::fn_address((*callback_data).callback) == rt::fn_address(callback)
                    && (*callback_data).user_data == data
            },
        )
    }
}
