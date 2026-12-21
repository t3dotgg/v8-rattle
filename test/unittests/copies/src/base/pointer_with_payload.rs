// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/pointer-with-payload.h

use crate::src::base::pointer_with_payload::{PAYLOAD_MASK_1, PAYLOAD_MASK_2, PointerWithPayload};
use crate::src::maglev::hamt::HAMTNodeType;
use crate::src::zone::zone_compact_set::ZoneCompactSetTag;
use rt::{Place as _, Ptr, Text as _};

impl PointerWithPayload<(), ZoneCompactSetTag, 2> {
    #[inline(always)]
    pub unsafe fn get_payload(self) -> ZoneCompactSetTag {
        ZoneCompactSetTag::from_raw_handle_like((self.pointer_with_payload & PAYLOAD_MASK_2) as u32)
    }
}

impl PointerWithPayload<(), HAMTNodeType, 1> {
    #[inline(always)]
    pub unsafe fn get_payload(self) -> HAMTNodeType {
        HAMTNodeType::from_raw_i32((self.pointer_with_payload & PAYLOAD_MASK_1) as u8)
    }
}
