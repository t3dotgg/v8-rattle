// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/vm-state-inl.h, src/execution/vm-state.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::include::v8_exception::ExceptionContext;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_unwinder::StateTag;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::Counters;
use crate::src::logging::counters_scopes::PauseNestedTimedHistogramScope;

/// Logging and profiling. A StateTag represents a possible state of the VM. The
/// logger maintains a stack of these. Creating a VMState object enters a state
/// by pushing on the stack, and destroying a VMState object leaves a state by
/// popping the current state from the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VMState<const TAG: u16> {
    pub isolate: *mut Isolate,
    pub previous_tag: StateTag,
}

impl<const TAG: u16> rt::Destroy for VMState<TAG> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VMState<TAG>) { VMState::<TAG>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalCallbackScope {
    pub callback: usize,
    /// v8::FunctionCallbackInfo* or v8::PropertyCallbackInfo* or nullptr.
    pub callback_info: *const rt::c_void,
    pub previous_scope: *mut ExternalCallbackScope,
    pub vm_state: VMState<{ StateTag::EXTERNAL as u16 }>,
    pub exception_context: ExceptionContext,
    pub pause_timed_histogram_scope: PauseNestedTimedHistogramScope,
}

impl ExternalCallbackScope {
    #[inline]
    pub unsafe fn callback(this: *mut Self) -> usize { (*this).callback }

    #[inline]
    pub unsafe fn callback_entrypoint_address(this: *mut Self) -> *mut usize {
        if (*this).callback == NULL_ADDRESS {
            return std::ptr::null_mut::<usize>();
        }
        &raw mut (*this).callback
    }

    #[inline]
    pub unsafe fn previous(this: *mut Self) -> *mut Self { (*this).previous_scope }

    #[inline]
    pub unsafe fn exception_context(this: *const Self) -> ExceptionContext { (*this).exception_context }

    #[inline]
    pub unsafe fn callback_info(this: *mut Self) -> *const rt::c_void { (*this).callback_info }
}

impl rt::Destroy for ExternalCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExternalCallbackScope) { ExternalCallbackScope::destroy(this) }
}

// Include the non-inl header before the rest of the headers.

#[inline]
pub unsafe fn to_string(state: StateTag) -> *const i8 {
    match state {
        StateTag::JS => c"JS".as_ptr(),
        StateTag::GC => c"GC".as_ptr(),
        StateTag::PARSER => c"PARSER".as_ptr(),
        StateTag::BYTECODE_COMPILER => c"BYTECODE_COMPILER".as_ptr(),
        StateTag::COMPILER => c"COMPILER".as_ptr(),
        StateTag::OTHER => c"OTHER".as_ptr(),
        StateTag::EXTERNAL => c"EXTERNAL".as_ptr(),
        StateTag::ATOMICS_WAIT => c"ATOMICS_WAIT".as_ptr(),
        StateTag::IDLE => c"IDLE".as_ptr(),
        StateTag::IDLE_EXTERNAL => c"IDLE_EXTERNAL".as_ptr(),
        StateTag::LOGGING => c"LOGGING".as_ptr(),
    }
}

impl<const TAG: u16> VMState<TAG> {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let this = Self { isolate, previous_tag: Isolate::current_vm_state(isolate) };
        Isolate::set_current_vm_state(this.isolate, StateTag::state_tag(TAG));
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Isolate::set_current_vm_state((*this).isolate, (*this).previous_tag); }
}

impl<const TAG: u16> New<*mut Isolate, false, (), (), (), false> for VMState<TAG> {
    #[inline(always)]
    unsafe fn new(isolate: *mut Isolate) -> Self { VMState::<TAG>::new(isolate) }
}

impl<const TAG: u16> Destroy<(), (), (), 0, 0, 0> for VMState<TAG> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VMState::<TAG>::destroy(this) }
}

impl ExternalCallbackScope {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        callback: usize,
        exception_context: ExceptionContext,
        callback_info: *const rt::c_void,
    ) {
        (*this).callback = callback;
        (*this).callback_info = callback_info;
        (*this).previous_scope = Isolate::external_callback_scope(isolate);
        (*this).vm_state = VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate);
        (*this).exception_context = exception_context;
        (*this).pause_timed_histogram_scope =
            PauseNestedTimedHistogramScope::new(Counters::execute(Isolate::counters(isolate)));
        Isolate::set_external_callback_scope((*this).vm_state.isolate, this);
        // The external callback might be called via different code paths and on some
        // of them it's not guaranteed that the topmost_script_having_context value
        // is still valid (in particular, when the callback call is initiated by
        // embedder via V8 Api). So, clear it to ensure correctness of
        // Isolate::get_incumbent_context().
        Isolate::clear_topmost_script_having_context((*this).vm_state.isolate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Isolate::set_external_callback_scope((*this).vm_state.isolate, (*this).previous_scope);
        // JS code might have been executed by the callback and it could have changed
        // {topmost_script_having_context}, clear it to ensure correctness of
        // Isolate::get_incumbent_context() in case it'll be called after returning
        // from the callback.
        Isolate::clear_topmost_script_having_context((*this).vm_state.isolate);
        PauseNestedTimedHistogramScope::destroy(&raw mut (*this).pause_timed_histogram_scope);
        VMState::<{ StateTag::EXTERNAL as u16 }>::destroy(&raw mut (*this).vm_state);
    }

    #[inline]
    pub unsafe fn js_stack_comparable_address(this: *mut Self) -> usize { this as usize }
}
