// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h

use crate::src::d8::d8::WorkerTerminateAndWaitClosure;
use crate::src::execution::local_isolate::LocalIsolate;
use rt::{Place as _, Ptr, Text as _};

impl LocalIsolate {
    #[inline(always)]
    pub unsafe fn execute_main_thread_while_parked_worker_terminate_and_wait_closure(
        &self,
        mut callback: WorkerTerminateAndWaitClosure,
    ) {
        let _callback = rt::guard(callback.p());
        self.heap.execute_main_thread_while_parked_worker_terminate_and_wait_closure(
            WorkerTerminateAndWaitClosure::new_move(callback.p()),
        );
    }
}
