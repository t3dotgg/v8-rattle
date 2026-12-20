// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-aux-data.h

use crate::src::compiler::node_aux_data::NodeAuxDataMap_i32_m1;
use crate::src::zone::zone_containers::ZoneUnorderedMap_u32_i32;

impl NodeAuxDataMap_i32_m1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ZoneUnorderedMap_u32_i32::internal_dtor_01029(&raw mut (*this).map_); }
}
