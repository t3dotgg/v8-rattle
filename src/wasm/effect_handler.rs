// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/effect-handler.h

use crate::src::base::bit_field::{BIT_FIELD_MASK_1, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectHandlerTagIndex {
    pub tag_and_kind_bytes: [u8; 4],
}

impl EffectHandlerTagIndex {
    #[inline(always)]
    pub unsafe fn tag_and_kind(&self) -> Ptr<u32> { Ptr::new(&raw const self.tag_and_kind_bytes as *mut u32) }
}

impl EffectHandlerTagIndex {
    #[inline]
    pub unsafe fn is_switch(self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.tag_and_kind().read_unaligned())
    }

    #[inline]
    pub unsafe fn index(self) -> u32 {
        BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(
            self.tag_and_kind().read_unaligned(),
        )
    }

    #[inline]
    pub unsafe fn encode(&self, is_switch: bool, tag_index: u32) {
        self.tag_and_kind().write_unaligned(
            <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(is_switch)
                | BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                    tag_index,
                ),
        );
    }

    #[inline]
    pub unsafe fn raw_value(self) -> u32 { self.tag_and_kind().read_unaligned() }
}
