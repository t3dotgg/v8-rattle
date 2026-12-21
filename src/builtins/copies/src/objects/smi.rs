// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/smi.h

use crate::src::common::operation::Operation;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::runtime::runtime::DebugPrintValueType;
use rt::{Place as _, Ptr, Text as _};

impl Smi {
    #[inline]
    pub unsafe fn from_enum_operation(value: Operation) -> TaggedSmi { Self::from_int(value as i32) }

    #[inline]
    pub unsafe fn from_enum_debug_print_value_type(value: DebugPrintValueType) -> TaggedSmi {
        Self::from_int(value as i32)
    }
}
