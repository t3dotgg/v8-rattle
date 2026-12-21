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
    __maybe_derive_from_unary_function, __policy, __policy_func, __policy_func_11, __policy_storage, function,
    function_14,
};
use crate::lib::memory::{default_delete, unique_ptr};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::benchmark_api::ThreadRunnerBase;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::state::State;
use rt::{Place as _, Ptr, Text as _};

impl __policy_func_11 {
    pub unsafe fn __empty_func_plain_i32_3(
        p0: *const __policy_storage,
        p1: i32,
    ) -> unique_ptr<ThreadRunnerBase, default_delete<ThreadRunnerBase>> {
        Self::__empty_func_3(Ptr::new(p0), p1)
    }

    #[inline]
    pub unsafe fn new_9() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_i32_3),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn destroy_47(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_move_fn(&self, __f: Ptr<Self>) -> Ptr<Self> {
        self.assign(Ptr::null());
        self.m().__buf = __f.__buf;
        self.m().__func = __f.__func;
        self.m().__policy = __f.__policy;
        __f.m().__policy = __policy::__create_empty_2();
        __f.m().__func = None;
        self.p()
    }

    #[inline]
    pub unsafe fn assign(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, *const State)> {
    pub unsafe fn __empty_func_plain_state(p0: *const __policy_storage, p1: *const State) {
        Self::__empty_func_4::<Ptr<State>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn new_118() -> Self {
        Self {
            __buf: rt::room!(__policy_storage),
            __func: Some(Self::__empty_func_plain_state),
            __policy: __policy::__create_empty_2(),
        }
    }

    #[inline]
    pub unsafe fn new_copy_138(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn new_move_105(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__destroy.is_some() {
            __f.m().__policy = __policy::__create_empty_2();
            __f.m().__func = None;
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_219(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }

    #[inline]
    pub unsafe fn assign_91(&self, p1: Ptr<rt::c_void>) -> Ptr<Self> {
        let p = self.__policy;
        self.m().__policy = __policy::__create_empty_2();
        self.m().__func = None;
        if p.__destroy.is_some() {
            rt::known(p.__destroy)((*self.__buf.__large()).raw());
        }
        self.p()
    }
}

impl __policy_func<unsafe fn(*const __policy_storage, i32)> {
    #[inline]
    pub unsafe fn new_copy_144(__f: Ptr<Self>) -> Self {
        let this = Self { __buf: __f.__buf, __func: __f.__func, __policy: __f.__policy };
        if this.__policy.__clone.is_some() {
            *this.__buf.__large().m() = Ptr::new(rt::known(this.__policy.__clone)((*__f.__buf.__large()).raw()));
        }
        this
    }

    #[inline]
    pub unsafe fn destroy_233(&self) {
        if self.__policy.__destroy.is_some() {
            rt::known(self.__policy.__destroy)((*self.__buf.__large()).raw());
        }
    }
}

impl function<*const __policy_storage, i32> {
    #[inline]
    pub unsafe fn new_copy_fn(other: Ptr<Self>) -> Self {
        Self { __f: __policy_func::<unsafe fn(*const __policy_storage, i32)>::new_copy_144(other.__f.p()) }
    }

    #[inline]
    pub unsafe fn destroy_fn(&self) { self.__f.destroy_233(); }
}

impl function_14 {
    #[inline]
    pub unsafe fn assign_move(&self, __f: Ptr<Self>) -> Ptr<Self> {
        __maybe_derive_from_unary_function::assign_move(self, __maybe_derive_from_unary_function { _empty: 0 });
        self.__f.assign_move_fn(__f.__f.p());
        self.p()
    }
}

rt::derives!(function_14 as __maybe_derive_from_unary_function);

impl rt::Destroy for function<*const __policy_storage, *const State> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, *const State>) {
        function::<*const __policy_storage, *const State>::destroy(&*this)
    }
}

rt::derives!(function<*const __policy_storage, *const State> as __maybe_derive_from_unary_function);

impl rt::Destroy for function<*const __policy_storage, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut function<*const __policy_storage, i32>) {
        function::<*const __policy_storage, i32>::destroy_fn(&*this)
    }
}
