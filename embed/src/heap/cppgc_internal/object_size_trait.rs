// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-size-trait.cc
// What libv8.so has in another form than src/heap/cppgc_internal/object_size_trait.rs, or alone.

use super::*;

pub unsafe fn base_object_size_trait_get_object_size_for_garbage_collected_for_cxx(i0: usize) -> usize {
    let r = BaseObjectSizeTrait::get_object_size_for_garbage_collected(Ptr::new(i0 as *mut rt::c_void));
    r as usize
}

pub unsafe fn base_object_size_trait_get_object_size_for_garbage_collected_mixin_for_cxx(i0: usize) -> usize {
    let r = BaseObjectSizeTrait::get_object_size_for_garbage_collected_mixin(Ptr::new(i0 as *mut rt::c_void));
    r as usize
}
