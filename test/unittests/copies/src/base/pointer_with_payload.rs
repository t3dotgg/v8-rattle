// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/pointer-with-payload.h

use crate::src::base::pointer_with_payload::{
    PAYLOAD_MASK_1, PAYLOAD_MASK_2, PointerWithPayloadVoidNodeType, PointerWithPayloadVoidZoneCompactSetTag,
};
use crate::src::maglev::hamt::HAMTNodeType;
use crate::src::zone::zone_compact_set::ZoneCompactSetTag;

impl PointerWithPayloadVoidZoneCompactSetTag {
    #[inline(always)]
    pub unsafe fn get_payload_zone_compact_set_tag(self) -> ZoneCompactSetTag {
        ZoneCompactSetTag::tag_handle_like((self.pointer_with_payload & PAYLOAD_MASK_2) as u32)
    }
}

impl PointerWithPayloadVoidNodeType {
    #[inline(always)]
    pub unsafe fn get_payload_node_type(self) -> HAMTNodeType {
        HAMTNodeType::node_type_i32((self.pointer_with_payload & PAYLOAD_MASK_1) as u8)
    }
}
