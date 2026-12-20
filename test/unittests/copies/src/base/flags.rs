// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use crate::src::base::flags::{Flags, bitand_3};
use crate::src::compiler::node_matchers::AddressOption;
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};

impl Flags<Flag1, u32> {
    #[inline]
    pub unsafe fn from_flag_flag1(flag: Flag1) -> Self { Self { mask: flag as u32, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn ne(self, flags: Self) -> bool { !self.eq_2(flags) }

    #[inline]
    pub unsafe fn bitand_assign(this: *mut Self, flag: Flag1) -> *mut Self {
        Self::bitand_assign_flags(this, Self::from_flag_flag1(flag))
    }
}

impl Flags<Option_, u32> {
    #[inline]
    pub unsafe fn from_flag_option(flag: Option_) -> Self { Self { mask: flag as u32, _of: std::marker::PhantomData } }
}

impl Flags<AddressOption, u8> {
    #[inline]
    pub unsafe fn from_flag_address_option(flag: AddressOption) -> Self {
        Self { mask: flag as u8, _of: std::marker::PhantomData }
    }
}

#[inline]
pub unsafe fn bitand(flag: Flag1, flags: Flags<Flag1, u32>) -> Flags<Flag1, u32> {
    bitand_3::<Flag1>(<Flags<Flag1, u32>>::from_flag_flag1(flag), flags)
}
