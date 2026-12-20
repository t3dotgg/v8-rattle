// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/once.h

use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, __atomic_base_WaitState_0};
use crate::lib::__atomic::memory_order::memory_order_acquire;
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::src::base::once::{CallOnceImpl, CallOnce_Lambda, ONCE_STATE_DONE};

#[inline]
pub unsafe fn CallOnce_FunctionCallbackInfo_Value_ptr(
    once: *mut __Cr_atomic_d82f7<u8, __Cr___atomic_base_b8bb1<u8>>,
    init_func: Option<unsafe fn(*mut FunctionCallbackInfo<Value>)>,
    args: *mut FunctionCallbackInfo<Value>,
) {
    if __atomic_base_WaitState_0::__Cr_load_memory_order_const_a0a8f(&raw const (*once).base.base, memory_order_acquire)
        != ONCE_STATE_DONE
    {
        {
            rt::temp!(t_1, __Cr_function_fn_d0930);
            __Cr_function_fn_d0930::__Cr_ctor_Lambda_void_Lambda_647_8bb1e(
                t_1.p(),
                CallOnce_Lambda::<*mut FunctionCallbackInfo<Value>> { init_func, args },
            );
            CallOnceImpl(once, t_1.live());
        }
    }
}
