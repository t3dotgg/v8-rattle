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
use crate::lib::__functional::function::{
    __Cr_function_fn_d0930, __function___policy_func_fn_0d5fa, __policy, __policy_storage,
};
use crate::lib::__type_traits::integral_constant::true_type;
use crate::src::d8::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_044c3,
    __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_cda7a,
    __Cr___invoke_r_MessageLoopBehavior_Lambda_ref_Lambda_ref_355_dec7d, __invoke_r_void_Lambda_ref,
};
use crate::src::d8::copies::src::base::once::CallOnce_FunctionCallbackInfo_Value_ptr_Lambda;
use crate::src::d8::d8::{
    Shell_CompleteMessageLoop_Lambda_7983, Shell_CompleteMessageLoop_Lambda_7995, Shell_EmptyMessageQueues_Lambda,
};

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_99a45(
    p1: *const CallOnce_FunctionCallbackInfo_Value_ptr_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_05ed7(
    p1: *const Shell_CompleteMessageLoop_Lambda_7983,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e3eec(
    p1: *const Shell_CompleteMessageLoop_Lambda_7995,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f0c67(p1: *const Shell_EmptyMessageQueues_Lambda) -> bool {
    false
}

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_aecf7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_8d1e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_8a607 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_28af2 {
    pub _empty: u8,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_574fe() -> *const Self {
        __function___policy___create_Lambda___policy_369_8e0ec.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_959fa() -> *const Self {
        __function___policy___create_Lambda___policy_369_c2637.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_626a4() -> *const Self {
        __function___policy___create_Lambda___policy_369_c6cef.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d8777() -> *const Self {
        __function___policy___create_Lambda___policy_369_883d8.p()
    }
}

pub static __function___policy___create_Lambda___policy_369_883d8: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_c6cef: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_8e0ec: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_c2637: rt::Const<__policy> = rt::Const::new(rt::zeroed());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __policy_func_fn {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage) -> MessageLoopBehavior>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl __policy_func_fn {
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
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_82ced(__buf: *const __policy_storage) {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut CallOnce_FunctionCallbackInfo_Value_ptr_Lambda;
        __invoke_r_void_Lambda_ref(func);
    }
}

impl __policy_func_fn {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_26a43(
        this: *mut Self,
        __f: *mut Shell_CompleteMessageLoop_Lambda_7983,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_05ed7(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_138c8);
        (*this).__policy_ = __policy::__function___create_Lambda_367_959fa();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_8d1e5)
            as *mut __function___use_small_storage_Lambda_8d1e5 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_e3eec(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d1ae7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_626a4();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_8a607)
            as *mut __function___use_small_storage_Lambda_8a607 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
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
        if __function___is_null_Lambda_Lambda_ref_100_f0c67(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_77a55);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d8777();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_28af2)
            as *mut __function___use_small_storage_Lambda_28af2 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut Shell_EmptyMessageQueues_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Shell_EmptyMessageQueues_Lambda>());
        }
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_4cfc8(
        this: *mut Self,
        __f: *mut CallOnce_FunctionCallbackInfo_Value_ptr_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_99a45(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_82ced);
        (*this).__policy_ = __policy::__function___create_Lambda_367_574fe();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_aecf7)
            as *mut __function___use_small_storage_Lambda_aecf7 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut CallOnce_FunctionCallbackInfo_Value_ptr_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CallOnce_FunctionCallbackInfo_Value_ptr_Lambda>())
                    as *mut CallOnce_FunctionCallbackInfo_Value_ptr_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __policy_func_fn {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior {
        rt::known((*this).__func_)(&raw const (*this).__buf_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct function_fn {
    pub __f_: __policy_func_fn,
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
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_26a43(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_72063(
        this: *mut Self,
        mut __f: Shell_CompleteMessageLoop_Lambda_7995,
    ) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_2f0fd(&raw mut (*this).__f_, &raw mut __f);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f3eec(this: *mut Self, mut __f: Shell_EmptyMessageQueues_Lambda) {
        __policy_func_fn::__function_ctor_Lambda_0_Lambda_ref_460_73eff(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8bb1e(
        this: *mut Self,
        mut __f: CallOnce_FunctionCallbackInfo_Value_ptr_Lambda,
    ) {
        __function___policy_func_fn_0d5fa::__function_ctor_Lambda_0_Lambda_ref_460_4cfc8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl function_fn {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __policy_func_fn::dtor(&raw mut (*this).__f_); }

    #[inline]
    pub unsafe fn call(this: *const Self) -> MessageLoopBehavior { __policy_func_fn::call(&raw const (*this).__f_) }
}
