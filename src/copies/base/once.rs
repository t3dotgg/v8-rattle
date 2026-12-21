// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.h

use crate::include::v8_platform::PageAllocator;
use crate::lib::atomic::{MEMORY_ORDER_ACQUIRE, __atomic_base, atomic};
use crate::lib::functional::function_6;
use crate::lib::memory::{default_delete, unique_ptr};
use crate::src::base::once::{ONCE_STATE_DONE, call_once_impl};
use crate::src::heap::code_range::CodeRange;
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
#[inline]
pub unsafe fn call_once_u8(once: Ptr<atomic<u8, __atomic_base<u8>>>, init_func: Option<unsafe fn()>) {
    if once.load(MEMORY_ORDER_ACQUIRE) != ONCE_STATE_DONE {
        rt::object!(function_6, t = function_6::construct::<CallOnceClosure>(CallOnceClosure { init_func }));
        call_once_impl(once, t);
    }
}

#[inline]
pub unsafe fn call_once_code_range(
    once: Ptr<atomic<u8, __atomic_base<u8>>>,
    init_func: Option<
        unsafe fn(*mut unique_ptr<CodeRange, default_delete<CodeRange>>, *mut PageAllocator, usize, bool),
    >,
    args: Ptr<unique_ptr<CodeRange, default_delete<CodeRange>>>,
    args_2: Ptr<PageAllocator>,
    args_3: usize,
    args_4: bool,
) {
    if once.load(MEMORY_ORDER_ACQUIRE) != ONCE_STATE_DONE {
        rt::object!(
            function_6,
            t = function_6::construct::<CallOnceClosureCodeRange>(CallOnceClosureCodeRange {
                init_func,
                args_1: args,
                args_2,
                args_3,
                args_4
            })
        );
        call_once_impl(once, t);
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
    pub args_1: Ptr<unique_ptr<CodeRange, default_delete<CodeRange>>>,
    pub args_2: Ptr<PageAllocator>,
    pub args_3: usize,
    pub args_4: bool,
}

impl CallOnceClosure {
    #[inline]
    pub unsafe fn call(&self) { rt::known(self.init_func)(); }
}

impl CallOnceClosureCodeRange {
    #[inline]
    pub unsafe fn call(&self) {
        rt::known(self.init_func)(self.args_1.raw(), self.args_2.raw(), self.args_3, self.args_4);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/copies/base/once.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
