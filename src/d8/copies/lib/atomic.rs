//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use crate::lib::atomic::{AtomicBaseWorkerState, CxxAtomicImplWorkerState, atomic};
use crate::src::d8::d8::WorkerState;

impl AtomicBaseWorkerState {
    #[inline]
    pub unsafe fn new_worker_state() -> Self {
        Self { __a: CxxAtomicImplWorkerState::new(WorkerState::Ready), _of: std::marker::PhantomData }
    }
}

impl atomic<WorkerState, AtomicBaseWorkerState> {
    #[inline]
    pub unsafe fn new_worker_state() -> Self {
        Self { base: AtomicBaseWorkerState::new_worker_state(), _of: std::marker::PhantomData }
    }
}
