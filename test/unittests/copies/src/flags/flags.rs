// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flags.cc

use crate::src::flags::flags::{FindFlagByPointer, FlagValue_f64, FlagValue_u32, FlagValue_usize};
use crate::src::flags::flags_impl::{Flag, flag_set_by};

impl FlagValue_f64 {
    pub unsafe fn Set(this: *mut Self, new_value: f64) {
        let flag = FindFlagByPointer(this as *const rt::c_void);
        // {size_t} may alias {unsigned int} or {uint64_t} depending on the platform,
        // so check the runtime {Flag::FlagType} first.
        Flag::set_float_variable(flag, new_value, flag_set_by::kCommandLine);
    }
}

impl FlagValue_u32 {
    pub unsafe fn Set(this: *mut Self, new_value: u32) {
        let flag = FindFlagByPointer(this as *const rt::c_void);
        // {size_t} may alias {unsigned int} or {uint64_t} depending on the platform,
        // so check the runtime {Flag::FlagType} first.
        Flag::set_uint_variable(flag, new_value, flag_set_by::kCommandLine);
    }
}

impl FlagValue_usize {
    pub unsafe fn Set(this: *mut Self, new_value: usize) {
        let flag = FindFlagByPointer(this as *const rt::c_void);
        // {size_t} may alias {unsigned int} or {uint64_t} depending on the platform,
        // so check the runtime {Flag::FlagType} first.
        if Flag::type_(flag) as i32 == Flag::TYPE_SIZE_T as i32 {
            Flag::set_size_t_variable(flag, new_value, flag_set_by::kCommandLine);
            return;
        }
        Flag::set_uint64_variable(flag, new_value, flag_set_by::kCommandLine);
    }
}
