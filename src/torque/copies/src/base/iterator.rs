// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__tree::__tree_iterator_a6cf;
use crate::lib::map::{__map_iterator, map_string_Symbol};
use crate::src::base::iterator::{iterator_range_150e, make_iterator_range};
use crate::src::torque::copies::lib::__iterator::reverse_access::{rbegin_map_string_Symbol, rend_map_string_Symbol};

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
pub unsafe fn Reversed_map_string_Symbol(t: *mut map_string_Symbol) -> iterator_range_150e {
    make_iterator_range::<reverse_iterator<__map_iterator<__tree_iterator_a6cf>>>(
        rbegin_map_string_Symbol(t),
        rend_map_string_Symbol(t),
    )
}
