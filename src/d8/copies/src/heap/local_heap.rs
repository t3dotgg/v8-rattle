// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::src::d8::d8::WorkerTerminateAndWaitClosure;
use crate::src::heap::base::stack::Stack;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, LocalHeap};
use crate::src::heap::parked_scope::ParkedScope;

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn park_and_execute_callback_worker_terminate_and_wait_closure(
        this: *mut Self,
        mut callback: WorkerTerminateAndWaitClosure,
    ) {
        let _callback = rt::guard(&raw mut callback);
        rt::scoped!(ParkedScope, parked = ParkedScope::new(this));
        // Provide the parked scope as a witness, if the callback expects it.
        WorkerTerminateAndWaitClosure::call(&raw mut callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked_worker_terminate_and_wait_closure(
        this: *mut Self,
        mut callback: WorkerTerminateAndWaitClosure,
    ) {
        let _callback = rt::guard(&raw mut callback);
        // DCHECK(is_main_thread());
        Stack::set_marker_and_callback(
            Heap::stack_mut(Self::heap(this)),
            FunctionRef::new::<
                ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>,
                *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>,
            >(
                &mut rt::scoped(ExecuteMainThreadWhileParkedClosure::<WorkerTerminateAndWaitClosure> {
                    this_: this,
                    callback: WorkerTerminateAndWaitClosure::new_move(&raw mut callback),
                })
                .0,
            ),
        );
    }
}

impl ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure> {
    #[inline]
    pub unsafe fn call_worker_terminate_and_wait_closure(this: *mut Self) {
        LocalHeap::park_and_execute_callback_worker_terminate_and_wait_closure(
            (*this).this_,
            WorkerTerminateAndWaitClosure::new_move(&raw mut (*this).callback),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { WorkerTerminateAndWaitClosure::destroy(&raw mut (*this).callback); }
}

impl rt::Destroy for ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>) {
        ExecuteMainThreadWhileParkedClosure::<WorkerTerminateAndWaitClosure>::destroy(this)
    }
}
