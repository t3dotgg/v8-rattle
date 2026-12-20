//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/make_transparent.h

use crate::lib::__functional::operations::{__Cr_less_755af, __Cr_less_8c751};
use crate::lib::__utility::pair::pair;
use crate::lib::map::__map_value_compare;

pub unsafe fn __Cr___as_transparent_T_47_711c7<_ArgumentType: Copy, T: Copy>(
    p1: __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, __Cr_less_755af<_ArgumentType>>,
) -> __map_value_compare<_ArgumentType, pair<_ArgumentType, T>, __Cr_less_8c751> {
    __map_value_compare::<_ArgumentType, pair<_ArgumentType, T>, __Cr_less_8c751>::new()
}

pub unsafe fn __Cr___as_transparent_T_47_66c33<_ArgumentType: Copy>(
    p1: __Cr_less_755af<_ArgumentType>,
) -> __Cr_less_8c751 {
    rt::zeroed!(__Cr_less_8c751)
}
