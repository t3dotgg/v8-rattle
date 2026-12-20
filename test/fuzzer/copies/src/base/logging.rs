// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::variant::VariantString;
use crate::test_::fuzzer::copies::lib::variant::eq;

#[inline(always)]
pub unsafe fn cmp_eq_impl(lhs: *const VariantString, rhs: *const VariantString) -> bool { eq(lhs, rhs) }
