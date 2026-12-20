// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.cc, src/base/once.h

use crate::imports::sched_yield;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_WaitState_0};
use crate::lib::__atomic::memory_order::{memory_order_acq_rel, memory_order_acquire, memory_order_release};
use crate::lib::__functional::function::__Cr_function_fn_d0930;

pub unsafe fn CallOnceImpl(
    once: *mut __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>,
    init_func: *mut __Cr_function_fn_d0930,
) {
    // Fast path. The provided function was already executed.
    if __atomic_base_WaitState_0::__Cr_load_memory_order_const_a0a8f(&raw const (*once).base.base, memory_order_acquire)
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
    if __atomic_base_WaitState_0::compare_exchange_strong(
        &raw mut (*once).base.base,
        &raw mut expected,
        ONCE_STATE_EXECUTING_FUNCTION,
        memory_order_acq_rel,
    ) {
        // We are the first thread to call this function, so we have to call the
        // function.
        __Cr_function_fn_d0930::call(init_func);
        __atomic_base_WaitState_0::store(&raw mut (*once).base.base, ONCE_STATE_DONE, memory_order_release);
    } else {
        // Another thread has already started executing the function. We need to
        // wait until it completes the initialization.
        while __atomic_base_WaitState_0::__Cr_load_memory_order_const_a0a8f(
            &raw const (*once).base.base,
            memory_order_acquire,
        ) == ONCE_STATE_EXECUTING_FUNCTION
        {
            sched_yield();
        }
    }
}

pub type Enum = u8;
pub const ONCE_STATE_UNINITIALIZED: Enum = 0;
pub const ONCE_STATE_EXECUTING_FUNCTION: Enum = 1;
pub const ONCE_STATE_DONE: Enum = 2;

#[inline]
pub unsafe fn CallOnce_void_ptr(
    once: *mut __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>,
    init_func: Option<unsafe fn(*mut rt::c_void)>,
    args: *mut rt::c_void,
) {
    if __atomic_base_WaitState_0::__Cr_load_memory_order_const_a0a8f(&raw const (*once).base.base, memory_order_acquire)
        != ONCE_STATE_DONE
    {
        {
            rt::temp!(t_1, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_22cf9(
                t_1.p(),
                CallOnce_Lambda::<*mut rt::c_void> { init_func, args },
            );
            CallOnceImpl(once, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnce_Lambda<Args0> {
    pub init_func: Option<unsafe fn(Args0)>,
    pub args: Args0,
}

impl<T: Copy> CallOnce_Lambda<*mut T> {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).init_func)((*this).args); }
}
