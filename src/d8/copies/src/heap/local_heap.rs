// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/local-heap-inl.h

use crate::src::d8::d8::{
    JoinAllWorkerAndIsolateThreads_Lambda, Shell_Main_Lambda, Shell_QuitOnce_Lambda,
    Shell_WorkerTerminateAndWait_Lambda, WaitForAllWorkerAndIsolateThreads_Lambda,
};
use crate::src::heap::base::stack::Stack;
use crate::src::heap::heap::Heap;
use crate::src::heap::local_heap::{LocalHeap, LocalHeap_ExecuteMainThreadWhileParked_Lambda};
use crate::src::heap::parked_scope::ParkedScope;

impl LocalHeap {
    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_07e83(
        this: *mut Self,
        mut callback: Shell_WorkerTerminateAndWait_Lambda,
    ) {
        let _callback = rt::guard(&raw mut callback);
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        Shell_WorkerTerminateAndWait_Lambda::call(&raw mut callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_f9019(
        this: *mut Self,
        callback: Shell_QuitOnce_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        Shell_QuitOnce_Lambda::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_d0cfe(
        this: *mut Self,
        callback: WaitForAllWorkerAndIsolateThreads_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        WaitForAllWorkerAndIsolateThreads_Lambda::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_b8a1c(
        this: *mut Self,
        callback: JoinAllWorkerAndIsolateThreads_Lambda,
    ) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        JoinAllWorkerAndIsolateThreads_Lambda::call(&raw const callback, &raw const parked);
    }

    #[inline(always)]
    pub unsafe fn internal_ParkAndExecuteCallback_Lambda_Lambda_59_fc1e5(this: *mut Self, callback: Shell_Main_Lambda) {
        let mut parked = ParkedScope::new(this);
        let _parked = rt::guard(&raw mut parked);
        // Provide the parked scope as a witness, if the callback expects it.
        Shell_Main_Lambda::call(&raw const callback);
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_b3a1b(
        this: *mut Self,
        mut callback: Shell_WorkerTerminateAndWait_Lambda,
    ) {
        let _callback = rt::guard(&raw mut callback);
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_2a4d8(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Shell_WorkerTerminateAndWait_Lambda> {
                this_: this,
                callback: Shell_WorkerTerminateAndWait_Lambda::new(&raw mut callback),
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_9833b(
        this: *mut Self,
        callback: Shell_QuitOnce_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_f34fb(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Shell_QuitOnce_Lambda> { this_: this, callback },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_6693b(
        this: *mut Self,
        callback: WaitForAllWorkerAndIsolateThreads_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_7d9c8(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<WaitForAllWorkerAndIsolateThreads_Lambda> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_25da7(
        this: *mut Self,
        callback: JoinAllWorkerAndIsolateThreads_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_c2f05(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<JoinAllWorkerAndIsolateThreads_Lambda> {
                this_: this,
                callback,
            },
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ExecuteMainThreadWhileParked_Lambda_Lambda_94_5395f(
        this: *mut Self,
        callback: Shell_Main_Lambda,
    ) {
        Stack::base_SetMarkerAndCallback_Lambda_Lambda_72_944a6(
            Heap::stack(Self::heap(this)),
            LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Shell_Main_Lambda> { this_: this, callback },
        );
    }
}

impl rt::Destroy for LocalHeap_ExecuteMainThreadWhileParked_Lambda<Shell_WorkerTerminateAndWait_Lambda> {
    #[inline(always)]
    unsafe fn destroy(this: *mut LocalHeap_ExecuteMainThreadWhileParked_Lambda<Shell_WorkerTerminateAndWait_Lambda>) {
        LocalHeap_ExecuteMainThreadWhileParked_Lambda::<Shell_WorkerTerminateAndWait_Lambda>::dtor(this)
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<Shell_WorkerTerminateAndWait_Lambda> {
    #[inline]
    pub unsafe fn internal_call_ea55d(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_07e83(
            (*this).this_,
            Shell_WorkerTerminateAndWait_Lambda::new(&raw mut (*this).callback),
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Shell_WorkerTerminateAndWait_Lambda::dtor(&raw mut (*this).callback); }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<Shell_QuitOnce_Lambda> {
    #[inline]
    pub unsafe fn internal_call_ef0d9(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_f9019((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<WaitForAllWorkerAndIsolateThreads_Lambda> {
    #[inline]
    pub unsafe fn internal_call_6f5b4(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_d0cfe((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<JoinAllWorkerAndIsolateThreads_Lambda> {
    #[inline]
    pub unsafe fn internal_call_26c23(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_b8a1c((*this).this_, (*this).callback);
    }
}

impl LocalHeap_ExecuteMainThreadWhileParked_Lambda<Shell_Main_Lambda> {
    #[inline]
    pub unsafe fn internal_call_76971(this: *mut Self) {
        LocalHeap::internal_ParkAndExecuteCallback_Lambda_Lambda_59_fc1e5((*this).this_, (*this).callback);
    }
}
