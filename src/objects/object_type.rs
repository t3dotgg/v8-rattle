// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/object-type.cc

use crate::src::base::logging::V8_Fatal;

pub unsafe fn CheckObjectType(raw_value: usize, raw_type: usize, raw_location: usize) -> usize {
    rt::fatal!(V8_Fatal, c"unreachable code")
}
