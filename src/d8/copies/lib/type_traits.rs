// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::src::d8::d8::WorkerTerminateAndWaitClosure;
use crate::src::heap::local_heap::ExecuteMainThreadWhileParkedClosure;

#[inline]
pub unsafe fn __invoke(__args: *mut ExecuteMainThreadWhileParkedClosure<WorkerTerminateAndWaitClosure>) {
    ExecuteMainThreadWhileParkedClosure::<WorkerTerminateAndWaitClosure>::call_worker_terminate_and_wait_closure(
        __args,
    );
}
