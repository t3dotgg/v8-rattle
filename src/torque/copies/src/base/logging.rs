// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::src::torque::copies::lib::__vector::comparison::op_eq_const_Type_ptr_2185;
use crate::src::torque::copies::lib::__vector::vector::vector_const_Type_ptr;
use crate::src::torque::earley_parser::ParseResultHolderBase_TypeId;
use crate::src::torque::ls::json::JsonValue_Enum;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::VisitResult;

#[inline(always)]
pub unsafe fn CmpEQImpl_35ac(lhs: *const vector_const_Type_ptr, rhs: *const vector_const_Type_ptr) -> bool {
    op_eq_const_Type_ptr_2185(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_SourceId_ref_SourceId_ref(lhs: SourceId, rhs: SourceId) -> bool { lhs.op_eq(rhs) != 0 }

#[inline(always)]
pub unsafe fn CmpEQImpl_VisitResult_ref_VisitResult_ref(lhs: *const VisitResult, rhs: *const VisitResult) -> bool {
    VisitResult::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TypeId_TypeId(lhs: ParseResultHolderBase_TypeId, rhs: ParseResultHolderBase_TypeId) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Enum_Enum(lhs: JsonValue_Enum, rhs: JsonValue_Enum) -> bool { lhs as i32 == rhs as i32 }
