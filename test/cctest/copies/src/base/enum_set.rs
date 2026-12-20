// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/enum-set.h

use crate::lib::initializer_list::initializer_list;
use crate::src::base::enum_set::EnumSet;

impl EnumSet<u32, i32> {
    #[inline]
    pub unsafe fn new_initializer_list_CcTestExtensionId(init: initializer_list<u32>) -> Self {
        let mut bits: i32 = 0;
        for e in rt::values(init.begin(), init.end()) {
            bits |= Self::base_Mask_T_358d5(e);
        }
        Self { bits_: bits, _of: std::marker::PhantomData }
    }
}
