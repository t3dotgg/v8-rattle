// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::string;

#[inline]
pub unsafe fn __advance_d744(
    __i: *mut reverse_iterator<__wrap_iter<*mut string>>,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    reverse_iterator::<__wrap_iter<*mut string>>::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn advance_6426(__i: *mut reverse_iterator<__wrap_iter<*mut string>>, __orig_n: isize) {
    let n = __orig_n;
    __advance_d744(__i, n, rt::zeroed!(random_access_iterator_tag));
}
