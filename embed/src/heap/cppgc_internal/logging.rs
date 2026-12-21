// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/logging.cc
// What libv8.so has in another form than src/heap/cppgc_internal/logging.rs, or alone.

use super::*;

pub unsafe fn d_check_impl_for_cxx(i0: usize, i1: usize) -> usize {
    d_check_impl(Ptr::new(i0 as *mut i8), rt::from_c_words::<SourceLocation, 1>([i1]));
    0
}

pub unsafe fn fatal_impl_for_cxx(i0: usize, i1: usize) -> usize {
    fatal_impl(Ptr::new(i0 as *mut i8), rt::from_c_words::<SourceLocation, 1>([i1]));
    0
}
