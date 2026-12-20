// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-stringifier.cc
// What libv8.so has in another form than src/json/json_stringifier.rs, or alone.

use super::*;

impl SimplePropertyKeyCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        Self::clear(this);
        LocalHeap::add_gc_epilogue_callback(
            Isolate::main_thread_local_heap(isolate),
            Some(Self::update_pointers_callback_c),
            this as *mut rt::c_void,
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        LocalHeap::remove_gc_epilogue_callback(
            Isolate::main_thread_local_heap((*this).isolate),
            Some(Self::update_pointers_callback_c),
            this as *mut rt::c_void,
        );
    }

    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) { Self::update_pointers_callback(p0) }
}
