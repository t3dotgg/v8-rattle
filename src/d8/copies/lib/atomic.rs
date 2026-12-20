//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h, third_party/libc++/src/include/__atomic/clear_padding.h, third_party/libc++/src/include/__atomic/support/c11.h

use crate::lib::atomic::{
    AtomicWorkerState, __atomic_base, __cxx_atomic_base_impl, __cxx_atomic_impl, __to_failure_order, memory_order,
};
use crate::src::d8::d8::WorkerState;

impl __atomic_base<WorkerState, __cxx_atomic_base_impl<WorkerState>> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __a: __cxx_atomic_impl::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::new(WorkerState::Ready),
            _of: std::marker::PhantomData,
        }
    }
}

impl AtomicWorkerState {
    #[inline]
    pub unsafe fn new_worker_state() -> Self {
        Self {
            base: __atomic_base::<WorkerState, __cxx_atomic_base_impl<WorkerState>>::new(),
            _of: std::marker::PhantomData,
        }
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

pub unsafe fn __cxx_atomic_compare_exchange_strong(
    __a: *mut __cxx_atomic_base_impl<WorkerState>,
    __expected: *mut WorkerState,
    __value: WorkerState,
    __success: memory_order,
    __failure: memory_order,
) -> bool {
    __atomic_cas_with_clear_padding(
        __expected,
        __value,
        move |__expected_or_copy: *mut WorkerState, __value_maybe_padding_cleared: WorkerState| {
            rt::atomic_compare_exchange_strong(
                &raw mut (*__a).__a_value,
                __expected_or_copy,
                __value_maybe_padding_cleared,
                __success as i32,
                __to_failure_order(__failure) as i32,
            )
        },
    )
}
