// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/runtime-support.h

use crate::src::common::globals::int31_t;

// Utility for extracting the underlying type of an enum, returns the type
// itself if not an enum.
pub unsafe fn CastToUnderlyingTypeIfEnum_isize(x: isize) -> isize { x }

pub unsafe fn CastToUnderlyingTypeIfEnum_int31_t(x: int31_t) -> int31_t { x }
