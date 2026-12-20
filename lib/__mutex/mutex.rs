//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__mutex/mutex.h

use crate::lib::pthread::PTHREAD_MUTEX_TIMED_NP;
use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_mutex_t;
use crate::lib::x86_64_linux_gnu::bits::struct_mutex::__pthread_mutex_s;
use crate::lib::x86_64_linux_gnu::bits::thread_shared_types::__pthread_internal_list;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct mutex {
    pub __m_: pthread_mutex_t,
}

impl mutex {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __m_: pthread_mutex_t {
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
