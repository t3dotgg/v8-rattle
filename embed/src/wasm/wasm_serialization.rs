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
    pub unsafe fn run(&self, delegate: Ptr<JobDelegate>) {
        let mut finished = false;
        while !finished {
            // Repeatedly publish everything that was copied already.
            finished = self.try_publishing(delegate);
            rt::object!(vector<DeserializationUnit, allocator<DeserializationUnit>>, mut batch = self.reloc_queue.pop());
            if batch.empty() {
                break;
            }
            for unit in rt::each(batch.begin_mut().__i, batch.end_mut().__i) {
                self.deserializer.copy_and_relocate(unit);
            }
            self.publish_queue.add(Ptr::to(&mut rt::scoped(vector::new_move(batch.p())).0));
            ((*delegate.cast::<Ptr<JobDelegateVtable>>()).notify_concurrency_increase)(delegate.raw());
        }
    }

    #[inline]
    pub unsafe fn try_publishing(&self, delegate: Ptr<JobDelegate>) -> bool {
        // Publishing is sequential, so only start publishing if no one else is.
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(&self.publishing, true, MEMORY_ORDER_RELAXED)
        {
            return false;
        }
        rt::object!(code_scope = WasmCodeRefScope::construct());
        loop {
            let mut yield_ = false;
            while !yield_ {
                rt::object!(vector<DeserializationUnit, allocator<DeserializationUnit>>, mut to_publish = self.publish_queue.pop_all());
                if to_publish.empty() {
                    break;
                }
                self.deserializer.publish(Ptr::to(&mut rt::scoped(vector::new_move(to_publish.p())).0));
                yield_ = ((*delegate.cast::<Ptr<JobDelegateVtable>>()).should_yield)(delegate.raw());
            }
            AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.publishing, false, MEMORY_ORDER_RELAXED);
            if yield_ {
                return true;
            }
            // After finishing publishing, check again if new work arrived in the mean
            // time. If so, continue publishing.
            if self.publish_queue.num_batches() == 0 {
                break;
            }
            if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::exchange(
                &self.publishing,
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

unsafe extern "C" fn deserialize_code_task_vtable_destroy(p0: *mut DeserializeCodeTask) { (*p0).destroy() }

unsafe extern "C" fn deserialize_code_task_vtable_delete(p0: *mut DeserializeCodeTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn deserialize_code_task_vtable_run(p0: *mut DeserializeCodeTask, p1: *mut JobDelegate) {
    (*p0).run(Ptr::new(p1))
}

unsafe extern "C" fn deserialize_code_task_vtable_get_max_concurrency(
    p0: *const DeserializeCodeTask,
    p1: usize,
) -> usize {
    (*p0).get_max_concurrency(p1)
}

pub static DESERIALIZE_CODE_TASK_VTABLE: rt::Const<(rt::VTable<DeserializeCodeTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DeserializeCodeTaskVtable {
            destroy: deserialize_code_task_vtable_destroy,
            delete: deserialize_code_task_vtable_delete,
            run: deserialize_code_task_vtable_run,
            get_max_concurrency: deserialize_code_task_vtable_get_max_concurrency,
        },
    },));

impl NativeModuleDeserializer {
    pub unsafe fn read(&self, reader: Ptr<Reader>) {
        self.read_header(reader);
        let total_fns = self.native_module.num_functions();
        let first_wasm_fn = self.native_module.num_imported_functions();
        rt::object!(wasm_code_ref_scope = WasmCodeRefScope::construct());
        rt::object!(reloc_queue = DeserializationQueue::construct());
        // Create a new job without any workers; those are spawned on
        // {notify_concurrency_increase}.
        rt::scoped!(unique_ptr<JobHandle, default_delete<JobHandle>>, job_handle = V8::get_current_platform().create_job(TaskPriority::UserVisible, unique_ptr::<JobTask, default_delete<JobTask>>::from_unique_ptr(Ptr::to(&mut rt::scoped(make_unique_deserialize_code_task(self.p(), reloc_queue)).0)), SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_860_VALUE.p() })));
        // Choose a batch size such that we do not create too small batches (>=100k
        // code bytes), but also not too many (<=100 batches).
        let min_batch_size_in_bytes: usize = 100000;
        let batch_limit = min_batch_size_in_bytes.max(self.remaining_code_size / 100);
        rt::scoped!(vector<DeserializationUnit, allocator<DeserializationUnit>>, batch = vector::<DeserializationUnit, allocator<DeserializationUnit>>::new());
        let mut batch_size: usize = 0;
        for i in first_wasm_fn..total_fns {
            rt::scoped!(DeserializationUnit, unit = self.read_code(i as i32, reader));
            if !unit.code.to_bool() {
                continue;
            }
            batch_size = batch_size.wrapping_add(unit.code.instructions().size());
            batch.emplace_back_with_arg_2::<DeserializationUnit, DeserializationUnit>(unit.p());
            if batch_size >= batch_limit {
                (*reloc_queue).add(Ptr::to(&mut rt::scoped(vector::new_move(batch.p())).0));
                batch_size = 0;
                let object = job_handle.arrow();
                ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
            }
        }
        // We should have read the expected amount of code now, and should have fully
        // utilized the allocated code space.
        if !batch.empty() {
            (*reloc_queue).add(Ptr::to(&mut rt::scoped(vector::new_move(batch.p())).0));
            let object = job_handle.arrow();
            ((*object.cast::<Ptr<JobHandleVtable>>()).notify_concurrency_increase)(object.raw());
        }
        // Wait for all tasks to finish, while participating in their work.
        let object = job_handle.arrow();
        ((*object.cast::<Ptr<JobHandleVtable>>()).join)(object.raw());
        self.read_tiering_budget(reader);
        // Hard fail if there's additional data. We assume that embedders pass valid
        // bytes, as we can only check very few things about it anyway.
        check_eq_2!(0, reader.current_size(), c"0 == reader->current_size()");
    }
}
