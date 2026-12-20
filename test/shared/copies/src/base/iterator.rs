// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/iterator.h

use crate::test_::shared::copies::lib::__iterator::reverse_access::{rbegin_vector_vector_i32, rend_vector_vector_i32};
use crate::test_::shared::copies::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_vector_i32_ptr;
use crate::test_::shared::copies::lib::__vector::vector::vector_vector_i32;

// The intention of the base::iterator_range class is to encapsulate two
// iterators so that the range defined by the iterators can be used like
// a regular STL container (actually only a subset of the full container
// functionality is available usually).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct iterator_range_eabe {
    pub begin_: reverse_iterator___wrap_iter_vector_i32_ptr,
    pub end_: reverse_iterator___wrap_iter_vector_i32_ptr,
}

impl iterator_range_eabe {
    #[inline]
    pub unsafe fn new(
        begin: reverse_iterator___wrap_iter_vector_i32_ptr,
        end: reverse_iterator___wrap_iter_vector_i32_ptr,
    ) -> Self {
        Self { begin_: begin, end_: end }
    }

    #[inline]
    pub unsafe fn begin(self) -> reverse_iterator___wrap_iter_vector_i32_ptr { self.begin_ }

    #[inline]
    pub unsafe fn end(self) -> reverse_iterator___wrap_iter_vector_i32_ptr { self.end_ }
}

pub unsafe fn make_iterator_range_47aa(
    begin: reverse_iterator___wrap_iter_vector_i32_ptr,
    end: reverse_iterator___wrap_iter_vector_i32_ptr,
) -> iterator_range_eabe {
    iterator_range_eabe::new(begin, end)
}

// {Reversed} returns a container adapter usable in a range-based "for"
// statement for iterating a reversible container in reverse order.
//
// Example:
//
//   std::vector<int> v = ...;
//   for (int i : base::Reversed(v)) {
//     // iterates through v from back to front
//   }
//
// The signature avoids binding to temporaries (T&& / const T&) on purpose. The
// lifetime of a temporary would not extend to a range-based for loop using it.
pub unsafe fn Reversed_vector_vector_i32(t: *mut vector_vector_i32) -> iterator_range_eabe {
    make_iterator_range_47aa(rbegin_vector_vector_i32(t), rend_vector_vector_i32(t))
}
