//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h, third_party/libc++/src/include/__atomic/clear_padding.h

use std::marker::PhantomData;
use crate::lib::atomic::{AtomicWorkerState, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl};
use crate::src::d8::d8::WorkerState;

impl __atomic_base<WorkerState, __cxx_atomic_base_impl<WorkerState>> {
    #[inline]
    pub unsafe fn new() -> Self { Self { __a: __cxx_atomic_impl::new(WorkerState::Ready), _of: PhantomData } }
}

impl AtomicWorkerState {
    #[inline]
    pub unsafe fn new_worker_state() -> Self {
        Self { base: __atomic_base::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::new(), _of: PhantomData }
    }
}

/// clang fails to inline the function when the memory order is a constant
#[inline(always)]
pub unsafe fn __atomic_cas_with_clear_padding(
    __expected: *mut WorkerState,
    __value: WorkerState,
    __cas_func: impl Fn(*mut WorkerState, WorkerState) -> bool + Copy,
) -> bool {
    __cas_func(__expected, __value)
}
