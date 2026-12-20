// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::CcTestExtensionFlags;
use crate::test_::cctest::cctest::CcTestExtensionId;

impl CcTestExtensionFlags {
    #[inline]
    pub unsafe fn from_initializer_list(init: initializer_list<CcTestExtensionId>) -> Self {
        let mut bits: i32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::mask(e);
        }
        Self { bits, _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn mask(element: CcTestExtensionId) -> i32 { 1i32.wrapping_shl(element as u32) }
}
