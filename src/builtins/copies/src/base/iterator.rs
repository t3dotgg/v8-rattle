// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::initializer_list::initializer_list;
use crate::src::base::iterator::{iterator_range, make_iterator_range};
use crate::src::builtins::copies::lib::__iterator::reverse_access::{rbegin_Register, rend_Register};
use crate::src::codegen::x64::register_x64::Register;

/// {Reversed} returns a container adapter usable in a range-based "for"
/// statement for iterating a reversible container in reverse order.
///
/// Example:
///
///   std::vector<int> v = ...;
///   for (int i : base::Reversed(v)) {
///     // iterates through v from back to front
///   }
///
/// The signature avoids binding to temporaries (T&& / const T&) on purpose. The
/// lifetime of a temporary would not extend to a range-based for loop using it.
pub unsafe fn Reversed_const_initializer_list_Register(
    t: initializer_list<Register>,
) -> iterator_range<reverse_iterator<*const Register>> {
    make_iterator_range::<reverse_iterator<*const Register>>(rbegin_Register(t), rend_Register(t))
}
