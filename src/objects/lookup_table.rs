// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-table.h

use crate::src::objects::fixed_primitive_array::FixedUInt32Array;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupTable_10 {
    pub base: FixedUInt32Array,
}
