//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h

use crate::lib::__functional::operations::less;
use crate::src::copies::lib::__utility::lazy_synth_three_way_comparator::__lazy_synth_three_way_comparator_less_string_view_string_view;

impl __lazy_synth_three_way_comparator_less_string_view_string_view {
    #[inline]
    pub unsafe fn new(p1: less) -> Self { Self { _empty: 0 } }
}
