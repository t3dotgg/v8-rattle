// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.h

use crate::include::v8_platform::PageAllocator;
use crate::lib::atomic::{AtomicBaseWaitState, AtomicU8, MEMORY_ORDER_ACQUIRE};
use crate::lib::functional::function_6;
use crate::lib::memory::UniquePtrCodeRange;
use crate::src::base::once::{ONCE_STATE_DONE, call_once_impl};

#[inline]
pub unsafe fn call_once_u8(once: *mut AtomicU8, init_func: Option<unsafe fn()>) {
    if AtomicBaseWaitState::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE) != ONCE_STATE_DONE {
        {
            rt::temp!(t, function_6);
            function_6::construct::<CallOnceClosure>(t.p(), CallOnceClosure { init_func });
            call_once_impl(once, t.live());
        }
    }
}

#[inline]
pub unsafe fn call_once_code_range(
    once: *mut AtomicU8,
    init_func: Option<unsafe fn(*mut UniquePtrCodeRange, *mut PageAllocator, usize, bool)>,
    args: *mut UniquePtrCodeRange,
    args_4: *mut PageAllocator,
    args_5: usize,
    args_6: bool,
) {
    if AtomicBaseWaitState::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE) != ONCE_STATE_DONE {
        {
            rt::temp!(t, function_6);
            function_6::construct::<CallOnceClosureCodeRange>(
                t.p(),
                CallOnceClosureCodeRange { init_func, args_1: args, args_2: args_4, args_3: args_5, args_4: args_6 },
            );
            call_once_impl(once, t.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosure {
    pub init_func: Option<unsafe fn()>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosureCodeRange {
    pub init_func: Option<unsafe fn(*mut UniquePtrCodeRange, *mut PageAllocator, usize, bool)>,
    pub args_1: *mut UniquePtrCodeRange,
    pub args_2: *mut PageAllocator,
    pub args_3: usize,
    pub args_4: bool,
}

impl CallOnceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).init_func)(); }
}

impl CallOnceClosureCodeRange {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::known((*this).init_func)((*this).args_1, (*this).args_2, (*this).args_3, (*this).args_4);
    }
}
