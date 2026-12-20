// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h
// What libv8.so has in another form than include/v8_persistent_handle.rs, or alone.

use super::*;
use crate::include::v8_context::Context;
use crate::include::v8_promise::Promise;
use crate::include::v8_weak_callback_info::WeakCallbackInfoVoid;
use crate::src::debug::debug_interface::Script;
use crate::src::inspector::inspected_context::WeakCallbackData;
use crate::src::inspector::v8_debugger_script::V8DebuggerScript;
use crate::src::profiler::allocation_tracker::AllocationTrackerScriptData;
use crate::src::profiler::sampling_heap_profiler::SamplingHeapProfilerSample;

impl<T: Copy> PersistentBase<T> {
    /// Install a finalization callback on this object.
    /// NOTE: There is no guarantee as to *when* or even *if* the callback is
    /// invoked. The invocation is performed solely on a best effort basis.
    /// As always, GC-based finalization should *not* be relied upon for any
    /// critical form of resource management!
    ///
    /// The callback is supposed to reset the handle. No further V8 API may be
    /// called in this callback. In case additional work involving V8 needs to be
    /// done, a second callback can be scheduled using
    /// WeakCallbackInfo<void>::set_second_pass_callback.
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter_void(
        this: *mut Self,
        parameter: *mut rt::c_void,
        callback: Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase), parameter, callback, type_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentHandleVisitorVtable {
    pub destroy: unsafe extern "C" fn(*mut PersistentHandleVisitor),
    pub delete: unsafe extern "C" fn(*mut PersistentHandleVisitor),
    pub visit_persistent_handle: unsafe extern "C" fn(*mut PersistentHandleVisitor, *mut Persistent<Value>, u16),
}

unsafe extern "C" fn persistent_handle_visitor_vtable_destroy(p0: *mut PersistentHandleVisitor) {
    PersistentHandleVisitor::destroy(p0)
}

unsafe extern "C" fn persistent_handle_visitor_vtable_delete(p0: *mut PersistentHandleVisitor) {
    PersistentHandleVisitor::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn persistent_handle_visitor_vtable_visit_persistent_handle(
    p0: *mut PersistentHandleVisitor,
    p1: *mut Persistent<Value>,
    p2: u16,
) {
    PersistentHandleVisitor::visit_persistent_handle(p0, p1, p2)
}

pub static PERSISTENT_HANDLE_VISITOR_VTABLE: rt::Const<(rt::VTable<PersistentHandleVisitorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: PersistentHandleVisitorVtable {
            destroy: persistent_handle_visitor_vtable_destroy,
            delete: persistent_handle_visitor_vtable_delete,
            visit_persistent_handle: persistent_handle_visitor_vtable_visit_persistent_handle,
        },
    },));

impl PersistentBase<Context> {
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter(
        this: *mut Self,
        parameter: *mut WeakCallbackData,
        callback: Option<unsafe fn(*const WeakCallbackInfo<WeakCallbackData>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(
            *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>(rt::fn_address(
                callback,
            )),
            type_,
        );
    }
}

impl PersistentBase<Promise> {
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter(
        this: *mut Self,
        parameter: *mut isize,
        callback: Option<unsafe fn(*const WeakCallbackInfo<isize>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(
            *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>(rt::fn_address(
                callback,
            )),
            type_,
        );
    }
}

impl PersistentBase<Value> {
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter_sampling_heap_profiler_sample(
        this: *mut Self,
        parameter: *mut SamplingHeapProfilerSample,
        callback: Option<unsafe fn(*const WeakCallbackInfo<SamplingHeapProfilerSample>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(
            *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>(rt::fn_address(
                callback,
            )),
            type_,
        );
    }
}

impl PersistentBase<Script> {
    #[inline(always)]
    pub unsafe fn set_weak_with_parameter(
        this: *mut Self,
        parameter: *mut AllocationTrackerScriptData,
        callback: Option<unsafe fn(*const WeakCallbackInfo<AllocationTrackerScriptData>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(
            *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>(rt::fn_address(
                callback,
            )),
            type_,
        );
    }

    #[inline(always)]
    pub unsafe fn set_weak_with_parameter_v8_debugger_script(
        this: *mut Self,
        parameter: *mut V8DebuggerScript,
        callback: Option<unsafe fn(*const WeakCallbackInfo<V8DebuggerScript>)>,
        type_: WeakCallbackType,
    ) {
        make_weak_usize(
            *IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::c_fn_from_address::<Option<unsafe extern "C" fn(*const WeakCallbackInfoVoid)>>(rt::fn_address(
                callback,
            )),
            type_,
        );
    }
}
