//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/mutex.h, third_party/libc++/src/include/__mutex/once_flag.h

use crate::lib::tuple::{get_move_tuple, tuple_1};
use crate::lib::utility::__integer_sequence_0;
#[cfg(feature = "v8")]
use crate::lib::pthread::PTHREAD_MUTEX_TIMED_NP;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_mutex_t;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::struct_mutex::__pthread_mutex_s;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::thread_shared_types::__pthread_internal_list;
use rt::{Place as _, Ptr, Text as _};

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct mutex {
    pub __m: pthread_mutex_t,
}

#[cfg(feature = "v8")]
impl mutex {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __m: pthread_mutex_t {
                __data: __pthread_mutex_s {
                    __lock: 0,
                    __count: 0,
                    __owner: 0,
                    __nusers: 0,
                    __kind: PTHREAD_MUTEX_TIMED_NP as i32,
                    __spins: 0,
                    __elision: 0,
                    __list: __pthread_internal_list { __prev: Ptr::null(), __next: Ptr::null() },
                },
            },
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct once_flag {
    pub __state: usize,
}

impl once_flag {
    #[inline]
    pub unsafe fn new() -> Self { Self { __state: Self::UNSET } }

    pub const UNSET: usize = 0;

    pub const COMPLETE: usize = !0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __call_once_param<_Fp> {
    pub __f: Ptr<_Fp>,
}

impl<T: Copy> __call_once_param<tuple_1<Ptr<T>>> {
    #[inline]
    pub unsafe fn new(__f: Ptr<tuple_1<Ptr<T>>>) -> Self { Self { __f } }

    #[inline]
    pub unsafe fn call(&self)
    where
        Ptr<T>: Invoke,
    {
        CallOnceParamCallClosure::<tuple_1<Ptr<T>>> { this_: self.p() }.call(rt::zeroed!(__integer_sequence_0));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceParamCallClosure<_Fp> {
    pub this_: Ptr<__call_once_param<_Fp>>,
}

impl<T: Copy> CallOnceParamCallClosure<tuple_1<Ptr<T>>> {
    #[inline]
    pub unsafe fn call(&self, p1: __integer_sequence_0)
    where
        Ptr<T>: Invoke,
    {
        <Ptr<T> as Invoke>::__invoke(get_move_tuple(self.this_.__f));
    }
}

pub trait Invoke: Sized {
    unsafe fn __invoke(__args: Self);
}

pub unsafe fn __call_once_proxy<T: Copy>(__vp: Ptr<rt::c_void>)
where
    Ptr<T>: Invoke,
{
    let p = __vp.cast::<__call_once_param<tuple_1<Ptr<T>>>>();
    p.call();
}
