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
use crate::lib::mutex::{__call_once_param, mutex, once_flag};
use crate::lib::tuple::tuple_1_2;

pub unsafe fn __call_once_proxy_scopes_closure(__vp: *mut rt::c_void) {
    let p = __vp as *mut __call_once_param<tuple_1_2<*mut ScopesClosure>>;
    __call_once_param::<tuple_1_2<*mut ScopesClosure>>::call(p);
}

pub unsafe fn __call_once_proxy_initialize_process_once_closure(__vp: *mut rt::c_void) {
    let p = __vp as *mut __call_once_param<tuple_1_2<*mut InitializeProcessOnceClosure>>;
    __call_once_param::<tuple_1_2<*mut InitializeProcessOnceClosure>>::call(p);
}

#[inline]
pub unsafe fn __libcpp_acquire_load(__value: *const usize) -> usize { rt::atomic_load(__value, 2i32) }

#[inline]
pub unsafe fn call_once_scopes_closure(__flag: *mut once_flag, __func: *mut ScopesClosure) {
    if __libcpp_acquire_load(&raw const (*__flag).__state) != once_flag::COMPLETE {
        let mut f = tuple_1_2::<*mut ScopesClosure>::new_2(__func);
        let mut p = __call_once_param::<tuple_1_2<*mut ScopesClosure>>::new(&raw mut f);
        __call_once(
            &raw mut (*__flag).__state,
            &raw mut p as *mut rt::c_void,
            rt::c_callback(Some(__call_once_proxy_scopes_closure as unsafe fn(*mut rt::c_void))),
        );
    }
}

#[inline]
pub unsafe fn call_once_initialize_process_once_closure(
    __flag: *mut once_flag,
    __func: *mut InitializeProcessOnceClosure,
) {
    if __libcpp_acquire_load(&raw const (*__flag).__state) != once_flag::COMPLETE {
        let mut f = tuple_1_2::<*mut InitializeProcessOnceClosure>::new_2(__func);
        let mut p = __call_once_param::<tuple_1_2<*mut InitializeProcessOnceClosure>>::new(&raw mut f);
        __call_once(
            &raw mut (*__flag).__state,
            &raw mut p as *mut rt::c_void,
            rt::c_callback(Some(__call_once_proxy_initialize_process_once_closure as unsafe fn(*mut rt::c_void))),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct scoped_lock {
    pub __m: *mut mutex,
}

impl scoped_lock {
    #[inline]
    pub unsafe fn construct(this: *mut Self, __m: *mut mutex) {
        (*this).__m = __m;
        lock_4((*this).__m);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { unlock_3((*this).__m); }
}

impl rt::Destroy for scoped_lock {
    #[inline(always)]
    unsafe fn destroy(this: *mut scoped_lock) { scoped_lock::destroy(this) }
}
