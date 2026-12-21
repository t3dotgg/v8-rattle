//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__atomic/atomic.h

use std::marker::PhantomData;
use crate::lib::atomic::{AtomicBaseFalse, __cxx_atomic_base_impl, __cxx_atomic_impl};
use crate::src::d8::d8::WorkerState;
use rt::{Place as _, Ptr, Text as _};

impl AtomicBaseFalse<WorkerState, __cxx_atomic_base_impl<WorkerState>> {
    #[inline]
    pub unsafe fn new_worker_state() -> Self {
        Self { __a: __cxx_atomic_impl::new(WorkerState::Ready), _of: PhantomData }
    }
}
