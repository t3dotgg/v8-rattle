// Copyright 2010 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/vm-state-inl.h, src/execution/vm-state.h

use crate::include::v8_exception::ExceptionContext;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::include::v8_maybe::NewWithZone;
use crate::include::v8_unwinder::StateTag;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters_scopes::PauseNestedTimedHistogramScope;
use rt::{Place as _, Ptr, Text as _};

/// Logging and profiling. A StateTag represents a possible state of the VM. The
/// logger maintains a stack of these. Creating a VMState object enters a state
/// by pushing on the stack, and destroying a VMState object leaves a state by
/// popping the current state from the stack.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VMState<const TAG: u16> {
    pub isolate: Ptr<Isolate>,
    pub previous_tag: StateTag,
}

impl<const TAG: u16> rt::Destroy for VMState<TAG> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VMState<TAG>) { VMState::<TAG>::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalCallbackScope {
    pub callback: usize,
    /// v8::FunctionCallbackInfo* or v8::PropertyCallbackInfo* or nullptr.
    pub callback_info: Ptr<rt::c_void>,
    pub previous_scope: Ptr<ExternalCallbackScope>,
    pub vm_state: VMState<{ StateTag::EXTERNAL as u16 }>,
    pub exception_context: ExceptionContext,
    pub pause_timed_histogram_scope: PauseNestedTimedHistogramScope,
}

impl ExternalCallbackScope {
    #[inline]
    pub unsafe fn callback(&self) -> usize { self.callback }

    #[inline]
    pub unsafe fn callback_entrypoint_address(&self) -> Ptr<usize> {
        if self.callback == NULL_ADDRESS {
            return Ptr::null();
        }
        self.callback.p()
    }

    #[inline]
    pub unsafe fn previous(&self) -> Ptr<Self> { self.previous_scope }

    #[inline]
    pub unsafe fn exception_context(&self) -> ExceptionContext { self.exception_context }

    #[inline]
    pub unsafe fn callback_info(&self) -> Ptr<rt::c_void> { self.callback_info }
}

impl rt::Destroy for ExternalCallbackScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExternalCallbackScope) { ExternalCallbackScope::destroy(&*this) }
}

// Include the non-inl header before the rest of the headers.

#[inline]
pub unsafe fn to_string(state: StateTag) -> Ptr<i8> {
    match state {
        StateTag::JS => c"JS".p(),
        StateTag::GC => c"GC".p(),
        StateTag::PARSER => c"PARSER".p(),
        StateTag::BYTECODE_COMPILER => c"BYTECODE_COMPILER".p(),
        StateTag::COMPILER => c"COMPILER".p(),
        StateTag::OTHER => c"OTHER".p(),
        StateTag::EXTERNAL => c"EXTERNAL".p(),
        StateTag::ATOMICS_WAIT => c"ATOMICS_WAIT".p(),
        StateTag::IDLE => c"IDLE".p(),
        StateTag::IDLE_EXTERNAL => c"IDLE_EXTERNAL".p(),
        StateTag::LOGGING => c"LOGGING".p(),
    }
}

impl<const TAG: u16> VMState<TAG> {
    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let this = Self { isolate, previous_tag: isolate.current_vm_state() };
        this.isolate.set_current_vm_state(StateTag::from_raw(TAG));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.isolate.set_current_vm_state(self.previous_tag); }
}

impl<const TAG: u16> NewWithZone<Ptr<Isolate>, false, (), (), (), false> for VMState<TAG> {
    #[inline(always)]
    unsafe fn new(isolate: Ptr<Isolate>) -> Self { VMState::<TAG>::new(isolate) }
}

impl ExternalCallbackScope {
    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        callback: usize,
        exception_context: ExceptionContext,
        callback_info: Ptr<rt::c_void>,
    ) {
        self.m().callback = callback;
        self.m().callback_info = callback_info;
        self.m().previous_scope = isolate.external_callback_scope();
        self.m().vm_state = VMState::<{ StateTag::EXTERNAL as u16 }>::new(isolate);
        self.m().exception_context = exception_context;
        self.m().pause_timed_histogram_scope = PauseNestedTimedHistogramScope::new(isolate.counters().execute());
        self.vm_state.isolate.set_external_callback_scope(self.p());
        // The external callback might be called via different code paths and on some
        // of them it's not guaranteed that the topmost_script_having_context value
        // is still valid (in particular, when the callback call is initiated by
        // embedder via V8 Api). So, clear it to ensure correctness of
        // Isolate::get_incumbent_context().
        self.vm_state.isolate.clear_topmost_script_having_context();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.vm_state.isolate.set_external_callback_scope(self.previous_scope);
        // JS code might have been executed by the callback and it could have changed
        // {topmost_script_having_context}, clear it to ensure correctness of
        // Isolate::get_incumbent_context() in case it'll be called after returning
        // from the callback.
        self.vm_state.isolate.clear_topmost_script_having_context();
        self.pause_timed_histogram_scope.destroy();
        self.vm_state.destroy();
    }

    #[inline]
    pub unsafe fn js_stack_comparable_address(&self) -> usize { self.p().raw() as usize }
}
