// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/earley-parser.h

use crate::lib::string::string;
use crate::src::torque::earley_parser::{ParseResult, ParseResultHolderBase};

impl ParseResult {
    #[inline]
    pub unsafe fn Cast_string(this: *mut Self) -> *mut string {
        ParseResultHolderBase::Cast_string((*this).value_.__Cr_op_arrow_const_d8592())
    }
}
