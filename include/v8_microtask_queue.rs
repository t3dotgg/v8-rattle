// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-microtask-queue.h

use crate::include::cppgc::garbage_collected::{GarbageCollected_MicrotaskQueue, GarbageCollected_MicrotaskQueue_TYPE_INFO};
use crate::include::cppgc::name_provider::{NameProvider, NameProvider_TYPE_INFO};
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_microtask::MicrotasksPolicy;

pub static MicrotaskQueue_TYPE_INFO: rt::Const<rt::TypeInfo<rt::Bases<2>>> = rt::Const::new(rt::TypeInfo::with_bases(
    c"N2v814MicrotaskQueueE",
    0,
    [
        rt::BaseInfo::at(GarbageCollected_MicrotaskQueue_TYPE_INFO.p(), 0, true),
        rt::BaseInfo::at(NameProvider_TYPE_INFO.p(), 0, true),
    ],
));

// *
// Represents the microtask queue, where microtasks are stored and processed.
// https://html.spec.whatwg.org/multipage/webappapis.html#microtask-queue
// https://html.spec.whatwg.org/multipage/webappapis.html#enqueuejob(queuename,-job,-arguments)
// https://html.spec.whatwg.org/multipage/webappapis.html#perform-a-microtask-checkpoint
//
// A MicrotaskQueue instance may be associated to multiple Contexts by passing
// it to Context::New(), and they can be detached by Context::DetachGlobal().
// The embedder must keep the MicrotaskQueue instance alive until all associated
// Contexts are gone or detached.
//
// Use the same instance of MicrotaskQueue for all Contexts that may access each
// other synchronously. E.g. for Web embedding, use the same instance for all
// origins that share the same URL scheme and eTLD+1.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueue {
    pub base: NameProvider,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotaskQueue_vtable {
    pub destroy: unsafe fn(*mut MicrotaskQueue),
    pub delete: unsafe fn(*mut MicrotaskQueue),
    pub GetHumanReadableName: unsafe fn(*const MicrotaskQueue) -> *const i8,
    pub Trace: unsafe fn(*const MicrotaskQueue, *mut Visitor),
    pub EnqueueMicrotask: unsafe fn(*mut MicrotaskQueue, *mut Isolate, usize),
    pub EnqueueMicrotask_2:
        unsafe fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe fn(*mut rt::c_void)>, *mut rt::c_void),
    pub EnqueueMicrotask_3: unsafe fn(*mut MicrotaskQueue, *mut Isolate, Option<unsafe fn(usize)>, usize),
    pub AddMicrotasksCompletedCallback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub RemoveMicrotasksCompletedCallback:
        unsafe fn(*mut MicrotaskQueue, Option<unsafe fn(*mut Isolate, *mut rt::c_void)>, *mut rt::c_void),
    pub PerformCheckpoint: unsafe fn(*mut MicrotaskQueue, *mut Isolate),
    pub IsRunningMicrotasks: unsafe fn(*const MicrotaskQueue) -> bool,
    pub GetMicrotasksScopeDepth: unsafe fn(*const MicrotaskQueue) -> i32,
    pub SetMicrotasksPolicy: unsafe fn(*mut MicrotaskQueue, MicrotasksPolicy),
    pub GetMicrotasksPolicy: unsafe fn(*const MicrotaskQueue) -> MicrotasksPolicy,
}

pub static MicrotaskQueue_VTABLE: rt::Const<(rt::VTable<MicrotaskQueue_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: MicrotaskQueue_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: MicrotaskQueue_vtable {
        destroy: MicrotaskQueue::dtor,
        delete: |p0| unsafe {
            MicrotaskQueue::dtor(p0);
            GarbageCollected_MicrotaskQueue::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: |p0| rt::pure_virtual(),
        Trace: MicrotaskQueue::Trace,
        EnqueueMicrotask: |p0, p1, p2| rt::pure_virtual(),
        EnqueueMicrotask_2: |p0, p1, p2, p3| rt::pure_virtual(),
        EnqueueMicrotask_3: |p0, p1, p2, p3| rt::pure_virtual(),
        AddMicrotasksCompletedCallback: |p0, p1, p2| rt::pure_virtual(),
        RemoveMicrotasksCompletedCallback: |p0, p1, p2| rt::pure_virtual(),
        PerformCheckpoint: |p0, p1| rt::pure_virtual(),
        IsRunningMicrotasks: |p0| rt::pure_virtual(),
        GetMicrotasksScopeDepth: |p0| rt::pure_virtual(),
        SetMicrotasksPolicy: |p0, p1| rt::pure_virtual(),
        GetMicrotasksPolicy: |p0| rt::pure_virtual(),
    },
},));

impl MicrotaskQueue {
    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { NameProvider::dtor(this as *mut NameProvider); }

    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: NameProvider::new() };
        this.base.vptr = &raw const MicrotaskQueue_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

// *
// This scope is used to control microtasks when MicrotasksPolicy::kScoped
// is used on Isolate. In this mode every non-primitive call to V8 should be
// done inside some MicrotasksScope.
// Microtasks are executed when topmost MicrotasksScope marked as kRunMicrotasks
// exits.
// kDoNotRunMicrotasks should be used to annotate calls not intended to trigger
// microtasks.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MicrotasksScope {
    pub i_isolate_: *mut crate::src::execution::isolate::Isolate,
    pub microtask_queue_: *mut crate::src::execution::microtask_queue::MicrotaskQueue,
    pub run_: bool,
}

impl rt::Destroy for MicrotasksScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MicrotasksScope) { MicrotasksScope::dtor(this) }
}

pub type MicrotasksScope_Type = u32;
impl MicrotasksScope {
    pub const kRunMicrotasks: MicrotasksScope_Type = 0;
    pub const kDoNotRunMicrotasks: MicrotasksScope_Type = 1;
}
