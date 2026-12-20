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
    pub unsafe fn decommit_guard_regions(this: *mut Self, isolate: *mut Isolate) {
        // Protect wasm null.
        let object = Isolate::page_allocator(isolate);
        if !((**(object as *const *const PageAllocatorVtable)).decommit_pages)(
            object,
            HeapObject::address(
                FactoryBase::<Factory>::wasm_null(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                    .arrow()
                    .arrow() as *const HeapObject,
            ) as *mut rt::c_void,
            WasmNull::SIZE as usize,
        ) {
            V8::fatal_process_out_of_memory(isolate, c"decommitting WasmNull payload".as_ptr(), NO_OOM_DETAILS.p());
        }
        if V8_FLAGS.unmap_holes.to_bool() {
            let object_2 = Isolate::page_allocator(isolate);
            if !((**(object_2 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_2,
                &raw mut (*(FactoryBase::<Factory>::the_hole_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TheHole payload".as_ptr(), NO_OOM_DETAILS.p());
            }
            let object_3 = Isolate::page_allocator(isolate);
            if !((**(object_3 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_3,
                &raw mut (*(FactoryBase::<Factory>::property_cell_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting PropertyCellHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_4 = Isolate::page_allocator(isolate);
            if !((**(object_4 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_4,
                &raw mut (*(FactoryBase::<Factory>::hash_table_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting HashTableHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_5 = Isolate::page_allocator(isolate);
            if !((**(object_5 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_5,
                &raw mut (*(FactoryBase::<Factory>::promise_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting PromiseHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_6 = Isolate::page_allocator(isolate);
            if !((**(object_6 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_6,
                &raw mut (*(FactoryBase::<Factory>::tdz_hole_value::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(isolate, c"decommitting TdzHole payload".as_ptr(), NO_OOM_DETAILS.p());
            }
            let object_7 = Isolate::page_allocator(isolate);
            if !((**(object_7 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_7,
                &raw mut (*(FactoryBase::<Factory>::exception::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting ExceptionHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_8 = Isolate::page_allocator(isolate);
            if !((**(object_8 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_8,
                &raw mut (*(FactoryBase::<Factory>::termination_exception::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting TerminationException payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_9 = Isolate::page_allocator(isolate);
            if !((**(object_9 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_9,
                &raw mut (*(FactoryBase::<Factory>::uninitialized_value(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting UninitializedHole payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_10 = Isolate::page_allocator(isolate);
            if !((**(object_10 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_10,
                &raw mut (*(FactoryBase::<Factory>::arguments_marker::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting ArgumentsMarker payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_11 = Isolate::page_allocator(isolate);
            if !((**(object_11 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_11,
                &raw mut (*(FactoryBase::<Factory>::optimized_out::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting OptimizedOut payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_12 = Isolate::page_allocator(isolate);
            if !((**(object_12 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_12,
                &raw mut (*(FactoryBase::<Factory>::stale_register::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting StaleRegister payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_13 = Isolate::page_allocator(isolate);
            if !((**(object_13 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_13,
                &raw mut (*(FactoryBase::<Factory>::self_reference_marker::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting SelfReferenceMarker payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
            let object_14 = Isolate::page_allocator(isolate);
            if !((**(object_14 as *const *const PageAllocatorVtable)).decommit_pages)(
                object_14,
                &raw mut (*(FactoryBase::<Factory>::basic_block_counters_marker::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )
                .arrow()
                .arrow() as *mut Hole))
                    .payload as *mut rt::c_void,
                Hole::PAYLOAD_SIZE as usize,
            ) {
                V8::fatal_process_out_of_memory(
                    isolate,
                    c"decommitting BasicBlockCountersMarker payload".as_ptr(),
                    NO_OOM_DETAILS.p(),
                );
            }
        }
    }
}
