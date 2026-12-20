// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::test_::cctest::cctest::CcTestExtensionId;
use crate::test_::cctest::copies::lib::initializer_list::initializer_list_CcTestExtensionId;

// A poor man's version of STL's bitset: A bit set of enums E (without explicit
// values), fitting into an integral type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CcTestExtensionFlags {
    pub bits_: i32,
}

impl CcTestExtensionFlags {
    #[inline]
    pub unsafe fn new(init: initializer_list_CcTestExtensionId) -> Self {
        let mut bits: i32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::Mask(e);
        }
        Self { bits_: bits }
    }

    #[inline]
    pub unsafe fn contains(self, element: CcTestExtensionId) -> bool { (self.bits_ & Self::Mask(element)) != 0 }

    #[inline]
    pub unsafe fn Mask(element: CcTestExtensionId) -> i32 { 1i32.wrapping_shl(element) }
}
