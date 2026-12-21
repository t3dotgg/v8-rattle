// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/trace-trait.cc
// What libv8.so has in another form than src/heap/cppgc_internal/trace_trait.rs, or alone.

use super::*;

pub unsafe fn trace_trait_from_inner_address_impl_get_trace_descriptor_for_cxx(i0: usize) -> [usize; 2] {
    let r = TraceTraitFromInnerAddressImpl::get_trace_descriptor(Ptr::new(i0 as *mut rt::c_void));
    rt::c_words::<TraceDescriptor, 2>(r)
}
