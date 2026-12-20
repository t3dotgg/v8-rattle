// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/vm-state-inl.h, src/execution/vm-state.h

use crate::include::v8_exception::ExceptionContext;
use crate::include::v8_internal::kNullAddress;
use crate::include::v8_unwinder::{
    ATOMICS_WAIT, BYTECODE_COMPILER, COMPILER, EXTERNAL, GC, IDLE, IDLE_EXTERNAL, JS, LOGGING, OTHER, PARSER, StateTag,
};
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::PauseNestedTimedHistogramScope;

// Include the non-inl header before the rest of the headers.

#[inline]
pub unsafe fn ToString(state: StateTag) -> *const i8 {
    match state {
        JS => return c"JS".as_ptr(),
        GC => return c"GC".as_ptr(),
        PARSER => return c"PARSER".as_ptr(),
        BYTECODE_COMPILER => return c"BYTECODE_COMPILER".as_ptr(),
        COMPILER => return c"COMPILER".as_ptr(),
        OTHER => return c"OTHER".as_ptr(),
        EXTERNAL => return c"EXTERNAL".as_ptr(),
        ATOMICS_WAIT => return c"ATOMICS_WAIT".as_ptr(),
        IDLE => return c"IDLE".as_ptr(),
        IDLE_EXTERNAL => return c"IDLE_EXTERNAL".as_ptr(),
        LOGGING => return c"LOGGING".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

impl<const Tag: u16> VMState<Tag> {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate_: isolate, previous_tag_: Isolate::current_vm_state(isolate) };
        Isolate::set_current_vm_state(this.isolate_, Tag);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Isolate::set_current_vm_state((*this).isolate_, (*this).previous_tag_); }
}

impl ExternalCallbackScope {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        callback: usize,
        exception_context: ExceptionContext,
        callback_info: *const rt::c_void,
    ) {
        (*this).callback_ = callback;
        (*this).callback_info_ = callback_info;
        (*this).previous_scope_ = Isolate::external_callback_scope(isolate);
        (*this).vm_state_ = VMState::<6>::new(isolate);
        (*this).exception_context_ = exception_context;
        (*this).pause_timed_histogram_scope_ =
            PauseNestedTimedHistogramScope::new(Counters::execute(Isolate::counters(isolate)));
        Isolate::set_external_callback_scope((*this).vm_state_.isolate_, this);
        // The external callback might be called via different code paths and on some
        // of them it's not guaranteed that the topmost_script_having_context value
        // is still valid (in particular, when the callback call is initiated by
        // embedder via V8 Api). So, clear it to ensure correctness of
        // Isolate::GetIncumbentContext().
        Isolate::clear_topmost_script_having_context((*this).vm_state_.isolate_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Isolate::set_external_callback_scope((*this).vm_state_.isolate_, (*this).previous_scope_);
        // JS code might have been executed by the callback and it could have changed
        // {topmost_script_having_context}, clear it to ensure correctness of
        // Isolate::GetIncumbentContext() in case it'll be called after returning
        // from the callback.
        Isolate::clear_topmost_script_having_context((*this).vm_state_.isolate_);
        PauseNestedTimedHistogramScope::dtor(&raw mut (*this).pause_timed_histogram_scope_);
        VMState::<6>::dtor(&raw mut (*this).vm_state_);
    }

    #[inline]
    pub unsafe fn JSStackComparableAddress(this: *mut Self) -> usize { this as usize }
}

/// Logging and profiling. A StateTag represents a possible state of the VM. The
/// logger maintains a stack of these. Creating a VMState object enters a state
/// by pushing on the stack, and destroying a VMState object leaves a state by
/// popping the current state from the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VMState<const Tag: u16> {
    pub isolate_: *mut Isolate,
    pub previous_tag_: StateTag,
}

impl<const Tag: u16> rt::Destroy for VMState<Tag> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VMState<Tag>) { VMState::<Tag>::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalCallbackScope {
    pub callback_: usize,
    /// v8::FunctionCallbackInfo* or v8::PropertyCallbackInfo* or nullptr.
    pub callback_info_: *const rt::c_void,
    pub previous_scope_: *mut ExternalCallbackScope,
    pub vm_state_: VMState<6>,
    pub exception_context_: ExceptionContext,
    pub pause_timed_histogram_scope_: PauseNestedTimedHistogramScope,
}

impl rt::Destroy for ExternalCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExternalCallbackScope) { ExternalCallbackScope::dtor(this) }
}

impl ExternalCallbackScope {
    #[inline]
    pub unsafe fn callback(this: *mut Self) -> usize { (*this).callback_ }

    #[inline]
    pub unsafe fn callback_entrypoint_address(this: *mut Self) -> *mut usize {
        if (*this).callback_ == kNullAddress {
            return std::ptr::null_mut::<usize>();
        }
        &raw mut (*this).callback_
    }

    #[inline]
    pub unsafe fn previous(this: *mut Self) -> *mut Self { (*this).previous_scope_ }

    #[inline]
    pub unsafe fn exception_context(this: *const Self) -> ExceptionContext { (*this).exception_context_ }

    #[inline]
    pub unsafe fn callback_info(this: *mut Self) -> *const rt::c_void { (*this).callback_info_ }
}
