// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-microtask-queue.h

use std::ptr;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::name_provider::NameProvider;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::Isolate;
use crate::src::execution::{isolate, microtask_queue};

/// Represents the microtask queue, where microtasks are stored and processed.
/// https://html.spec.whatwg.org/multipage/webappapis.html#microtask-queue
/// https://html.spec.whatwg.org/multipage/webappapis.html#enqueuejob(queuename,-job,-arguments)
/// https://html.spec.whatwg.org/multipage/webappapis.html#perform-a-microtask-checkpoint
///
/// A MicrotaskQueue instance may be associated to multiple Contexts by passing
/// it to Context::New(), and they can be detached by Context::detach_global().
/// The embedder must keep the MicrotaskQueue instance alive until all associated
/// Contexts are gone or detached.
///
/// Use the same instance of MicrotaskQueue for all Contexts that may access each
/// other synchronously. E.g. for Web embedding, use the same instance for all
/// origins that share the same URL scheme and eTLD+1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueue {
    pub base: NameProvider,
}

impl MicrotaskQueue {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_trace(this: *const Self, visitor: *mut Visitor) {
        ((**(this as *const *const MicrotaskQueueVtable)).trace)(this, visitor)
    }

    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { NameProvider::destroy(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new() };
        this.base.vptr = rt::table!(MICROTASK_QUEUE_VTABLE);
        this
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueueVtable {
    pub destroy: unsafe fn(*mut MicrotaskQueue),
    pub delete: unsafe fn(*mut MicrotaskQueue),
    pub get_human_readable_name: unsafe fn(*const MicrotaskQueue) -> *const i8,
    pub trace: unsafe fn(*const MicrotaskQueue, *mut Visitor),
    pub enqueue_microtask: unsafe fn(*mut MicrotaskQueue, *mut Isolate, usize),
    pub enqueue_microtask_2:
        unsafe fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub enqueue_microtask_3: unsafe fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe fn(usize)>, usize),
    pub add_microtasks_completed_callback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub remove_microtasks_completed_callback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub perform_checkpoint: unsafe fn(*mut MicrotaskQueue, *mut Isolate),
    pub is_running_microtasks: unsafe fn(*const MicrotaskQueue) -> bool,
    pub get_microtasks_scope_depth: unsafe fn(*const MicrotaskQueue) -> i32,
    pub set_microtasks_policy: unsafe fn(*mut MicrotaskQueue, i32),
    pub get_microtasks_policy: unsafe fn(*const MicrotaskQueue) -> i32,
}

#[cfg(not(feature = "libv8.so"))]
pub static MICROTASK_QUEUE_VTABLE: rt::Const<(rt::VTable<MicrotaskQueueVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MicrotaskQueueVtable {
        destroy: MicrotaskQueue::destroy,
        delete: |p0| unsafe {
            MicrotaskQueue::destroy(p0);
            GarbageCollected::<MicrotaskQueue>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: |p0| rt::pure_virtual(),
        trace: MicrotaskQueue::trace,
        enqueue_microtask: |p0, p1, p2| rt::pure_virtual(),
        enqueue_microtask_2: |p0, p1, p2, p3| rt::pure_virtual(),
        enqueue_microtask_3: |p0, p1, p2, p3| rt::pure_virtual(),
        add_microtasks_completed_callback: |p0, p1, p2| rt::pure_virtual(),
        remove_microtasks_completed_callback: |p0, p1, p2| rt::pure_virtual(),
        perform_checkpoint: |p0, p1| rt::pure_virtual(),
        is_running_microtasks: |p0| rt::pure_virtual(),
        get_microtasks_scope_depth: |p0| rt::pure_virtual(),
        set_microtasks_policy: |p0, p1| rt::pure_virtual(),
        get_microtasks_policy: |p0| rt::pure_virtual(),
    },
},));

/// This scope is used to control microtasks when MicrotasksPolicy::Scoped
/// is used on Isolate. In this mode every non-primitive call to V8 should be
/// done inside some MicrotasksScope.
/// Microtasks are executed when topmost MicrotasksScope marked as RunMicrotasks
/// exits.
/// DoNotRunMicrotasks should be used to annotate calls not intended to trigger
/// microtasks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotasksScope {
    pub i_isolate: *mut isolate::Isolate,
    pub microtask_queue: *mut microtask_queue::MicrotaskQueue,
    pub run: bool,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MicrotasksScopeType {
    RunMicrotasks,
    DoNotRunMicrotasks,
}

impl rt::Destroy for MicrotasksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MicrotasksScope) { MicrotasksScope::destroy(this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_microtask_queue.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
