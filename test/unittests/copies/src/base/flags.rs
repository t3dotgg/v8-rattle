// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::base::flags::{Flags, base_op_and_T_T_4be21};
use crate::test_::unittests::base::flags_unittest::Flag1;

impl Flags<u32, u32> {
    #[inline]
    pub unsafe fn op_ne_Flags1_ref(self, flags: Self) -> bool { !self.base_op_eq_T_const_3938b(flags) }

    #[inline]
    pub unsafe fn op_and_assign_Flag1(this: *mut Self, flag: Flag1) -> *mut Self {
        Self::base_op_and_assign_T_6de1b(this, Self::base_new_T_a7beb(flag))
    }
}

#[inline]
pub unsafe fn op_and(flag: Flag1, flags: Flags<u32, u32>) -> Flags<u32, u32> {
    base_op_and_T_T_4be21(Flags::<u32, u32>::base_new_T_a7beb(flag), flags)
}
