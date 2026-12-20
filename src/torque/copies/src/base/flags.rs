// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::base::flags::Flags;
use crate::src::torque::constants::AbstractTypeFlag;
use crate::src::torque::cpp_builder::Function_FunctionFlag;
use crate::src::torque::types::StructType_ClassificationFlag;

impl Flags<i32, i32> {
    #[inline]
    pub unsafe fn op_eq_ClassificationFlag(self, flag: StructType_ClassificationFlag) -> bool { self.mask_ == flag }
}

impl Flags<u32, u32> {
    #[inline]
    pub unsafe fn op_eq_FunctionFlag(self, flag: Function_FunctionFlag) -> bool { self.mask_ == flag }

    /// Sets or clears given flag.
    #[inline]
    pub unsafe fn set_FunctionFlag(this: *mut Self, flag: Function_FunctionFlag, value: bool) -> *mut Self {
        Self::set_Flags_FunctionFlag_u32_ref(this, &Self::base_new_T_a7beb(flag), value)
    }

    /// Sets or clears given flags.
    #[inline]
    pub unsafe fn set_Flags_FunctionFlag_u32_ref(this: *mut Self, flags: *const Self, value: bool) -> *mut Self {
        if value {
            return Self::base_op_or_assign_T_81149(this, *flags);
        }
        Self::base_op_and_assign_T_6de1b(this, (*flags).base_op_not_const_0d4b9())
    }
}

#[inline]
pub unsafe fn op_or(flags: Flags<i32, i32>, flag: AbstractTypeFlag) -> Flags<i32, i32> {
    op_or_AbstractTypeFlags_ref(flags, Flags::<i32, i32>::base_new_T_a7beb(flag))
}

#[inline]
pub unsafe fn op_or_AbstractTypeFlags_ref(flags1: Flags<i32, i32>, flags2: Flags<i32, i32>) -> Flags<i32, i32> {
    Flags::<i32, i32>::base_new_T_8f479(flags1.mask_ | flags2.mask_)
}
