// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/trace-config.cc
// What libv8.so has in another form than src/libplatform/tracing/trace_config.rs, or alone.

use super::*;

pub unsafe fn trace_config_create_default_trace_config_for_cxx() -> usize {
    let r = TraceConfig::create_default_trace_config();
    r.raw() as usize
}

pub unsafe fn trace_config_is_category_group_enabled_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TraceConfig::is_category_group_enabled(rt::this(Ptr::new(i0 as *mut TraceConfig)), Ptr::new(i1 as *mut i8));
    r as usize
}

pub unsafe fn trace_config_add_included_category_for_cxx(i0: usize, i1: usize) -> usize {
    TraceConfig::add_included_category(rt::this(Ptr::new(i0 as *mut TraceConfig)), Ptr::new(i1 as *mut i8));
    0
}
