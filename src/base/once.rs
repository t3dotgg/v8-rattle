// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.cc, src/base/once.h

use crate::imports::sched_yield;
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELEASE, __atomic_base, atomic};
use crate::lib::functional::{ConstructFuzzOneClosure, __policy_func, __policy_storage, function_6};
use rt::{Place as _, Ptr, Text as _};

pub type Enum = u8;
pub const ONCE_STATE_UNINITIALIZED: Enum = 0;
pub const ONCE_STATE_EXECUTING_FUNCTION: Enum = 1;
pub const ONCE_STATE_DONE: Enum = 2;

#[inline]
pub unsafe fn call_once<T: Copy>(
    once: Ptr<atomic<u8, __atomic_base<u8>>>,
    init_func: Option<unsafe fn(*mut T)>,
    args: Ptr<T>,
) where
    __policy_func<unsafe fn(*const __policy_storage)>: ConstructFuzzOneClosure<CallOnceClosure<T>>,
{
    if once.load(MEMORY_ORDER_ACQUIRE) != ONCE_STATE_DONE {
        rt::object!(
            function_6,
            t = function_6::construct::<CallOnceClosure<T>>(CallOnceClosure::<T> { init_func, args })
        );
        call_once_impl(once, t);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosure<T> {
    pub init_func: Option<unsafe fn(*mut T)>,
    pub args: Ptr<T>,
}

impl<T: Copy> CallOnceClosure<T> {
    #[inline]
    pub unsafe fn call(&self) { rt::known(self.init_func)(self.args.raw()); }
}

pub unsafe fn call_once_impl(once: Ptr<atomic<u8, __atomic_base<u8>>>, init_func: Ptr<function_6>) {
    // Fast path. The provided function was already executed.
    if once.load(MEMORY_ORDER_ACQUIRE) == ONCE_STATE_DONE {
        return;
    }
    // The function execution did not complete yet. The once object can be in one
    // of the two following states:
    //   - UNINITIALIZED: We are the first thread calling this function.
    //   - EXECUTING_FUNCTION: Another thread is already executing the function.
    //
    // First, try to change the state from UNINITIALIZED to EXECUTING_FUNCTION
    // atomically.
    let mut expected = ONCE_STATE_UNINITIALIZED;
    if once.compare_exchange_strong(expected.p(), ONCE_STATE_EXECUTING_FUNCTION, MEMORY_ORDER_ACQ_REL) {
        // We are the first thread to call this function, so we have to call the
        // function.
        init_func.call();
        once.store(ONCE_STATE_DONE, MEMORY_ORDER_RELEASE);
    } else {
        // Another thread has already started executing the function. We need to
        // wait until it completes the initialization.
        while once.load(MEMORY_ORDER_ACQUIRE) == ONCE_STATE_EXECUTING_FUNCTION {
            sched_yield();
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/once.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
