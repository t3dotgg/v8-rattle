// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/vector.h

use crate::lib::iterator::data_mut;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::test_::cctest::copies::lib::algorithm::equal;
use crate::test_::cctest::copies::lib::iterator::size;

impl Vector<string> {
    #[inline]
    pub unsafe fn eq_as_string(self, other: ConstVector<string>) -> bool {
        equal(self.begin(), self.end(), other.begin(), other.end())
    }
}

/// Construct a Vector from anything compatible with std::data and std::size (ie,
/// an array, or a container providing a {data()} and {size()} accessor).
#[inline]
pub unsafe fn vector_of(c: *mut vector<string, allocator<string>>) -> Vector<string> {
    vector_of_with_size::<*mut string, _>(data_mut(c), size(c))
}
