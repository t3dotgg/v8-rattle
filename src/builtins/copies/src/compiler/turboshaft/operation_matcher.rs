// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/operation-matcher.h

use crate::src::compiler::turboshaft::index::{Any, V};
use crate::src::compiler::turboshaft::operation_matcher::OperationMatcher;
use rt::{Place as _, Ptr, Text as _};

impl OperationMatcher {
    #[inline]
    pub unsafe fn match_integral_word_ptr_constant(self, matched: V<Any>, constant: Ptr<isize>) -> bool {
        let mut v: isize = 0;
        if !self.match_integral_word64_constant_isize(matched, v.p()) {
            return false;
        }
        *constant.m() = v;
        true
    }
}
