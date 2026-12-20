// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/local-isolate-inl.h

use crate::src::d8::d8::{Shell_Main_Lambda, Shell_QuitOnce_Lambda, Shell_WorkerTerminateAndWait_Lambda};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::heap::local_heap::LocalHeap;

impl LocalIsolate {
    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_c3bc4(
        this: *mut Self,
        mut callback: Shell_WorkerTerminateAndWait_Lambda,
    ) {
        let _callback = rt::guard(&raw mut callback);
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_b3a1b(
            &raw mut (*this).heap_,
            Shell_WorkerTerminateAndWait_Lambda::new(&raw mut callback),
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_c31a7(
        this: *mut Self,
        callback: Shell_QuitOnce_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_9833b(&raw mut (*this).heap_, callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_53_3f852(
        this: *mut Self,
        callback: Shell_Main_Lambda,
    ) {
        LocalHeap::internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_5395f(&raw mut (*this).heap_, callback);
    }
}
