//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::include::v8_script::ScriptType;
use crate::lib::compare::{Closure, strong_ordering};
use crate::lib::string::{basic_string, cmp};
use crate::src::d8::d8::ModuleType;

impl Closure {
    #[inline]
    pub unsafe fn call_string(
        this: *const Self,
        __t: *const basic_string<i8>,
        __u: *const basic_string<i8>,
    ) -> strong_ordering {
        cmp(__t, __u)
    }

    #[inline]
    pub unsafe fn call_module_type(this: *const Self, __t: ModuleType, __u: ModuleType) -> strong_ordering {
        if (__t as i32) < __u as i32 {
            strong_ordering::LESS
        } else if __t as i32 > __u as i32 {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_script_type(this: *const Self, __t: ScriptType, __u: ScriptType) -> strong_ordering {
        if (__t as i32) < __u as i32 {
            strong_ordering::LESS
        } else if __t as i32 > __u as i32 {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }
}
