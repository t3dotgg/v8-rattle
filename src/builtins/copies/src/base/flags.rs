// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/flags.h

use std::marker::PhantomData;
use crate::src::base::flags::Flags;
use crate::src::codegen::code_stub_assembler::AllocationFlag;
use rt::{Place as _, Ptr, Text as _};

impl Flags<AllocationFlag, u8> {
    #[inline]
    pub unsafe fn from_flag_allocation_flag(flag: AllocationFlag) -> Self {
        Self { mask: flag as u8, _of: PhantomData }
    }

    #[inline]
    pub unsafe fn eq_2(self, flag: AllocationFlag) -> bool { self.mask as i32 == flag as i32 }
}
