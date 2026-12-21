// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/v8threads.cc, src/execution/v8threads.h
// What libv8.so has in another form than src/execution/v8threads.rs, or alone.

use super::*;

pub unsafe fn locker_initialize_for_cxx(i0: usize, i1: usize) -> usize {
    Locker::initialize(rt::this(Ptr::new(i0 as *mut Locker)), Ptr::new(i1 as *mut v8_isolate::Isolate));
    0
}

pub unsafe fn locker_is_locked_for_cxx(i0: usize) -> usize {
    let r = Locker::is_locked(Ptr::new(i0 as *mut v8_isolate::Isolate));
    r as usize
}

pub unsafe fn locker_destroy_for_cxx(i0: usize) -> usize {
    Locker::destroy(rt::this(Ptr::new(i0 as *mut Locker)));
    0
}

pub unsafe fn unlocker_initialize_for_cxx(i0: usize, i1: usize) -> usize {
    Unlocker::initialize(rt::this(Ptr::new(i0 as *mut Unlocker)), Ptr::new(i1 as *mut v8_isolate::Isolate));
    0
}

pub unsafe fn unlocker_destroy_for_cxx(i0: usize) -> usize {
    Unlocker::destroy(rt::this(Ptr::new(i0 as *mut Unlocker)));
    0
}
