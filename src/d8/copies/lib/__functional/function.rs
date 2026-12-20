// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::include::libplatform::libplatform::MessageLoopBehavior;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::{__Cr_function_fn_d0930, __is_null, __policy, __policy_func, __policy_storage};
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__type_traits::invoke::__Cr___invoke_r_Lambda_ref_355_e4007;
use crate::src::base::once::CallOnce_Lambda;
use crate::src::d8::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_044c3,
    __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_cda7a,
    __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_dec7d,
};
use crate::src::d8::d8::{
    Shell_CompleteMessageLoop_Lambda_7983, Shell_CompleteMessageLoop_Lambda_7995, Shell_EmptyMessageQueues_Lambda,
};

impl __policy_func<unsafe fn(*const __policy_storage) -> bool> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_138c8(
        __buf: *const __policy_storage,
    ) -> MessageLoopBehavior {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Shell_CompleteMessageLoop_Lambda_7983;
        __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_044c3(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d1ae7(
        __buf: *const __policy_storage,
    ) -> MessageLoopBehavior {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Shell_CompleteMessageLoop_Lambda_7995;
        __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_cda7a(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_77a55(
        __buf: *const __policy_storage,
    ) -> MessageLoopBehavior {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Shell_EmptyMessageQueues_Lambda;
        __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_dec7d(func)
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_26a43(
        this: *mut Self,
        __f: *mut Shell_CompleteMessageLoop_Lambda_7983,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Shell_CompleteMessageLoop_Lambda_7983>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_138c8);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Shell_CompleteMessageLoop_Lambda_7983, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Shell_CompleteMessageLoop_Lambda_7983>())
                    as *mut Shell_CompleteMessageLoop_Lambda_7983,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2f0fd(
        this: *mut Self,
        __f: *mut Shell_CompleteMessageLoop_Lambda_7995,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Shell_CompleteMessageLoop_Lambda_7995>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d1ae7);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Shell_CompleteMessageLoop_Lambda_7995;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Shell_CompleteMessageLoop_Lambda_7995>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_73eff(
        this: *mut Self,
        __f: *mut Shell_EmptyMessageQueues_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const Shell_EmptyMessageQueues_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_77a55);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            &raw mut (*this).__buf_.__small as *mut Shell_EmptyMessageQueues_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Shell_EmptyMessageQueues_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_0bffb(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __policy_func<unsafe fn(*const __policy_storage)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_82ced(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut CallOnce_Lambda<*mut FunctionCallbackInfo<Value>>;
        __Cr___invoke_r_Lambda_ref_355_e4007::<FunctionCallbackInfo<Value>>(func);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4cfc8(
        this: *mut Self,
        __f: *mut CallOnce_Lambda<*mut FunctionCallbackInfo<Value>>,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const CallOnce_Lambda<*mut FunctionCallbackInfo<Value>>>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_82ced);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CallOnce_Lambda<*mut FunctionCallbackInfo<Value>>, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnce_Lambda<*mut FunctionCallbackInfo<Value>>>())
                    as *mut CallOnce_Lambda<*mut FunctionCallbackInfo<Value>>,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_fn {
    pub __f_: __policy_func<unsafe fn(*const __policy_storage) -> bool>,
}

impl rt::Destroy for function_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut function_fn) { function_fn::dtor(this) }
}

impl function_fn {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7d446(
        this: *mut Self,
        mut __f: Shell_CompleteMessageLoop_Lambda_7983,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_ctor_Lambda_0_Lambda_ref_460_26a43(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_72063(
        this: *mut Self,
        mut __f: Shell_CompleteMessageLoop_Lambda_7995,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_ctor_Lambda_0_Lambda_ref_460_2f0fd(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f3eec(this: *mut Self, mut __f: Shell_EmptyMessageQueues_Lambda) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_ctor_Lambda_0_Lambda_ref_460_73eff(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_dtor_0bffb(&raw mut (*this).__f_);
    }

    /// function invocation:
    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior {
        __policy_func::<unsafe fn(*const __policy_storage) -> bool>::__function_call_const_50f8f(
            &raw const (*this).__f_,
        )
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8bb1e(
        this: *mut Self,
        mut __f: CallOnce_Lambda<*mut FunctionCallbackInfo<Value>>,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage)>::__function_ctor_Lambda_0_Lambda_ref_460_4cfc8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}
