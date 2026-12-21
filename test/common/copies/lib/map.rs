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

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_script::Module;
use crate::lib::map::{MapMockObjectState, MapModuleU16};
use crate::lib::memory::allocator;
use crate::lib::tuple::{forward_as_tuple_2, forward_as_tuple_with_arg};
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

impl MapMockObjectState {
    #[inline]
    pub unsafe fn count_void(&self, __k: Ptr<Ptr<rt::c_void>>) -> usize { self.__tree.__count_unique_void(__k) }
}

impl MapModuleU16 {
    pub unsafe fn index_copy_u16(&self, __k: Ptr<vector<u16, allocator<u16>>>) -> Ptr<Global<Module>> {
        self.__tree
            .__emplace_unique_u16(
                PIECEWISE_CONSTRUCT_STATIC.p(),
                Ptr::to(&mut forward_as_tuple_with_arg(__k)),
                Ptr::to(&mut forward_as_tuple_2()),
            )
            .first
            .second
            .p()
    }
}
