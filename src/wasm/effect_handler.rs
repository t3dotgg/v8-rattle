// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/effect-handler.h

use crate::src::base::bit_field::{
    BIT_FIELD_MASK_1, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitFieldBool0U32, BitFieldU32_1_31,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EffectHandlerTagIndex {
    pub tag_and_kind_bytes: [u8; 4],
}

impl EffectHandlerTagIndex {
    #[inline(always)]
    pub unsafe fn tag_and_kind(&self) -> *mut u32 { &raw const self.tag_and_kind_bytes as *mut u32 }
}

impl EffectHandlerTagIndex {
    #[inline]
    pub unsafe fn is_switch(mut self) -> bool {
        BitFieldBool0U32::decode::<{ BitFieldBool0U32::MASK_BOOL }>(self.tag_and_kind().read_unaligned())
    }

    #[inline]
    pub unsafe fn index(mut self) -> u32 {
        BitFieldU32_1_31::decode_u32_3::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(
            self.tag_and_kind().read_unaligned(),
        )
    }

    #[inline]
    pub unsafe fn encode(this: *mut Self, is_switch: bool, tag_index: u32) {
        (*this).tag_and_kind().write_unaligned(
            BitFieldBool0U32::encode_bool::<{ BIT_FIELD_SHIFT_0 }>(is_switch)
                | BitFieldU32_1_31::encode_u32::<{ BitFieldU32_1_31::MAX }, { BIT_FIELD_SHIFT_1 }>(tag_index),
        );
    }

    #[inline]
    pub unsafe fn raw_value(mut self) -> u32 { self.tag_and_kind().read_unaligned() }
}
