// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/memory-measurement-inl.h, src/heap/memory-measurement.cc, src/heap/memory-measurement.h
// What libv8.so has in another form than src/heap/memory_measurement.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MeasureMemoryDelegateVtable {
    pub destroy: unsafe extern "C" fn(*mut MeasureMemoryDelegate),
    pub delete: unsafe extern "C" fn(*mut MeasureMemoryDelegate),
    pub should_measure: unsafe extern "C" fn(*mut MeasureMemoryDelegate, u64) -> bool,
    pub measurement_complete: unsafe extern "C" fn(*mut MeasureMemoryDelegate, rt::InMemory<[u64; 5]>),
}

unsafe extern "C" fn measure_memory_delegate_vtable_destroy(p0: *mut MeasureMemoryDelegate) { (*p0).destroy() }

unsafe extern "C" fn measure_memory_delegate_vtable_delete(p0: *mut MeasureMemoryDelegate) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn measure_memory_delegate_vtable_should_measure(p0: *mut MeasureMemoryDelegate, p1: u64) -> bool {
    (*p0).should_measure(rt::same_bytes(p1))
}

unsafe extern "C" fn measure_memory_delegate_vtable_measurement_complete(
    p0: *mut MeasureMemoryDelegate,
    p1: rt::InMemory<[u64; 5]>,
) {
    (*p0).measurement_complete(rt::same_bytes(p1))
}

pub static MEASURE_MEMORY_DELEGATE_VTABLE: rt::Const<(rt::VTable<MeasureMemoryDelegateVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MeasureMemoryDelegateVtable {
            destroy: measure_memory_delegate_vtable_destroy,
            delete: measure_memory_delegate_vtable_delete,
            should_measure: measure_memory_delegate_vtable_should_measure,
            measurement_complete: measure_memory_delegate_vtable_measurement_complete,
        },
    },));

impl MemoryMeasurement {
    pub unsafe fn report_results(&self) {
        while !self.done.empty() && !self.isolate.is_execution_terminating() {
            rt::scoped!(MemoryMeasurementRequest, request = MemoryMeasurementRequest::new_move(self.done.front_mut()));
            self.done.pop_front();
            let _handle_scope = rt::scoped(HandleScope::new(self.isolate));
            rt::scoped!(LocalVector<Context>, contexts = LocalVector::<Context>::new(self.isolate.cast()));
            rt::scoped!(vector<usize, allocator<usize>>, size_in_bytes = vector::<usize, allocator<usize>>::new());
            let contexts_len = *Ptr::to(&mut request.contexts.ulength()).value_move();
            for i in 0..contexts_len {
                let mut raw_context = TaggedHeapObject::new();
                if !request.contexts.get(i).get_heap_object_with_result_weak(raw_context.p()) {
                    continue;
                }
                let context = Utils::convert::<_, Context>(
                    direct_handle_tagged::<HeapObject, _, Handle_2<HeapObject>>(raw_context, self.isolate),
                );
                contexts.push_back(context);
                size_in_bytes.push_back_copy_usize_2(*request.sizes.index_mut(i as usize));
            }
            let object = request.delegate.arrow();
            ((*object.cast::<Ptr<v8_statistics::MeasureMemoryDelegateVtable>>()).measurement_complete)(
                object.raw(),
                rt::same_bytes(MeasureMemoryDelegateResult {
                    contexts: Ptr::to(&mut span::<Local<Context>>::from_value_context(contexts.p())),
                    sizes_in_bytes: Ptr::to(&mut span::from_value_vector_ref(size_in_bytes.p())),
                    unattributed_size_in_bytes: request.shared,
                    wasm_code_size_in_bytes: request.wasm_code,
                    wasm_metadata_size_in_bytes: request.wasm_metadata,
                }),
            );
            self.isolate
                .counters()
                .measure_memory_delay_ms()
                .add_sample(request.timer.elapsed().in_milliseconds() as i32);
        }
    }
}
