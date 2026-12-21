// Copyright 2012 the V8 project authors. All rights reserved.
// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/json/json-stringifier.cc, src/json/json-stringifier.h
// What libv8.so has in another form than src/json/json_stringifier.rs, or alone.

use super::*;

impl SimplePropertyKeyCache {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.clear();
        isolate.main_thread_local_heap().add_gc_epilogue_callback(
            Some(Self::update_pointers_callback_c),
            self.p().cast(),
            GCCallbacksInSafepoint::ALL,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.isolate
            .main_thread_local_heap()
            .remove_gc_epilogue_callback(Some(Self::update_pointers_callback_c), self.p().cast());
    }

    pub unsafe extern "C" fn update_pointers_callback_c(p0: *mut rt::c_void) {
        Self::update_pointers_callback(Ptr::new(p0))
    }
}
