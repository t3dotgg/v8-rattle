// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/earley-parser.h

use crate::lib::string::basic_string;
use crate::src::torque::earley_parser::{ParseResult, ParseResultHolderBase};

impl ParseResult {
    #[inline]
    pub unsafe fn Cast_string(this: *mut Self) -> *mut basic_string<i8> {
        ParseResultHolderBase::Cast_string((*this).value_.op_arrow())
    }
}
