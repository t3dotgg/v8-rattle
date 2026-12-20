// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/runtime/runtime-typedarray.cc
// What libv8.so has in another form than src/runtime/runtime_typedarray.rs, or alone.

use super::*;
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;

#[inline(always)]
pub unsafe fn runtime_array_buffer_max_byte_length_impl(args: RuntimeArguments, isolate: *mut Isolate) -> TaggedObject {
    let _shs = rt::scoped(HandleScope::new(isolate));
    let object = Isolate::array_buffer_allocator(isolate) as *const ArrayBufferAllocator;
    let heap_max: usize = ((**(object as *const *const ArrayBufferAllocatorVtable)).max_allocation_size)(object);
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, heap_max as f64)
        .deref_2()
        .base
}
