//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/mutex.h, third_party/libc++/src/include/__mutex/once_flag.h

use crate::experimental::redline::commands::roundtrip_command::Call;
use crate::lib::tuple::{get_move_0_move_tuple_move, tuple};
use crate::lib::type_traits::__invoke_2;
use crate::lib::utility::IntegerSequence0_3;
#[cfg(feature = "v8")]
use crate::lib::pthread::PTHREAD_MUTEX_TIMED_NP;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_mutex_t;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::struct_mutex::__pthread_mutex_s;
#[cfg(feature = "v8")]
use crate::lib::x86_64_linux_gnu::bits::thread_shared_types::__pthread_internal_list;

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
                    __list: __pthread_internal_list {
                        __prev: std::ptr::null_mut::<__pthread_internal_list>(),
                        __next: std::ptr::null_mut::<__pthread_internal_list>(),
                    },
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
    pub __f: *mut _Fp,
}

impl<T: Copy> __call_once_param<tuple<*mut T>> {
    #[inline]
    pub unsafe fn new(__f: *mut tuple<*mut T>) -> Self { Self { __f } }

    #[inline]
    pub unsafe fn call(this: *mut Self)
    where
        T: Call,
    {
        CallOnceParamCallClosure::<tuple<*mut T>>::call(
            &CallOnceParamCallClosure::<tuple<*mut T>> { this_: this },
            rt::zeroed!(IntegerSequence0_3),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallOnceParamCallClosure<_Fp> {
    pub this_: *mut __call_once_param<_Fp>,
}

impl<T: Copy> CallOnceParamCallClosure<tuple<*mut T>> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: IntegerSequence0_3)
    where
        T: Call,
    {
        __invoke_2::<T>(get_move_0_move_tuple_move::<T>((*(*this).this_).__f));
    }
}
