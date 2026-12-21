// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-typedarray.cc
// What libv8.so has in another form than src/runtime/runtime_typedarray.rs, or alone.

use super::*;
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;

#[inline(always)]
pub unsafe fn runtime_array_buffer_max_byte_length_impl(args: RuntimeArguments, isolate: Ptr<Isolate>) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let object = isolate.array_buffer_allocator();
    let heap_max: usize = ((*object.cast::<Ptr<ArrayBufferAllocatorVtable>>()).max_allocation_size)(object.raw());
    isolate.factory().new_number_young(heap_max as f64).deref().base
}
