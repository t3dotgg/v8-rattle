//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/reverse.h

use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::src::execution::frames::FrameSummary;

#[inline]
pub unsafe fn __reverse_impl_b6e2(
    mut __first: *mut FrameSummary,
    mut __last: *mut FrameSummary,
    p3: random_access_iterator_tag,
) {
    if __first != __last {
        while __first < {
            __last = __last.sub(1);
            __last
        } {
            _IterOps__ClassicAlgPolicy::iter_swap_3cde(__first, __last);
            __first = __first.add(1);
        }
    }
}

#[inline]
pub unsafe fn __reverse_c543(__first: *mut FrameSummary, __last: *mut FrameSummary) {
    __reverse_impl_b6e2(__first, __last, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn reverse_FrameSummary_ptr(__first: *mut FrameSummary, __last: *mut FrameSummary) {
    __reverse_c543(__first, __last);
}
