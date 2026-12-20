// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/stack.h

use crate::src::base::platform::platform;
use crate::src::d8::d8::{
    JoinAllWorkerAndIsolateThreadsClosure, MainClosure, QuitOnceClosure, WaitForAllWorkerAndIsolateThreadsClosure,
    WorkerTerminateAndWaitClosure,
};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::local_heap::ExecuteMainThreadWhileParkedClosure;

impl Stack {
    /// Push callee-saved registers to the stack, set the stack marker to the
    /// current stack top and invoke the callback.
    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_17(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>,
    ) {
        let _callback = rt::guard(&raw mut callback);
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_17),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_11(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_11),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_4(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_4),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure_7(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure_7),
        );
    }

    #[inline(always)]
    pub unsafe fn set_marker_and_callback_execute_main_thread_while_parked_closure(
        this: *mut Self,
        mut callback: ExecuteMainThreadWhileParkedClosure<MainClosure>,
    ) {
        Self::trampoline_callback_helper(
            this,
            &raw mut callback as *mut rt::c_void,
            Some(Self::set_marker_and_callback_impl_execute_main_thread_while_parked_closure),
        );
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_17(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>;
        ExecuteMainThreadWhileParkedClosure::<WorkerTerminateAndWaitClosure>::call_worker_terminate_and_wait_closure(
            callback,
        );
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_11(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<WaitForAllWorkerAndIsolateThreadsClosure>;
        ExecuteMainThreadWhileParkedClosure::<WaitForAllWorkerAndIsolateThreadsClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_4(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<QuitOnceClosure>;
        ExecuteMainThreadWhileParkedClosure::<QuitOnceClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure_7(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<JoinAllWorkerAndIsolateThreadsClosure>;
        ExecuteMainThreadWhileParkedClosure::<JoinAllWorkerAndIsolateThreadsClosure>::call_2(callback);
        (*stack).current_segment = previous_segment;
    }

    #[inline]
    pub unsafe fn set_marker_and_callback_impl_execute_main_thread_while_parked_closure(
        stack: *mut Self,
        argument: *mut rt::c_void,
        stack_end: *const rt::c_void,
    ) {
        let previous_segment = (*stack).current_segment;
        (*stack).current_segment.top = stack_end;
        platform::Stack::validate_stack_segment(
            (*stack).current_segment.start,
            (*stack).current_segment.top,
            (*stack).check_for_tls,
        );
        let callback = argument as *mut ExecuteMainThreadWhileParkedClosure<MainClosure>;
        ExecuteMainThreadWhileParkedClosure::<MainClosure>::call(callback);
        (*stack).current_segment = previous_segment;
    }
}
