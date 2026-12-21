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
use crate::lib::string::{cmp, string};
use crate::src::d8::d8::ModuleType;
use rt::{Place as _, Ptr, Text as _};

impl Closure {
    #[inline]
    pub unsafe fn call_string(&self, __t: Ptr<string>, __u: Ptr<string>) -> strong_ordering { cmp(__t, __u) }

    #[inline]
    pub unsafe fn call_module_type(&self, __t: ModuleType, __u: ModuleType) -> strong_ordering {
        if (__t as i32) < __u as i32 {
            strong_ordering::LESS
        } else if __t as i32 > __u as i32 {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }

    #[inline]
    pub unsafe fn call_script_type(&self, __t: ScriptType, __u: ScriptType) -> strong_ordering {
        if (__t as i32) < __u as i32 {
            strong_ordering::LESS
        } else if __t as i32 > __u as i32 {
            strong_ordering::GREATER
        } else {
            strong_ordering::EQUAL
        }
    }
}
