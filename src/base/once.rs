// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.cc, src/base/once.h

use crate::imports::sched_yield;
use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_ACQ_REL, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::lib::functional::{ConstructFuzzOneClosure, __policy_func, __policy_storage, function_6};
use crate::lib::type_traits::Call_2;
#[cfg(feature = "v8")]
use crate::src::copies::base::once;
#[cfg(feature = "v8")]
use crate::src::copies::base::once::CallOnceClosureCodeRange;

pub type Enum = u8;
pub const ONCE_STATE_UNINITIALIZED: Enum = 0;
pub const ONCE_STATE_EXECUTING_FUNCTION: Enum = 1;
pub const ONCE_STATE_DONE: Enum = 2;

#[inline]
pub unsafe fn call_once<T: Copy>(
    once: *mut atomic<u8, AtomicBaseTrue<u8>>,
    init_func: Option<unsafe fn(*mut T)>,
    args: *mut T,
) where
    __policy_func<unsafe fn(*const __policy_storage)>: ConstructFuzzOneClosure<CallOnceClosure<*mut T>>,
{
    if __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE)
        != ONCE_STATE_DONE
    {
        {
            rt::temp!(t, function_6);
            function_6::construct::<CallOnceClosure<*mut T>>(t.p(), CallOnceClosure::<*mut T> { init_func, args });
            call_once_impl(once, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosure<Args0> {
    pub init_func: Option<unsafe fn(Args0)>,
    pub args: Args0,
}

impl<T: Copy> CallOnceClosure<*mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).init_func)((*this).args); }
}

#[cfg(feature = "v8")]
rt::forward!(once::CallOnceClosure as Call_2: call(this: *const Self) = Self::call);
#[cfg(feature = "v8")]
rt::forward!(CallOnceClosureCodeRange as Call_2: call(this: *const Self) = Self::call);

impl<T: Copy> Call_2 for CallOnceClosure<*mut T> {
    #[inline(always)]
    unsafe fn call(this: *const Self) { CallOnceClosure::<*mut T>::call(this) }
}

pub unsafe fn call_once_impl(once: *mut atomic<u8, AtomicBaseTrue<u8>>, init_func: *mut function_6) {
    // Fast path. The provided function was already executed.
    if __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE)
        == ONCE_STATE_DONE
    {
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
    if __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::compare_exchange_strong(
        &raw mut (*once).base.base,
        &raw mut expected,
        ONCE_STATE_EXECUTING_FUNCTION,
        MEMORY_ORDER_ACQ_REL,
    ) {
        // We are the first thread to call this function, so we have to call the
        // function.
        function_6::call(init_func);
        __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::store(
            &raw mut (*once).base.base,
            ONCE_STATE_DONE,
            MEMORY_ORDER_RELEASE,
        );
    } else {
        // Another thread has already started executing the function. We need to
        // wait until it completes the initialization.
        while __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE)
            == ONCE_STATE_EXECUTING_FUNCTION
        {
            sched_yield();
        }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/base/once.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
