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

use crate::lib::functional::{
    __is_null, __maybe_derive_from_unary_function, __policy, __policy_func, __policy_func_11, __policy_storage,
    __throw_bad_function_call_2, function, function_14,
};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::lib::type_traits::{__invoke_r_void, false_type};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::ThreadRunnerBase;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use crate::third_party::google_benchmark_chrome::src::src::benchmark_runner::DoNIterationsClosure;

impl __policy_func_11 {
    #[inline]
    pub unsafe fn __empty_func_i32_3(
        p1: *const __policy_storage,
        p2: i32,
    ) -> unique_ptr<ThreadRunnerBase, default_delete<ThreadRunnerBase>> {
        __throw_bad_function_call_2()
    }

    #[inline]
    pub unsafe fn new_9() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_i32_3),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_47(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn(this: *mut Self, __f: *mut Self) -> *mut Self {
        Self::assign(this, std::ptr::null_mut::<rt::c_void>());
        (*this).__buf = (*__f).__buf;
        (*this).__func = (*__f).__func;
        (*this).__policy = (*__f).__policy;
        (*__f).__policy = __policy::__create_empty_2();
        (*__f).__func = None;
        this
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const State)> {
    #[inline]
    pub unsafe fn __empty_func_state(p1: *const __policy_storage, p2: *const State) { __throw_bad_function_call_2() }

    #[inline]
    pub unsafe fn new_118() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_state),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_138(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_105(__f: *mut Self) -> Self {
        let this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__destroy.is_some() {
            (*__f).__policy = __policy::__create_empty_2();
            (*__f).__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_218(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }

    #[inline]
    pub unsafe fn assign_91(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        let p = (*this).__policy;
        (*this).__policy = __policy::__create_empty_2();
        (*this).__func = None;
        if (*p).__destroy.is_some() {
            rt::known((*p).__destroy)(*(*this).__buf.__large());
        }
        this
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32)> {
    #[inline]
    pub unsafe fn __call_func_do_n_iterations_closure(__buf: *const __policy_storage, __args: i32) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut DoNIterationsClosure;
        __invoke_r_void::<*mut DoNIterationsClosure, i32, DoNIterationsClosure, i32, ()>(func, __args);
    }

    #[inline]
    pub unsafe fn construct_from_do_n_iterations_closure(this: *mut Self, __f: *mut DoNIterationsClosure) {
        (*this).__policy = __policy::__create_empty_2();
        if __is_null::<*const DoNIterationsClosure>(__f) {
            return;
        }
        (*this).__func = Some(Self::__call_func_do_n_iterations_closure);
        (*this).__policy = __policy::__create::<DoNIterationsClosure>();
        if (false_type { _empty: 0, _of: std::marker::PhantomData }).to_bool::<true>() {
            rt::new_at(&raw mut (*this).__buf.__small as *mut DoNIterationsClosure, *__f);
        } else {
            *(*this).__buf.__large() =
                rt::new_at(rt::operator_new(size_of::<DoNIterationsClosure>()) as *mut DoNIterationsClosure, *__f)
                    as *mut rt::c_void;
        }
    }

    #[inline]
    pub unsafe fn new_copy_144(__f: *const Self) -> Self {
        let mut this = Self { __buf: (*__f).__buf, __func: (*__f).__func, __policy: (*__f).__policy };
        if (*this.__policy).__clone.is_some() {
            *this.__buf.__large() = rt::known((*this.__policy).__clone)(*(*__f).__buf.__large());
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_230(this: *mut Self) {
        if (*(*this).__policy).__destroy.is_some() {
            rt::known((*(*this).__policy).__destroy)(*(*this).__buf.__large());
        }
    }
}

impl function<*const __policy_storage, i32> {
    #[inline]
    pub unsafe fn new_copy_fn(other: *const Self) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, i32)>::new_copy_144(&raw const (*other).__f) }
    }

    #[inline]
    pub unsafe fn destroy_fn(this: *mut Self) {
        __policy_func::<unsafe fn(*const __policy_storage, i32)>::destroy_230(&raw mut (*this).__f);
    }
}

impl function_14 {
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, __f: *mut Self) -> *mut Self {
        __maybe_derive_from_unary_function::assign_move(
            this as *mut __maybe_derive_from_unary_function,
            __maybe_derive_from_unary_function { _empty: 0 },
        );
        __policy_func_11::assign_move_fn(&raw mut (*this).__f, &raw mut (*__f).__f);
        this
    }
}

impl rt::Destroy for function<*const __policy_storage, *const State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const State>) {
        function::<*const __policy_storage, *const State>::destroy(this)
    }
}

impl rt::Destroy for function<*const __policy_storage, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, i32>) {
        function::<*const __policy_storage, i32>::destroy_fn(this)
    }
}
