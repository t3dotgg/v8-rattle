// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/object-start-bitmap.h

use crate::src::heap::cppgc_internal::globals::AccessMode;
use crate::src::heap::cppgc_internal::object_start_bitmap::ObjectStartBitmap;

impl ObjectStartBitmap {
    #[inline]
    pub unsafe fn check_bit(this: *const Self, header_address: *const u8) -> bool {
        let mut cell_index: usize = 0;
        let mut object_bit: usize = 0;
        Self::object_start_index_and_bit(this, header_address, &raw mut cell_index, &raw mut object_bit);
        (Self::load::<{ AccessMode::NonAtomic as u8 }>(this, cell_index) as i32 & 1i32.wrapping_shl(object_bit as u32))
            != 0
    }
}
