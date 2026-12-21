// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/read-only-heap-inl.h, src/heap/read-only-heap.cc, src/heap/read-only-heap.h
// What libv8.so has in another form than src/heap/read_only_heap.rs, or alone.

use super::*;
use crate::include::v8_platform::PageAllocatorVtable;

impl ReadOnlyHeap {
    /// Decommits the payloads of WasmNull and the holes so that any access to
    /// them faults. The pages are shared by all isolates of the group, so this
    /// only needs to happen once per read-only heap.
    pub unsafe fn decommit_guard_regions(&self, isolate: Ptr<Isolate>) {
        // Protect wasm null.
        let object = isolate.page_allocator();
        if !((*object.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
            object.raw(),
            Ptr::new(isolate.factory().wasm_null().address() as *mut rt::c_void).raw(),
            WasmNull::SIZE as usize,
        ) {
            V8::fatal_process_out_of_memory(isolate, c"decommitting WasmNull payload".p(), NO_OOM_DETAILS.p());
        }
        if V8_FLAGS.unmap_holes.to_value() {
            let object_2 = isolate.page_allocator();
            if !((*object_2.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_2.raw(),
                isolate.factory().the_hole_value().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TheHole payload".p(), NO_OOM_DETAILS.p());
            }
            let object_3 = isolate.page_allocator();
            if !((*object_3.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_3.raw(),
                isolate.factory().property_cell_hole_value().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting PropertyCellHole payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_4 = isolate.page_allocator();
            if !((*object_4.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_4.raw(),
                isolate.factory().hash_table_hole_value().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting HashTableHole payload".p(), NO_OOM_DETAILS.p());
            }
            let object_5 = isolate.page_allocator();
            if !((*object_5.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_5.raw(),
                isolate.factory().promise_hole_value().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting PromiseHole payload".p(), NO_OOM_DETAILS.p());
            }
            let object_6 = isolate.page_allocator();
            if !((*object_6.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_6.raw(),
                isolate.factory().tdz_hole_value().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TdzHole payload".p(), NO_OOM_DETAILS.p());
            }
            let object_7 = isolate.page_allocator();
            if !((*object_7.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_7.raw(),
                isolate.factory().exception().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting ExceptionHole payload".p(), NO_OOM_DETAILS.p());
            }
            let object_8 = isolate.page_allocator();
            if !((*object_8.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_8.raw(),
                isolate.factory().termination_exception().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting TerminationException payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_9 = isolate.page_allocator();
            if !((*object_9.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_9.raw(),
                isolate.factory().uninitialized_value().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting UninitializedHole payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_10 = isolate.page_allocator();
            if !((*object_10.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_10.raw(),
                isolate.factory().arguments_marker().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting ArgumentsMarker payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_11 = isolate.page_allocator();
            if !((*object_11.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_11.raw(),
                isolate.factory().optimized_out().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting OptimizedOut payload".p(), NO_OOM_DETAILS.p());
            }
            let object_12 = isolate.page_allocator();
            if !((*object_12.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_12.raw(),
                isolate.factory().stale_register().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting StaleRegister payload".p(), NO_OOM_DETAILS.p());
            }
            let object_13 = isolate.page_allocator();
            if !((*object_13.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_13.raw(),
                isolate.factory().self_reference_marker().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting SelfReferenceMarker payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_14 = isolate.page_allocator();
            if !((*object_14.cast::<Ptr<PageAllocatorVtable>>()).decommit_pages)(
                object_14.raw(),
                isolate.factory().basic_block_counters_marker().payload.p().raw() as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting BasicBlockCountersMarker payload".p(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
    }
}
