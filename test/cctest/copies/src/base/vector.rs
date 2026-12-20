// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::string::basic_string;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::test_::cctest::copies::lib::__algorithm::equal::equal_string_ptr_const_string_ptr;

impl base_Vector_02473<basic_string<i8>> {
    #[inline]
    pub unsafe fn op_eq_string(self, other: base_Vector_d161b<basic_string<i8>>) -> bool {
        equal_string_ptr_const_string_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}
