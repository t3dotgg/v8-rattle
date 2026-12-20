// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::vector::VectorTypePtrAllocator;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::earley_parser::ParseResultHolderBaseTypeId;
use crate::src::torque::ls::json::JsonValueEnum;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::VisitResult;

#[inline(always)]
pub unsafe fn cmp_eq_impl_type(lhs: *const VectorTypePtrAllocator, rhs: *const VectorTypePtrAllocator) -> bool {
    eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_source_id(lhs: SourceId, rhs: SourceId) -> bool { lhs.eq(rhs) != 0 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_visit_result(lhs: *const VisitResult, rhs: *const VisitResult) -> bool {
    VisitResult::eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_type_id(lhs: ParseResultHolderBaseTypeId, rhs: ParseResultHolderBaseTypeId) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_json_value_enum(lhs: JsonValueEnum, rhs: JsonValueEnum) -> bool { lhs == rhs }
