// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/heap-layout-tracer.cc, src/heap/heap-layout-tracer.h
// What libv8.so has in another form than src/heap/heap_layout_tracer.rs, or alone.

use super::*;

impl HeapLayoutTracer {
    pub unsafe extern "C" fn gc_prologue_print_heap_layout_c(
        p0: *mut Isolate,
        p1: GCType,
        p2: GCCallbackFlags,
        p3: *mut rt::c_void,
    ) {
        Self::gc_prologue_print_heap_layout(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }

    pub unsafe extern "C" fn gc_epilogue_print_heap_layout_c(
        p0: *mut Isolate,
        p1: GCType,
        p2: GCCallbackFlags,
        p3: *mut rt::c_void,
    ) {
        Self::gc_epilogue_print_heap_layout(Ptr::new(p0), p1, p2, Ptr::new(p3))
    }
}
