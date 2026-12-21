// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/x64/macro-assembler-x64.h

use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::function_kind::FunctionKind;
use rt::{Place as _, Ptr, Text as _};

pub const DECODE_FIELD_SHIFT_FUNCTION_KIND: i32 = BIT_FIELD_SHIFT_0;

pub const DECODE_FIELD_SHIFT_CODE_KIND: i32 = BIT_FIELD_SHIFT_0;

pub const DECODE_FIELD_MASK_CODE_KIND: i32 = (<BitField<CodeKind, 0, 4>>::MASK_CODE_KIND >> BIT_FIELD_SHIFT_0) as i32;

pub const DECODE_FIELD_MASK_FUNCTION_KIND: i32 =
    (<BitField<FunctionKind, 0, 5>>::MASK_FUNCTION_KIND >> BIT_FIELD_SHIFT_0) as i32;
