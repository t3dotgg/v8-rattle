// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::variant::VariantI8I32;
use crate::test_::fuzzer::copies::lib::variant::eq;
use rt::{Place as _, Ptr, Text as _};

#[inline(always)]
pub unsafe fn cmp_eq_impl(lhs: Ptr<VariantI8I32>, rhs: Ptr<VariantI8I32>) -> bool { eq(lhs, rhs) }
