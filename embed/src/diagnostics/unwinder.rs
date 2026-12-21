// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/diagnostics/unwinder.cc
// What libv8.so has in another form than src/diagnostics/unwinder.rs, or alone.

use super::*;

pub unsafe fn unwinder_try_unwind_v8_frames_for_cxx(i0: usize, i1: usize, i2: usize, i3: usize, i4: usize) -> usize {
    let r = Unwinder::try_unwind_v8_frames(
        Ptr::new(i0 as *mut JSEntryStubs),
        i1 as usize,
        Ptr::new(i2 as *mut MemoryRange),
        Ptr::new(i3 as *mut RegisterState),
        Ptr::new(i4 as *mut rt::c_void),
    );
    r as usize
}

pub unsafe fn unwinder_pcis_in_v8_for_cxx(i0: usize, i1: usize, i2: usize) -> usize {
    let r = Unwinder::pcis_in_v8(i0 as usize, Ptr::new(i1 as *mut MemoryRange), Ptr::new(i2 as *mut rt::c_void));
    r as usize
}
