// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/slots.h

use crate::src::objects::slots::SlotBase_FullObjectSlot_usize_8;

impl SlotBase_FullObjectSlot_usize_8 {
    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.ptr_ != other.ptr_ }
}
