// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::lib::absl::functional::function_ref::FunctionRef;
use crate::src::d8::d8::{
    JoinAllWorkerAndIsolateThreadsClosure, MainClosure, QuitOnceClosure, WaitForAllWorkerAndIsolateThreadsClosure,
    WorkerTerminateAndWaitClosure,
};
use crate::src::heap::local_heap::{ExecuteMainThreadWhileParkedClosure, LocalHeap};
use crate::src::heap::parked_scope::ParkedScope;
use rt::{Place as _, Ptr, Text as _};

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn park_and_execute_callback_worker_terminate_and_wait_closure(
        &self,
        mut callback: WorkerTerminateAndWaitClosure,
    ) {
        let _callback = rt::guard(callback.p());
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_quit_once_closure(&self, callback: QuitOnceClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_wait_for_all_worker_and_isolate_threads_closure(
        &self,
        callback: WaitForAllWorkerAndIsolateThreadsClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_join_all_worker_and_isolate_threads_closure(
        &self,
        callback: JoinAllWorkerAndIsolateThreadsClosure,
    ) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call(parked.p());
    }

    #[inline(always)]
    pub unsafe fn park_and_execute_callback_main_closure(&self, callback: MainClosure) {
        rt::scoped!(ParkedScope, parked = ParkedScope::new(self.p()));
        // Provide the parked scope as a witness, if the callback expects it.
        callback.call();
    }

    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked_worker_terminate_and_wait_closure(
        &self,
        mut callback: WorkerTerminateAndWaitClosure,
    ) {
        let _callback = rt::guard(callback.p());
        // DCHECK(is_main_thread());
        self.heap().stack_mut().set_marker_and_callback(FunctionRef::new::<
            ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>,
            _,
        >(Ptr::to(
            &mut rt::scoped(ExecuteMainThreadWhileParkedClosure::<WorkerTerminateAndWaitClosure> {
                this_: self.p(),
                callback: WorkerTerminateAndWaitClosure::new_move(callback.p()),
            })
            .0,
        )));
    }
}

impl ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure> {
    #[inline]
    pub unsafe fn call_worker_terminate_and_wait_closure(&self) {
        self.this_.park_and_execute_callback_worker_terminate_and_wait_closure(
            WorkerTerminateAndWaitClosure::new_move(self.callback.p()),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.callback.destroy(); }
}

impl rt::Destroy for ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>) {
        ExecuteMainThreadWhileParkedClosure::<WorkerTerminateAndWaitClosure>::destroy(&*this)
    }
}
