// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/smi.h

use crate::src::common::operation::Operation;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::runtime::runtime::DebugPrintValueType;

impl Smi {
    #[inline]
    pub unsafe fn FromEnum_Operation(value: Operation) -> Tagged_Smi { Self::FromInt(value as i32) }

    #[inline]
    pub unsafe fn FromEnum_DebugPrintValueType(value: DebugPrintValueType) -> Tagged_Smi { Self::FromInt(value as i32) }
}
