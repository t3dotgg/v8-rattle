// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-table.h

use crate::src::objects::fixed_primitive_array::FixedUInt32Array;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LookupTable {
    pub base: FixedUInt32Array,
}

rt::derives!(LookupTable, base: FixedUInt32Array);
