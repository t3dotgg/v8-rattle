// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use std::marker::PhantomData;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::CcTestExtensionFlags;
use crate::test_::cctest::cctest::CcTestExtensionId;
use rt::{Place as _, Ptr, Text as _};

impl CcTestExtensionFlags {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<CcTestExtensionId>) -> Self {
        let mut bits: i32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: PhantomData }
    }

    #[inline]
    // DCHECK_GT(sizeof(T) * 8, static_cast<size_t>(element));
    pub unsafe fn mask(element: CcTestExtensionId) -> i32 { 1i32.wrapping_shl(element as u32) }
}
