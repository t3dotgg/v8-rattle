// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use std::marker::PhantomData;
use crate::src::base::flags::{AddressOptions, Flags1, Options, bitand_2};
use crate::src::compiler::node_matchers::AddressOption;
use crate::test_::unittests::base::flags_unittest::{Flag1, Option_};
use rt::{Place as _, Ptr, Text as _};

impl Flags1 {
    #[inline]
    pub unsafe fn from_flag_flag1(flag: Flag1) -> Self { Self { mask: flag as u32, _of: PhantomData } }

    #[inline]
    pub unsafe fn bitand_assign(&self, flag: Flag1) -> Ptr<Self> {
        self.bitand_assign_flags(Self::from_flag_flag1(flag))
    }
}

impl Options {
    #[inline]
    pub unsafe fn from_flag_option(flag: Option_) -> Self { Self { mask: flag as u32, _of: PhantomData } }
}

impl AddressOptions {
    #[inline]
    pub unsafe fn from_flag_address_option(flag: AddressOption) -> Self { Self { mask: flag as u8, _of: PhantomData } }
}

#[inline]
pub unsafe fn bitand(flag: Flag1, flags: Flags1) -> Flags1 { bitand_2(Flags1::from_flag_flag1(flag), flags) }
