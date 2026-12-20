// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.h

use crate::include::v8_platform::PageAllocator;
use crate::include::v8_snapshot::StartupData;
use crate::lib::__atomic::atomic::{__atomic_base_u8_0, atomic_u8};
use crate::lib::__atomic::memory_order::memory_order_acquire;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::src::base::once::{CallOnceImpl, ONCE_STATE_DONE};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_CodeRange;

#[inline]
pub unsafe fn CallOnce(once: *mut atomic_u8, init_func: Option<unsafe fn()>) {
    if __atomic_base_u8_0::load(&raw const (*once).base.base, memory_order_acquire) as i32 != ONCE_STATE_DONE as i32 {
        {
            rt::large_temp!(t_1, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_2f7ab(t_1.p(), CallOnce_Lambda { init_func });
            CallOnceImpl(once, t_1.live());
        }
    }
}

#[inline]
pub unsafe fn CallOnce_1bec(
    once: *mut atomic_u8,
    init_func: Option<unsafe fn(*mut unique_ptr_CodeRange, *mut PageAllocator, usize, bool)>,
    args: *mut unique_ptr_CodeRange,
    args_4: *mut PageAllocator,
    args_5: usize,
    args_6: bool,
) {
    if __atomic_base_u8_0::load(&raw const (*once).base.base, memory_order_acquire) as i32 != ONCE_STATE_DONE as i32 {
        {
            rt::large_temp!(t_1, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_6cd28(
                t_1.p(),
                CallOnce_1bec_Lambda { init_func, args_1: args, args_2: args_4, args_3: args_5, args_4: args_6 },
            );
            CallOnceImpl(once, t_1.live());
        }
    }
}

#[inline]
pub unsafe fn CallOnce_StartupData_ptr(
    once: *mut atomic_u8,
    init_func: Option<unsafe fn(*mut StartupData)>,
    args: *mut StartupData,
) {
    if __atomic_base_u8_0::load(&raw const (*once).base.base, memory_order_acquire) as i32 != ONCE_STATE_DONE as i32 {
        {
            rt::large_temp!(t_1, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_e8563(
                t_1.p(),
                CallOnce_StartupData_ptr_Lambda { init_func, args },
            );
            CallOnceImpl(once, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnce_Lambda {
    pub init_func: Option<unsafe fn()>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnce_StartupData_ptr_Lambda {
    pub init_func: Option<unsafe fn(*mut StartupData)>,
    pub args: *mut StartupData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnce_1bec_Lambda {
    pub init_func: Option<unsafe fn(*mut unique_ptr_CodeRange, *mut PageAllocator, usize, bool)>,
    pub args_1: *mut unique_ptr_CodeRange,
    pub args_2: *mut PageAllocator,
    pub args_3: usize,
    pub args_4: bool,
}

impl CallOnce_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).init_func)(); }
}

impl CallOnce_1bec_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        rt::known((*this).init_func)((*this).args_1, (*this).args_2, (*this).args_3, (*this).args_4);
    }
}

impl CallOnce_StartupData_ptr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).init_func)((*this).args); }
}
