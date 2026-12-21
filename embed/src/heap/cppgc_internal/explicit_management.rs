// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/explicit-management.cc
// What libv8.so has in another form than src/heap/cppgc_internal/explicit_management.rs, or alone.

use super::*;

pub unsafe fn explicit_management_impl_free_unreferenced_object_for_cxx(i0: usize, i1: usize) -> usize {
    ExplicitManagementImpl::free_unreferenced_object(Ptr::new(i0 as *mut HeapHandle), Ptr::new(i1 as *mut rt::c_void));
    0
}

pub unsafe fn explicit_management_impl_resize_for_cxx(i0: usize, i1: usize) -> usize {
    let r = ExplicitManagementImpl::resize(Ptr::new(i0 as *mut rt::c_void), i1 as usize);
    r as usize
}
