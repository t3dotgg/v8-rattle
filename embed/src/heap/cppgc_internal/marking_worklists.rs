// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-worklists.cc, src/heap/cppgc-internal/marking-worklists.h
// What libv8.so has in another form than src/heap/cppgc_internal/marking_worklists.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WeakCallbackItem {
    pub callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
    pub parameter: *const rt::c_void,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConcurrentMarkingBailoutItem {
    pub parameter: *const rt::c_void,
    pub callback: Option<unsafe extern "C" fn(*mut Visitor, *const rt::c_void)>,
    pub bailedout_size: usize,
}
