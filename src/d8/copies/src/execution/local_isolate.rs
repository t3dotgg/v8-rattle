// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h

use crate::src::d8::d8::WorkerTerminateAndWaitClosure;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::local_heap::LocalHeap;

impl LocalIsolate {
    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked_worker_terminate_and_wait_closure(
        this: *mut Self,
        mut callback: WorkerTerminateAndWaitClosure,
    ) {
        let _callback = rt::guard(&raw mut callback);
        LocalHeap::execute_main_thread_while_parked_worker_terminate_and_wait_closure(
            &raw mut (*this).heap,
            WorkerTerminateAndWaitClosure::new_move(&raw mut callback),
        );
    }
}
