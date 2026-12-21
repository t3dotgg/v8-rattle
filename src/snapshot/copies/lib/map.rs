// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::map::{MapI32String, MapIteratorI32String};
use crate::lib::memory::__static_fancy_pointer_cast;
use crate::lib::stdexcept::__throw_out_of_range_2;
use crate::lib::tree::TreeNodeI32String;
use crate::lib::utility::pair;
use rt::{Place as _, Ptr, Text as _};

impl MapI32String {
    #[inline]
    pub unsafe fn at(&self, __arg: Ptr<Ptr<i8>>) -> Ptr<i32> {
        let __child = self.__tree.__find_equal_mut(__arg).second;
        if (*__child).is_null() {
            __throw_out_of_range_2(c"map::at:  key not found".p());
        }
        __static_fancy_pointer_cast::<_, TreeNodeI32String>(*__child).__get_value().second.p()
    }

    #[inline]
    pub unsafe fn emplace_str(&self, __args: Ptr<Ptr<i8>>, __args_2: Ptr<i32>) -> pair<MapIteratorI32String, bool> {
        pair::<MapIteratorI32String, bool>::from_pair(self.__tree.__emplace_unique_i32(__args, __args_2))
    }
}
