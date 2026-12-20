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

use crate::lib::__functional::function::{
    __Cr___throw_bad_function_call_d0da3, __Cr_function_703b7, __Cr_function_8eaa9, __function___policy_func_fn_8bc50,
    __is_null, __maybe_derive_from_unary_function, __policy, __policy_func, __policy_storage,
};
use crate::lib::__memory::unique_ptr::unique_ptr_ThreadRunnerBase;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::test_::benchmarks::cpp::copies::lib::__type_traits::invoke::__invoke_r_void_Lambda_ref_i32;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::BenchmarkRunner_DoNIterations_Lambda;

impl __function___policy_func_fn_8bc50 {
    #[inline]
    pub unsafe fn __function___empty_func___policy_storage_ptr_i32_02a60(
        p1: *const __policy_storage,
        p2: i32,
    ) -> unique_ptr_ThreadRunnerBase {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_1d697() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__function___empty_func___policy_storage_ptr_i32_02a60),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_dtor_c32a5(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign___policy_func_fn_ref_191b5(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::__function_op_assign_mutrtcvoid_29567(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_29567(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const State)> {
    #[inline]
    pub unsafe fn __empty_func_State_ref(p1: *const __policy_storage, p2: *const State) {
        __Cr___throw_bad_function_call_d0da3()
    }

    #[inline]
    pub unsafe fn __function_new_764c4() -> Self {
        Self {
            __buf_: rt::room!(__policy_storage),
            __func_: Some(Self::__empty_func_State_ref),
            __policy_: __policy::__function___create_empty_0c0a7(),
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_89c6c(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_e11b1(__f: *mut Self) -> Self {
        let this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__destroy.is_some() {
            (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
            (*__f).__func_ = None;
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_c4665(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }

    #[inline]
    pub unsafe fn __function_op_assign___policy_func_fn_ref_bd0e7(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::__function_op_assign_mutrtcvoid_9b2a5(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf_ = (*__f).__buf_;
        (*this).__func_ = (*__f).__func_;
        (*this).__policy_ = (*__f).__policy_;
        (*__f).__policy_ = __policy::__function___create_empty_0c0a7();
        (*__f).__func_ = None;
        this
    }

    #[inline]
    pub unsafe fn __function_op_assign_mutrtcvoid_9b2a5(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy_;
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        (*this).__func_ = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf_.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32)> {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_i32_450_c82a3(
        __buf: *const __policy_storage,
        __args: i32,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut BenchmarkRunner_DoNIterations_Lambda;
        __invoke_r_void_Lambda_ref_i32(func, __args);
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_239cb(
        this: *mut Self,
        __f: *mut BenchmarkRunner_DoNIterations_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null::<*const BenchmarkRunner_DoNIterations_Lambda>(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_i32_450_c82a3);
        (*this).__policy_ = __policy::__create();
        if (integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut BenchmarkRunner_DoNIterations_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<BenchmarkRunner_DoNIterations_Lambda>())
                    as *mut BenchmarkRunner_DoNIterations_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn __function_new___policy_func_fn_ref_8907c(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn __function_dtor_65f50(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, *const State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, *const State>) {
        __Cr_function_703b7::<*const __policy_storage, *const State>::__Cr_dtor_2baba(this)
    }
}

impl rt::Destroy for __Cr_function_703b7<*const __policy_storage, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_703b7<*const __policy_storage, i32>) {
        __Cr_function_703b7::<*const __policy_storage, i32>::__Cr_dtor_bed0f(this)
    }
}

impl __Cr_function_8eaa9<i32, unique_ptr_ThreadRunnerBase> {
    /// construct/copy/destroy:
    #[inline]
    pub unsafe fn __Cr_new_30b60() -> Self { Self { __f_: __function___policy_func_fn_8bc50::__function_new_1d697() } }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_46ef2(this: *mut Self, __f: *mut Self) -> *mut Self {
        __maybe_derive_from_unary_function::op_assign(
            this as *mut __maybe_derive_from_unary_function,
            __maybe_derive_from_unary_function { _empty: 0 },
        );
        __function___policy_func_fn_8bc50::__function_op_assign___policy_func_fn_ref_191b5(
            &raw mut (*this).__f_,
            &raw mut (*__f).__f_,
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_0792a(this: *mut Self) {
        __function___policy_func_fn_8bc50::__function_dtor_c32a5(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, *const State> {
    #[inline]
    pub unsafe fn __Cr_new_134fe() -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *const State)>::__function_new_764c4() }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_bb931(p1: *const Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *const State)>::__function_new___policy_func_fn_ref_89c6c(&raw const (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_c3ba3(p1: *mut Self) -> Self {
        Self { __f_: __policy_func::<unsafe fn(*const __policy_storage, *const State)>::__function_new___policy_func_fn_ref_e11b1(&raw mut (*p1).__f_) }
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_dc471(this: *mut Self, __f: *const Self) -> *mut Self {
        Self::swap(&mut rt::scoped(Self::__Cr_new_function_fn_ref_bb931(__f)).0, this);
        this
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_function_fn_ref_9676b(this: *mut Self, __f: *mut Self) -> *mut Self {
        __maybe_derive_from_unary_function::op_assign(
            this as *mut __maybe_derive_from_unary_function,
            __maybe_derive_from_unary_function { _empty: 0 },
        );
        __policy_func::<unsafe fn(*const __policy_storage, *const State)>::__function_op_assign___policy_func_fn_ref_bd0e7(&raw mut (*this).__f_, &raw mut (*__f).__f_);
        this
    }

    #[inline]
    pub unsafe fn __Cr_dtor_2baba(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, *const State)>::__function_dtor_c4665(&raw mut (*this).__f_);
    }
}

impl __Cr_function_703b7<*const __policy_storage, i32> {
    #[inline]
    pub unsafe fn __Cr_new_function_fn_ref_247f0(p1: *const Self) -> Self {
        Self {
            __f_: __policy_func::<unsafe fn(*const __policy_storage, i32)>::__function_new___policy_func_fn_ref_8907c(
                &raw const (*p1).__f_,
            ),
        }
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_75a24(
        this: *mut Self,
        mut __f: BenchmarkRunner_DoNIterations_Lambda,
    ) {
        __policy_func::<unsafe fn(*const __policy_storage, i32)>::__function_ctor_Lambda_0_Lambda_ref_460_239cb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_dtor_bed0f(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, i32)>::__function_dtor_65f50(&raw mut (*this).__f_);
    }
}
