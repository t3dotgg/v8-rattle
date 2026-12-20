// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flags.cc

use crate::src::flags::flags::{FindFlagByPointer, FlagValue};
use crate::src::flags::flags_impl::{Flag, flag_set_by};

impl FlagValue<i32> {
    pub unsafe fn Set_i32(this: *mut Self, new_value: i32) {
        let flag = FindFlagByPointer(this as *const rt::c_void);
        // {size_t} may alias {unsigned int} or {uint64_t} depending on the platform,
        // so check the runtime {Flag::FlagType} first.
        Flag::set_int_variable(flag, new_value, flag_set_by::kCommandLine);
    }
}

impl FlagValue<u32> {
    pub unsafe fn Set_u32(this: *mut Self, new_value: u32) {
        let flag = FindFlagByPointer(this as *const rt::c_void);
        // {size_t} may alias {unsigned int} or {uint64_t} depending on the platform,
        // so check the runtime {Flag::FlagType} first.
        Flag::set_uint_variable(flag, new_value, flag_set_by::kCommandLine);
    }
}

impl FlagValue<usize> {
    pub unsafe fn Set_usize(this: *mut Self, new_value: usize) {
        let flag = FindFlagByPointer(this as *const rt::c_void);
        // {size_t} may alias {unsigned int} or {uint64_t} depending on the platform,
        // so check the runtime {Flag::FlagType} first.
        if Flag::type_(flag) == Flag::TYPE_SIZE_T {
            Flag::set_size_t_variable(flag, new_value, flag_set_by::kCommandLine);
            return;
        }
        Flag::set_uint64_variable(flag, new_value, flag_set_by::kCommandLine);
    }
}
