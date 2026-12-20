// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-metrics.h
// What libv8.so has in another form than include/v8_metrics.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RecorderVtable {
    pub destroy: unsafe extern "C" fn(*mut Recorder),
    pub delete: unsafe extern "C" fn(*mut Recorder),
    pub add_main_thread_event: unsafe extern "C" fn(*mut Recorder, *const GarbageCollectionFullCycle, usize),
    pub add_main_thread_event_2:
        unsafe extern "C" fn(*mut Recorder, *const GarbageCollectionFullMainThreadIncrementalMark, usize),
    pub add_main_thread_event_3:
        unsafe extern "C" fn(*mut Recorder, *const GarbageCollectionFullMainThreadBatchedIncrementalMark, usize),
    pub add_main_thread_event_4:
        unsafe extern "C" fn(*mut Recorder, *const GarbageCollectionFullMainThreadIncrementalSweep, usize),
    pub add_main_thread_event_5:
        unsafe extern "C" fn(*mut Recorder, *const GarbageCollectionFullMainThreadBatchedIncrementalSweep, usize),
    pub add_main_thread_event_6: unsafe extern "C" fn(*mut Recorder, *const GarbageCollectionYoungCycle, usize),
    pub add_main_thread_event_7: unsafe extern "C" fn(*mut Recorder, *const WasmModuleDecoded, usize),
    pub add_main_thread_event_8: unsafe extern "C" fn(*mut Recorder, *const WasmModuleCompiled, usize),
    pub add_main_thread_event_9: unsafe extern "C" fn(*mut Recorder, *const WasmModuleInstantiated, usize),
    pub add_thread_safe_event: unsafe extern "C" fn(*mut Recorder, *const WasmModulesPerIsolate),
    pub notify_isolate_disposal: unsafe extern "C" fn(*mut Recorder),
}

unsafe extern "C" fn recorder_vtable_destroy(p0: *mut Recorder) { Recorder::destroy(p0) }

unsafe extern "C" fn recorder_vtable_delete(p0: *mut Recorder) {
    Recorder::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event(
    p0: *mut Recorder,
    p1: *const GarbageCollectionFullCycle,
    p2: usize,
) {
    Recorder::add_main_thread_event(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_2(
    p0: *mut Recorder,
    p1: *const GarbageCollectionFullMainThreadIncrementalMark,
    p2: usize,
) {
    Recorder::add_main_thread_event_garbage_collection_full_main_thread_incremental_mark(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_3(
    p0: *mut Recorder,
    p1: *const GarbageCollectionFullMainThreadBatchedIncrementalMark,
    p2: usize,
) {
    Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_mark(
        p0,
        p1,
        rt::same_bytes(p2),
    )
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_4(
    p0: *mut Recorder,
    p1: *const GarbageCollectionFullMainThreadIncrementalSweep,
    p2: usize,
) {
    Recorder::add_main_thread_event_garbage_collection_full_main_thread_incremental_sweep(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_5(
    p0: *mut Recorder,
    p1: *const GarbageCollectionFullMainThreadBatchedIncrementalSweep,
    p2: usize,
) {
    Recorder::add_main_thread_event_garbage_collection_full_main_thread_batched_incremental_sweep(
        p0,
        p1,
        rt::same_bytes(p2),
    )
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_6(
    p0: *mut Recorder,
    p1: *const GarbageCollectionYoungCycle,
    p2: usize,
) {
    Recorder::add_main_thread_event_garbage_collection_young_cycle(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_7(
    p0: *mut Recorder,
    p1: *const WasmModuleDecoded,
    p2: usize,
) {
    Recorder::add_main_thread_event_wasm_module_decoded(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_8(
    p0: *mut Recorder,
    p1: *const WasmModuleCompiled,
    p2: usize,
) {
    Recorder::add_main_thread_event_wasm_module_compiled(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn recorder_vtable_add_main_thread_event_9(
    p0: *mut Recorder,
    p1: *const WasmModuleInstantiated,
    p2: usize,
) {
    Recorder::add_main_thread_event_wasm_module_instantiated(p0, p1, rt::same_bytes(p2))
}

unsafe extern "C" fn recorder_vtable_add_thread_safe_event(p0: *mut Recorder, p1: *const WasmModulesPerIsolate) {
    Recorder::add_thread_safe_event(p0, p1)
}

unsafe extern "C" fn recorder_vtable_notify_isolate_disposal(p0: *mut Recorder) {
    Recorder::notify_isolate_disposal(p0)
}

pub static RECORDER_VTABLE: rt::Const<(rt::VTable<RecorderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RecorderVtable {
        destroy: recorder_vtable_destroy,
        delete: recorder_vtable_delete,
        add_main_thread_event: recorder_vtable_add_main_thread_event,
        add_main_thread_event_2: recorder_vtable_add_main_thread_event_2,
        add_main_thread_event_3: recorder_vtable_add_main_thread_event_3,
        add_main_thread_event_4: recorder_vtable_add_main_thread_event_4,
        add_main_thread_event_5: recorder_vtable_add_main_thread_event_5,
        add_main_thread_event_6: recorder_vtable_add_main_thread_event_6,
        add_main_thread_event_7: recorder_vtable_add_main_thread_event_7,
        add_main_thread_event_8: recorder_vtable_add_main_thread_event_8,
        add_main_thread_event_9: recorder_vtable_add_main_thread_event_9,
        add_thread_safe_event: recorder_vtable_add_thread_safe_event,
        notify_isolate_disposal: recorder_vtable_notify_isolate_disposal,
    },
},));
