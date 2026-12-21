// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::algorithm::equal_with_last2_ptr;
use crate::lib::string::string;
use crate::src::base::vector::Vector;
use rt::{Place as _, Ptr, Text as _};

impl Vector<string> {
    #[inline]
    pub unsafe fn eq_as_string(self, other: Vector<string>) -> bool {
        equal_with_last2_ptr(self.begin(), self.end(), other.begin(), other.end())
    }
}
