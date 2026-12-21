// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/logging/metrics.cc, src/logging/metrics.h
// What libv8.so has in another form than src/logging/metrics.rs, or alone.

use super::*;
use crate::include::v8_metrics::{
    GarbageCollectionFullCycle, GarbageCollectionFullMainThreadBatchedIncrementalMark,
    GarbageCollectionFullMainThreadBatchedIncrementalSweep, GarbageCollectionFullMainThreadIncrementalMark,
    GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionYoungCycle, RecorderVtable,
};
use crate::src::heap::gc_tracer;

impl<T: Copy> DelayedEvent<T> {
    #[inline]
    pub unsafe fn run(&self, recorder: Ptr<shared_ptr<Recorder>>)
    where
        Recorder: AddMainThreadEvent<T>,
    {
        <Recorder as AddMainThreadEvent<T>>::add_main_thread_event(&recorder, self.event.p(), self.id);
    }
}

impl Recorder {
    #[inline]
    pub unsafe fn add_main_thread_event(
        &self,
        event: Ptr<GarbageCollectionFullMainThreadBatchedIncrementalMark>,
        id: RecorderContextId,
    ) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).add_main_thread_event_3)(
                object.raw(),
                event.raw(),
                rt::same_bytes(id),
            );
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
        &self,
        event: Ptr<GarbageCollectionFullMainThreadBatchedIncrementalSweep>,
        id: RecorderContextId,
    ) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).add_main_thread_event_5)(
                object.raw(),
                event.raw(),
                rt::same_bytes(id),
            );
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_full_cycle(
        &self,
        event: Ptr<GarbageCollectionFullCycle>,
        id: RecorderContextId,
    ) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).add_main_thread_event)(
                object.raw(),
                event.raw(),
                rt::same_bytes(id),
            );
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_garbage_collection_young_cycle(
        &self,
        event: Ptr<GarbageCollectionYoungCycle>,
        id: RecorderContextId,
    ) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).add_main_thread_event_6)(
                object.raw(),
                event.raw(),
                rt::same_bytes(id),
            );
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_compiled(
        &self,
        event: Ptr<WasmModuleCompiled>,
        id: RecorderContextId,
    ) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).add_main_thread_event_8)(
                object.raw(),
                event.raw(),
                rt::same_bytes(id),
            );
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_decoded(
        &self,
        event: Ptr<WasmModuleDecoded>,
        id: RecorderContextId,
    ) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).add_main_thread_event_7)(
                object.raw(),
                event.raw(),
                rt::same_bytes(id),
            );
        }
    }

    #[inline]
    pub unsafe fn add_main_thread_event_wasm_module_instantiated(
        &self,
        event: Ptr<WasmModuleInstantiated>,
        id: RecorderContextId,
    ) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).add_main_thread_event_9)(
                object.raw(),
                event.raw(),
                rt::same_bytes(id),
            );
        }
    }
}

rt::forward!(Recorder as gc_tracer::AddMainThreadEvent<GarbageCollectionFullMainThreadIncrementalMark, GarbageCollectionFullMainThreadBatchedIncrementalMark>: add_main_thread_event(&self, event: Ptr<GarbageCollectionFullMainThreadBatchedIncrementalMark>, id: RecorderContextId) = Self::add_main_thread_event);

rt::forward!(Recorder as gc_tracer::AddMainThreadEvent<GarbageCollectionFullMainThreadIncrementalSweep, GarbageCollectionFullMainThreadBatchedIncrementalSweep>: add_main_thread_event(&self, event: Ptr<GarbageCollectionFullMainThreadBatchedIncrementalSweep>, id: RecorderContextId) = Self::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep);

rt::forward!(Recorder as AddMainThreadEvent<WasmModuleCompiled>: add_main_thread_event(&self, event: Ptr<WasmModuleCompiled>, id: RecorderContextId) = Self::add_main_thread_event_wasm_module_compiled);

rt::forward!(Recorder as AddMainThreadEvent<WasmModuleDecoded>: add_main_thread_event(&self, event: Ptr<WasmModuleDecoded>, id: RecorderContextId) = Self::add_main_thread_event_wasm_module_decoded);

rt::forward!(Recorder as AddMainThreadEvent<WasmModuleInstantiated>: add_main_thread_event(&self, event: Ptr<WasmModuleInstantiated>, id: RecorderContextId) = Self::add_main_thread_event_wasm_module_instantiated);

pub trait AddMainThreadEvent<T>: Sized {
    unsafe fn add_main_thread_event(&self, event: Ptr<T>, id: RecorderContextId);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut RecorderTask),
    pub delete: unsafe extern "C" fn(*mut RecorderTask),
    pub run: unsafe extern "C" fn(*mut RecorderTask),
}

unsafe extern "C" fn recorder_task_vtable_destroy(p0: *mut RecorderTask) { (*p0).destroy() }

unsafe extern "C" fn recorder_task_vtable_delete(p0: *mut RecorderTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn recorder_task_vtable_run(p0: *mut RecorderTask) { (*p0).run() }

pub static RECORDER_TASK_VTABLE: rt::Const<(rt::VTable<RecorderTaskVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: RecorderTaskVtable {
        destroy: recorder_task_vtable_destroy,
        delete: recorder_task_vtable_delete,
        run: recorder_task_vtable_run,
    },
},));

impl Recorder {
    pub unsafe fn notify_isolate_disposal(&self) {
        if self.embedder_recorder.to_bool() {
            let object = self.embedder_recorder.arrow();
            ((*object.cast::<Ptr<RecorderVtable>>()).notify_isolate_disposal)(object.raw());
        }
    }
}
