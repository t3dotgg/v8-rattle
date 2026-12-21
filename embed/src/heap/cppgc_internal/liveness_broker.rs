// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/liveness-broker.cc, src/heap/cppgc-internal/liveness-broker.h
// What libv8.so has in another form than src/heap/cppgc_internal/liveness_broker.rs, or alone.

use super::*;

pub unsafe fn liveness_broker_is_heap_object_alive_impl_for_cxx(i0: usize, i1: usize) -> usize {
    let r = LivenessBroker::is_heap_object_alive_impl(
        rt::this(Ptr::new(i0 as *mut LivenessBroker)),
        Ptr::new(i1 as *mut rt::c_void),
    );
    r as usize
}
