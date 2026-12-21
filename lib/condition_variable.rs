//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__condition_variable/condition_variable.h

use crate::lib::x86_64_linux_gnu::bits::pthreadtypes::pthread_cond_t;
use crate::lib::x86_64_linux_gnu::bits::thread_shared_types::__pthread_cond_s;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct condition_variable {
    pub __cv: pthread_cond_t,
}

impl condition_variable {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __cv: pthread_cond_t {
                __data: __pthread_cond_s {
                    __wseq: 0,
                    __g1_start: 0,
                    __g_refs: [0, 0],
                    __g_size: [0, 0],
                    __g1_orig_size: 0,
                    __wrefs: 0,
                    __g_signals: [0, 0],
                },
            },
        }
    }
}
