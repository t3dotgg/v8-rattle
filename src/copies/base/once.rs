// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.h

use crate::include::v8_platform::PageAllocator;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::functional::function_6;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::once::{ONCE_STATE_DONE, call_once_impl};
use crate::src::heap::code_range::CodeRange;

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn call_once_u8(once: *mut atomic<u8, AtomicBaseTrue<u8>>, init_func: Option<unsafe fn()>) {
    if __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE)
        != ONCE_STATE_DONE
    {
        {
            rt::temp!(t, function_6);
            function_6::construct::<CallOnceClosure>(t.p(), CallOnceClosure { init_func });
            call_once_impl(once, t.live());
        }
    }
}

#[inline]
pub unsafe fn call_once_code_range(
    once: *mut atomic<u8, AtomicBaseTrue<u8>>,
    init_func: Option<
        unsafe fn(*mut unique_ptr<CodeRange, default_delete<CodeRange>>, *mut PageAllocator, usize, bool),
    >,
    args: *mut unique_ptr<CodeRange, default_delete<CodeRange>>,
    args_2: *mut PageAllocator,
    args_3: usize,
    args_4: bool,
) {
    if __atomic_base::<u8, __cxx_atomic_base_impl<u8>>::load(&raw const (*once).base.base, MEMORY_ORDER_ACQUIRE)
        != ONCE_STATE_DONE
    {
        {
            rt::temp!(t, function_6);
            function_6::construct::<CallOnceClosureCodeRange>(
                t.p(),
                CallOnceClosureCodeRange { init_func, args_1: args, args_2, args_3, args_4 },
            );
            call_once_impl(once, t.live());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosure {
    pub init_func: Option<unsafe fn()>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceClosureCodeRange {
    pub init_func:
        Option<unsafe fn(*mut unique_ptr<CodeRange, default_delete<CodeRange>>, *mut PageAllocator, usize, bool)>,
    pub args_1: *mut unique_ptr<CodeRange, default_delete<CodeRange>>,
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

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/base/once.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
