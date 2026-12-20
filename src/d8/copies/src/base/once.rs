// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.h

use crate::include::v8_function_callback::FunctionCallbackInfo_Value;
use crate::lib::__atomic::atomic::{__atomic_base_u8_0, atomic_u8};
use crate::lib::__atomic::memory_order::memory_order_acquire;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::src::base::once::{CallOnceImpl, ONCE_STATE_DONE};

#[inline]
pub unsafe fn CallOnce_FunctionCallbackInfo_Value_ptr(
    once: *mut atomic_u8,
    init_func: Option<unsafe fn(*mut FunctionCallbackInfo_Value)>,
    args: *mut FunctionCallbackInfo_Value,
) {
    if __atomic_base_u8_0::load(&raw const (*once).base.base, memory_order_acquire) as i32 != ONCE_STATE_DONE as i32 {
        {
            rt::large_temp!(t_1, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_8bb1e(
                t_1.p(),
                CallOnce_FunctionCallbackInfo_Value_ptr_Lambda { init_func, args },
            );
            CallOnceImpl(once, t_1.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnce_FunctionCallbackInfo_Value_ptr_Lambda {
    pub init_func: Option<unsafe fn(*mut FunctionCallbackInfo_Value)>,
    pub args: *mut FunctionCallbackInfo_Value,
}

impl CallOnce_FunctionCallbackInfo_Value_ptr_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) { rt::known((*this).init_func)((*this).args); }
}
