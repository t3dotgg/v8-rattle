// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/size.h

use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::lib::__ranges::size::__fn;

impl __fn {
    // `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_vector_ArgSpec_ref(self, __t: *mut vector_ArgSpec) -> usize { vector_ArgSpec::size(__t) }
}
