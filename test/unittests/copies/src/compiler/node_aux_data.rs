// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/node-aux-data.h

use crate::src::compiler::node_aux_data::NodeAuxDataMap;
use rt::{Place as _, Ptr, Text as _};

impl NodeAuxDataMap {
    #[inline]
    pub unsafe fn destroy(&self) { self.map.destroy(); }
}
