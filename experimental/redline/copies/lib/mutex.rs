//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/once_flag.h, third_party/libc++/src/include/mutex

use crate::experimental::redline::core_::program::ScopesClosure;
use crate::experimental::redline::exec::reprl::InitializeProcessOnceClosure;
use crate::imports::{__call_once, lock_4, unlock_3};
use crate::lib::mutex::{__call_once_param, __call_once_proxy, mutex, once_flag};
use crate::lib::tuple::tuple_1;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn __call_once_proxy_plain_scopes_closure(p0: *mut rt::c_void) {
    __call_once_proxy::<ScopesClosure>(Ptr::new(p0))
}

pub unsafe fn __call_once_proxy_plain_initialize_process_once_closure(p0: *mut rt::c_void) {
    __call_once_proxy::<InitializeProcessOnceClosure>(Ptr::new(p0))
}

#[inline]
pub unsafe fn __libcpp_acquire_load(__value: Ptr<usize>) -> usize { rt::atomic_load(__value, 2i32) }

#[inline]
pub unsafe fn call_once_scopes_closure(__flag: Ptr<once_flag>, __func: Ptr<ScopesClosure>) {
    if __libcpp_acquire_load(__flag.__state.p()) != once_flag::COMPLETE {
        let mut f = tuple_1::new_2(__func);
        let mut p = __call_once_param::new(f.p());
        __call_once(
            __flag.__state.p().raw(),
            p.p().raw() as *mut rt::c_void,
            rt::c_callback(Some(__call_once_proxy_plain_scopes_closure as unsafe fn(*mut rt::c_void))),
        );
    }
}

#[inline]
pub unsafe fn call_once_initialize_process_once_closure(
    __flag: Ptr<once_flag>,
    __func: Ptr<InitializeProcessOnceClosure>,
) {
    if __libcpp_acquire_load(__flag.__state.p()) != once_flag::COMPLETE {
        let mut f = tuple_1::new_2(__func);
        let mut p = __call_once_param::new(f.p());
        __call_once(
            __flag.__state.p().raw(),
            p.p().raw() as *mut rt::c_void,
            rt::c_callback(Some(__call_once_proxy_plain_initialize_process_once_closure as unsafe fn(*mut rt::c_void))),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scoped_lock {
    pub __m: Ptr<mutex>,
}

impl scoped_lock {
    #[inline]
    pub unsafe fn construct(&self, __m: Ptr<mutex>) {
        self.m().__m = __m;
        lock_4(self.__m.raw());
    }

    #[inline]
    pub unsafe fn destroy(&self) { unlock_3(self.__m.raw()); }
}

impl rt::Destroy for scoped_lock {
    #[inline(always)]
    unsafe fn destroy(this: *mut scoped_lock) { scoped_lock::destroy(&*this) }
}
