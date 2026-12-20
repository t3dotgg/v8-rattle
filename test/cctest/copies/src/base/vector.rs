// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::string::string;
use crate::src::base::vector::{ConstVector, Vector};
use crate::test_::cctest::copies::lib::algorithm::equal;

impl Vector<string> {
    #[inline]
    pub unsafe fn eq_as_string(self, other: ConstVector<string>) -> bool {
        equal(self.begin(), self.end(), other.begin(), other.end())
    }
}
