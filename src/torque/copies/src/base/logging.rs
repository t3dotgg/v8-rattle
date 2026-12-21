// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::vector::TypeVector;
use crate::src::torque::copies::lib::vector::eq;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::VisitResult;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn cmp_eq_impl_type_vector(lhs: Ptr<TypeVector>, rhs: Ptr<TypeVector>) -> bool { eq(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_source_id(lhs: SourceId, rhs: SourceId) -> bool { lhs.eq(rhs) != 0 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_visit_result(lhs: Ptr<VisitResult>, rhs: Ptr<VisitResult>) -> bool { (*lhs).eq(rhs) }
