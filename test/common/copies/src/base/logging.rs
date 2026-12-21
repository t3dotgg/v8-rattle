// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::src::codegen::machine_type::MachineType;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn cmp_ne_impl(lhs: MachineType, rhs: MachineType) -> bool { lhs.ne(rhs) }
