// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-microtask-queue.h

use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::name_provider::NameProvider;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::Isolate;
use crate::src::execution::{isolate, microtask_queue};
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::trace_trait::DynTrace;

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

rt::derives!(MicrotaskQueue, base: NameProvider);

impl MicrotaskQueue {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_trace(&self, visitor: Ptr<Visitor>) {
        ((*self.p().cast::<Ptr<MicrotaskQueueVtable>>()).trace)(self.p().raw(), visitor.raw())
    }

    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}

    #[inline]
    pub unsafe fn destroy(&self) { NameProvider::destroy(self); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new() };
        this.vptr = Ptr::new(rt::table!(MICROTASK_QUEUE_VTABLE));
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
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<MicrotaskQueue>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| rt::pure_virtual(),
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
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

#[cfg(not(feature = "libv8.so"))]
rt::forward!(MicrotaskQueue as DynTrace: dyn_trace(&self, visitor: Ptr<Visitor>) = Self::dyn_trace);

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
    pub i_isolate: Ptr<isolate::Isolate>,
    pub microtask_queue: Ptr<microtask_queue::MicrotaskQueue>,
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
    unsafe fn destroy(this: *mut MicrotasksScope) { MicrotasksScope::destroy(&*this) }
}

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_microtask_queue.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
