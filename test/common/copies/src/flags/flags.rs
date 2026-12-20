// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/flags/flags.cc

use crate::src::flags::flags::{FindFlagByPointer, FlagValue_i32};
use crate::src::flags::flags_impl::{Flag, flag_set_by};

impl FlagValue_i32 {
    pub unsafe fn Set(this: *mut Self, new_value: i32) {
        let flag = FindFlagByPointer(this as *const rt::c_void);
        // {size_t} may alias {unsigned int} or {uint64_t} depending on the platform,
        // so check the runtime {Flag::FlagType} first.
        Flag::set_int_variable(flag, new_value, flag_set_by::kCommandLine);
    }
}
