// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-microtask-queue.h
// What libv8.so has in another form than include/v8_microtask_queue.rs, or alone.

use super::*;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueVtable {
    pub destroy: unsafe extern "C" fn(*mut MicrotaskQueue),
    pub delete: unsafe extern "C" fn(*mut MicrotaskQueue),
    pub get_human_readable_name: unsafe extern "C" fn(*const MicrotaskQueue) -> *const i8,
    pub trace: unsafe extern "C" fn(*const MicrotaskQueue, *mut Visitor),
    pub enqueue_microtask: unsafe extern "C" fn(*mut MicrotaskQueue, *mut Isolate, usize),
    pub enqueue_microtask_2: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        *mut Isolate,
        Option<unsafe extern "C" fn(*mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub enqueue_microtask_3:
        unsafe extern "C" fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe extern "C" fn(usize)>, usize),
    pub add_microtasks_completed_callback: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub remove_microtasks_completed_callback: unsafe extern "C" fn(
        *mut MicrotaskQueue,
        Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
        *mut rt::c_void,
    ),
    pub perform_checkpoint: unsafe extern "C" fn(*mut MicrotaskQueue, *mut Isolate),
    pub is_running_microtasks: unsafe extern "C" fn(*const MicrotaskQueue) -> bool,
    pub get_microtasks_scope_depth: unsafe extern "C" fn(*const MicrotaskQueue) -> i32,
    pub set_microtasks_policy: unsafe extern "C" fn(*mut MicrotaskQueue, i32),
    pub get_microtasks_policy: unsafe extern "C" fn(*const MicrotaskQueue) -> i32,
}

unsafe extern "C" fn microtask_queue_vtable_destroy(p0: *mut MicrotaskQueue) { MicrotaskQueue::destroy(p0) }

unsafe extern "C" fn microtask_queue_vtable_delete(p0: *mut MicrotaskQueue) {
    MicrotaskQueue::destroy(p0);
    GarbageCollected::<MicrotaskQueue>::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn microtask_queue_vtable_get_human_readable_name(p0: *const MicrotaskQueue) -> *const i8 {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_trace(p0: *const MicrotaskQueue, p1: *mut Visitor) {
    MicrotaskQueue::trace(p0, p1)
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask(p0: *mut MicrotaskQueue, p1: *mut Isolate, p2: usize) {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask_2(
    p0: *mut MicrotaskQueue,
    p1: *mut Isolate,
    p2: Option<unsafe extern "C" fn(*mut rt::c_void)>,
    p3: *mut rt::c_void,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_enqueue_microtask_3(
    p0: *mut MicrotaskQueue,
    p1: *mut Isolate,
    p2: Option<unsafe extern "C" fn(usize)>,
    p3: usize,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_add_microtasks_completed_callback(
    p0: *mut MicrotaskQueue,
    p1: Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
    p2: *mut rt::c_void,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_remove_microtasks_completed_callback(
    p0: *mut MicrotaskQueue,
    p1: Option<unsafe extern "C" fn(*mut Isolate, *mut rt::c_void)>,
    p2: *mut rt::c_void,
) {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_perform_checkpoint(p0: *mut MicrotaskQueue, p1: *mut Isolate) {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_is_running_microtasks(p0: *const MicrotaskQueue) -> bool {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_get_microtasks_scope_depth(p0: *const MicrotaskQueue) -> i32 {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_set_microtasks_policy(p0: *mut MicrotaskQueue, p1: i32) {
    rt::pure_virtual()
}

unsafe extern "C" fn microtask_queue_vtable_get_microtasks_policy(p0: *const MicrotaskQueue) -> i32 {
    rt::pure_virtual()
}

pub static MICROTASK_QUEUE_VTABLE: rt::Const<(rt::VTable<MicrotaskQueueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MicrotaskQueueVtable {
        destroy: microtask_queue_vtable_destroy,
        delete: microtask_queue_vtable_delete,
        get_human_readable_name: microtask_queue_vtable_get_human_readable_name,
        trace: microtask_queue_vtable_trace,
        enqueue_microtask: microtask_queue_vtable_enqueue_microtask,
        enqueue_microtask_2: microtask_queue_vtable_enqueue_microtask_2,
        enqueue_microtask_3: microtask_queue_vtable_enqueue_microtask_3,
        add_microtasks_completed_callback: microtask_queue_vtable_add_microtasks_completed_callback,
        remove_microtasks_completed_callback: microtask_queue_vtable_remove_microtasks_completed_callback,
        perform_checkpoint: microtask_queue_vtable_perform_checkpoint,
        is_running_microtasks: microtask_queue_vtable_is_running_microtasks,
        get_microtasks_scope_depth: microtask_queue_vtable_get_microtasks_scope_depth,
        set_microtasks_policy: microtask_queue_vtable_set_microtasks_policy,
        get_microtasks_policy: microtask_queue_vtable_get_microtasks_policy,
    },
},));

impl MicrotasksScopeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::DoNotRunMicrotasks as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
