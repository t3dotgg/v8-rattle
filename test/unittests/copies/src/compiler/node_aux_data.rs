// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-aux-data.h

use crate::src::base::hashing::hash;
use crate::src::compiler::node_aux_data::NodeAuxDataMap;
use crate::src::zone::zone_containers::ZoneUnorderedMap;

impl NodeAuxDataMap {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <ZoneUnorderedMap<u32, i32, hash<u32>>>::destroy(&raw mut (*this).map); }
}
