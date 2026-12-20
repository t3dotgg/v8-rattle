// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::variant::variant_i32_string;
use crate::test_::fuzzer::copies::lib::variant::op_eq_i32_string;

#[inline(always)]
pub unsafe fn CmpEQImpl_7bf1(lhs: *const variant_i32_string, rhs: *const variant_i32_string) -> bool {
    op_eq_i32_string(lhs, rhs)
}
