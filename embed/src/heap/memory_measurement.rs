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
    pub should_measure: unsafe extern "C" fn(*mut MeasureMemoryDelegate, usize) -> bool,
    pub measurement_complete: unsafe extern "C" fn(*mut MeasureMemoryDelegate, MeasureMemoryDelegateResult),
}

unsafe extern "C" fn measure_memory_delegate_vtable_destroy(p0: *mut MeasureMemoryDelegate) {
    MeasureMemoryDelegate::destroy(p0)
}

unsafe extern "C" fn measure_memory_delegate_vtable_delete(p0: *mut MeasureMemoryDelegate) {
    MeasureMemoryDelegate::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn measure_memory_delegate_vtable_should_measure(p0: *mut MeasureMemoryDelegate, p1: usize) -> bool {
    MeasureMemoryDelegate::should_measure(p0, rt::same_bytes(p1))
}

unsafe extern "C" fn measure_memory_delegate_vtable_measurement_complete(
    p0: *mut MeasureMemoryDelegate,
    p1: MeasureMemoryDelegateResult,
) {
    MeasureMemoryDelegate::measurement_complete(p0, p1)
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
    pub unsafe fn report_results(this: *mut Self) {
        while !list::empty(&raw const (*this).done) && !Isolate::is_execution_terminating((*this).isolate) {
            rt::scoped!(
                MemoryMeasurementRequest,
                request = MemoryMeasurementRequest::new_move(list::front_mut(&raw mut (*this).done))
            );
            list::pop_front(&raw mut (*this).done);
            let _handle_scope = rt::scoped(HandleScope::new((*this).isolate));
            rt::scoped!(
                LocalVector<Context>,
                contexts = LocalVector::<Context>::new((*this).isolate as *mut v8_isolate::Isolate)
            );
            rt::scoped!(vector<usize, allocator<usize>>, size_in_bytes = vector::<usize, allocator<usize>>::new());
            let contexts_len = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
                request.contexts.arrow().arrow() as *const FixedArrayBase,
            ));
            for i in 0..contexts_len {
                let mut raw_context = TaggedHeapObject::new();
                if !<TaggedArrayBase<WeakFixedArray, MaybeObject>>::get(
                    request.contexts.arrow().arrow() as *const TaggedArrayBase<WeakFixedArray, MaybeObject>,
                    i,
                )
                .base
                .get_heap_object_with_result_weak(&raw mut raw_context)
                {
                    continue;
                }
                let context = Utils::convert::<_, Context>(direct_handle_tagged::<HeapObject, TaggedHeapObject>(
                    raw_context,
                    (*this).isolate,
                ));
                LocalVector::push_back(&raw mut contexts, context);
                vector::<usize, allocator<usize>>::push_back_copy_usize_2(
                    &raw mut size_in_bytes,
                    *vector::index_mut(&raw mut request.sizes, i as usize),
                );
            }
            let object = request.delegate.arrow();
            ((**(object as *const *const v8_statistics::MeasureMemoryDelegateVtable)).measurement_complete)(
                object,
                MeasureMemoryDelegateResult {
                    contexts: &span::<Local<Context>, *const Local<Context>>::from_value_context(&raw mut contexts),
                    sizes_in_bytes: &span::from_value_vector(&raw mut size_in_bytes),
                    unattributed_size_in_bytes: request.shared,
                    wasm_code_size_in_bytes: request.wasm_code,
                    wasm_metadata_size_in_bytes: request.wasm_metadata,
                },
            );
            Histogram::add_sample(
                Counters::measure_memory_delay_ms(Isolate::counters((*this).isolate)) as *mut Histogram,
                TimeDelta::in_milliseconds(&ElapsedTimer::elapsed(&raw const request.timer)) as i32,
            );
        }
    }
}
