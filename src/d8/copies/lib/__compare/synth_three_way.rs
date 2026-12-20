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
use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__compare::synth_three_way::Lambda;
use crate::lib::string::{op_cmp_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::src::d8::d8::{Counter, ModuleType};

impl Lambda {
    #[inline]
    pub unsafe fn call_string_string(this: *const Self, __t: *const string, __u: *const string) -> strong_ordering {
        op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__t, __u)
    }

    #[inline]
    pub unsafe fn call_Counter_ptr_Counter_ptr(
        this: *const Self,
        __t: *mut Counter,
        __u: *mut Counter,
    ) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_ModuleType_ModuleType(this: *const Self, __t: ModuleType, __u: ModuleType) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }

    #[inline]
    pub unsafe fn call_ScriptType_ScriptType(this: *const Self, __t: ScriptType, __u: ScriptType) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }
}
