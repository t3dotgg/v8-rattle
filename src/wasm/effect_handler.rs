// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/effect-handler.h

use crate::src::base::bit_field::{
    BitField_bool_0_1, BitField_u32_1_31, base_kMask_e2ccc, base_kShift_185f4, base_kShift_41d33,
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
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(
            self.tag_and_kind().read_unaligned(),
        )
    }

    #[inline]
    pub unsafe fn index(mut self) -> u32 {
        BitField_u32_1_31::base_decode_u32_f0a0f::<{ base_kMask_e2ccc }, { base_kShift_41d33 }>(
            self.tag_and_kind().read_unaligned(),
        )
    }

    #[inline]
    pub unsafe fn encode(this: *mut Self, is_switch: bool, tag_index: u32) {
        (*this).tag_and_kind().write_unaligned(
            BitField_bool_0_1::base_encode_bool_2f93b::<{ base_kShift_185f4 }>(is_switch)
                | BitField_u32_1_31::base_encode_u32_83011::<
                    { BitField_u32_1_31::base_kMax_e798b },
                    { base_kShift_41d33 },
                >(tag_index),
        );
    }

    #[inline]
    pub unsafe fn raw_value(mut self) -> u32 { self.tag_and_kind().read_unaligned() }
}
