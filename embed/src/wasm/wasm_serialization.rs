// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-serialization.cc, src/wasm/wasm-serialization.h
// What libv8.so has in another form than src/wasm/wasm_serialization.rs, or alone.

use super::*;
use crate::include::v8_platform::{JobDelegateVtable, JobHandleVtable};

impl DeserializeCodeTask {
    #[inline]
    pub unsafe fn run(this: *mut Self, delegate: *mut JobDelegate) {
        let mut finished = false;
        while !finished {
            // Repeatedly publish everything that was copied already.
            finished = Self::try_publishing(this, delegate);
            let mut batch = rt::room!(vector<DeserializationUnit, allocator<DeserializationUnit>>);
            DeserializationQueue::pop(&raw mut batch, (*this).reloc_queue);
            let _batch = rt::guard(&raw mut batch);
            if vector::<DeserializationUnit, allocator<DeserializationUnit>>::empty(&raw const batch) {
                break;
            }
            for unit in rt::each(
                vector::<DeserializationUnit, allocator<DeserializationUnit>>::begin_mut(&raw mut batch).__i,
                vector::<DeserializationUnit, allocator<DeserializationUnit>>::end_mut(&raw mut batch).__i,
            ) {
                NativeModuleDeserializer::copy_and_relocate((*this).deserializer, unit);
            }
            DeserializationQueue::add(
                &raw mut (*this).publish_queue,
                &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                    &raw mut batch,
                ))
                .0,
            );
            ((**(delegate as *const *const JobDelegateVtable)).notify_concurrency_increase)(delegate);
        }
    }

    #[inline]
    pub unsafe fn try_publishing(this: *mut Self, delegate: *mut JobDelegate) -> bool {
        // Publishing is sequential, so only start publishing if no one else is.
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
            &raw mut (*this).publishing.base,
            true,
            MEMORY_ORDER_RELAXED,
        ) {
            return false;
        }
        rt::object!(code_scope = WasmCodeRefScope::construct());
        loop {
            let mut yield_ = false;
            while !yield_ {
                let mut to_publish = rt::room!(vector<DeserializationUnit, allocator<DeserializationUnit>>);
                DeserializationQueue::pop_all(&raw mut to_publish, &raw mut (*this).publish_queue);
                let _to_publish = rt::guard(&raw mut to_publish);
                if vector::<DeserializationUnit, allocator<DeserializationUnit>>::empty(&raw const to_publish) {
                    break;
                }
                NativeModuleDeserializer::publish(
                    (*this).deserializer,
                    &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                        &raw mut to_publish,
                    ))
                    .0,
                );
                yield_ = ((**(delegate as *const *const JobDelegateVtable)).should_yield)(delegate);
            }
            __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
                &raw mut (*this).publishing.base,
                false,
                MEMORY_ORDER_RELAXED,
            );
            if yield_ {
                return true;
            }
            // After finishing publishing, check again if new work arrived in the mean
            // time. If so, continue publishing.
            if DeserializationQueue::num_batches(&raw const (*this).publish_queue) == 0 {
                break;
            }
            if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                &raw mut (*this).publishing.base,
                true,
                MEMORY_ORDER_RELAXED,
            ) {
                break;
            }
            // We successfully reset {publishing} from {false} to {true}.
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeserializeCodeTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut DeserializeCodeTask),
    pub delete: unsafe extern "C" fn(*mut DeserializeCodeTask),
    pub run: unsafe extern "C" fn(*mut DeserializeCodeTask, *mut JobDelegate),
    pub get_max_concurrency: unsafe extern "C" fn(*const DeserializeCodeTask, usize) -> usize,
}

unsafe extern "C" fn deserialize_code_task_vtable_destroy(p0: *mut DeserializeCodeTask) {
    DeserializeCodeTask::destroy(p0)
}

unsafe extern "C" fn deserialize_code_task_vtable_delete(p0: *mut DeserializeCodeTask) {
    DeserializeCodeTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn deserialize_code_task_vtable_run(p0: *mut DeserializeCodeTask, p1: *mut JobDelegate) {
    DeserializeCodeTask::run(p0, p1)
}

unsafe extern "C" fn deserialize_code_task_vtable_get_max_concurrency(
    p0: *const DeserializeCodeTask,
    p1: usize,
) -> usize {
    DeserializeCodeTask::get_max_concurrency(p0, p1)
}

pub static DESERIALIZE_CODE_TASK_VTABLE: rt::Const<(rt::VTable<DeserializeCodeTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DeserializeCodeTaskVtable {
            destroy: deserialize_code_task_vtable_destroy,
            delete: deserialize_code_task_vtable_delete,
            run: deserialize_code_task_vtable_run,
            get_max_concurrency: deserialize_code_task_vtable_get_max_concurrency,
        },
    },));

impl NativeModuleDeserializer {
    pub unsafe fn read(this: *mut Self, reader: *mut Reader) {
        Self::read_header(this, reader);
        let total_fns = NativeModule::num_functions((*this).native_module);
        let first_wasm_fn = NativeModule::num_imported_functions((*this).native_module);
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        rt::object!(reloc_queue = DeserializationQueue::construct());
        // Create a new job without any workers; those are spawned on
        // {notify_concurrency_increase}.
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = Platform::create_job(V8::get_current_platform(), TaskPriority::UserVisible, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr::<unique_ptr<DeserializeCodeTask, default_delete<DeserializeCodeTask>>, DeserializeCodeTask>(&mut rt::scoped(make_unique_deserialize_code_task(this, reloc_queue)).0), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_237_VALUE.p() })));
        // Choose a batch size such that we do not create too small batches (>=100k
        // code bytes), but also not too many (<=100 batches).
        let min_batch_size_in_bytes: usize = 100000;
        let batch_limit = min_batch_size_in_bytes.max((*this).remaining_code_size / 100);
        rt::scoped!(vector<DeserializationUnit, allocator<DeserializationUnit>>, batch = vector::<DeserializationUnit, allocator<DeserializationUnit>>::new());
        let mut batch_size: usize = 0;
        for i in first_wasm_fn..total_fns {
            rt::scoped!(DeserializationUnit, unit = Self::read_code(this, i as i32, reader));
            if !unit.code.to_bool() {
                continue;
            }
            batch_size = batch_size.wrapping_add(WasmCode::instructions(unit.code.arrow()).size());
            vector::<DeserializationUnit, allocator<DeserializationUnit>>::emplace_back_12::<*mut DeserializationUnit>(
                &raw mut batch,
                &raw mut unit,
            );
            if batch_size >= batch_limit {
                DeserializationQueue::add(
                    reloc_queue,
                    &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                        &raw mut batch,
                    ))
                    .0,
                );
                batch_size = 0;
                let object = job_handle.arrow();
                ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
            }
        }
        // We should have read the expected amount of code now, and should have fully
        // utilized the allocated code space.
        if !vector::<DeserializationUnit, allocator<DeserializationUnit>>::empty(&raw const batch) {
            DeserializationQueue::add(
                reloc_queue,
                &mut rt::scoped(vector::<DeserializationUnit, allocator<DeserializationUnit>>::new_move(
                    &raw mut batch,
                ))
                .0,
            );
            let object = job_handle.arrow();
            ((**(object as *const *const JobHandleVtable)).notify_concurrency_increase)(object);
        }
        // Wait for all tasks to finish, while participating in their work.
        let object = job_handle.arrow();
        ((**(object as *const *const JobHandleVtable)).join)(object);
        Self::read_tiering_budget(this, reader);
        // Hard fail if there's additional data. We assume that embedders pass valid
        // bytes, as we can only check very few things about it anyway.
        let _cmp = cmp_eq_impl_i32_usize(0, Reader::current_size(reader));
        rt::check!(_cmp, v8_fatal, c"0 == reader->current_size()");
    }
}
