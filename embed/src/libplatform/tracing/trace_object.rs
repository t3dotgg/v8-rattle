// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-object.cc
// What libv8.so has in another form than src/libplatform/tracing/trace_object.rs, or alone.

use super::*;

pub unsafe fn trace_object_initialize_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
    s5: usize,
    s6: usize,
    s7: usize,
    s8: usize,
) -> usize {
    TraceObject::initialize(
        i0 as *mut TraceObject,
        i1 as i8,
        i2 as *const u8,
        i3 as *const i8,
        i4 as *const i8,
        i5 as usize,
        s0 as usize,
        s1 as i32,
        s2 as *mut *const i8,
        s3 as *const u8,
        s4 as *const usize,
        s5 as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        s6 as u32,
        s7 as isize,
        s8 as isize,
    );
    0
}

pub unsafe fn trace_object_destroy_for_cxx(i0: usize) -> usize {
    TraceObject::destroy(i0 as *mut TraceObject);
    0
}

pub unsafe fn trace_object_update_duration_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    TraceObject::update_duration(i0 as *mut TraceObject, i1 as isize, i2 as isize);
    0
}

pub unsafe fn trace_object_initialize_for_testing_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s: usize,
) -> usize {
    TraceObject::initialize_for_testing(
        i0 as *mut TraceObject,
        i1 as i8,
        i2 as *const u8,
        i3 as *const i8,
        i4 as *const i8,
        i5 as usize,
        *(s as *const usize).add(0) as usize,
        *(s as *const usize).add(1) as i32,
        *(s as *const usize).add(2) as *mut *const i8,
        *(s as *const usize).add(3) as *const u8,
        *(s as *const usize).add(4) as *const usize,
        *(s as *const usize).add(5)
            as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        *(s as *const usize).add(6) as u32,
        *(s as *const usize).add(7) as i32,
        *(s as *const usize).add(8) as i32,
        *(s as *const usize).add(9) as isize,
        *(s as *const usize).add(10) as isize,
        *(s as *const usize).add(11) as usize,
        *(s as *const usize).add(12) as usize,
    );
    0
}
