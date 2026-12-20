// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::lib::__hash_table::__hash_table_e7d0;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_forward_as_tuple_T_1154_3845f, forward_as_tuple};
use crate::lib::unordered_map::unordered_map_string_41e4;
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;

impl unordered_map_string_41e4 {
    pub unsafe fn __Cr_op_index_string_ref_d34e2(
        this: *mut Self,
        __k: *const basic_string<i8>,
    ) -> *mut ProfileDataFromFileInternal {
        &raw mut (*__hash_table_e7d0::__emplace_unique_4d26(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut __Cr_forward_as_tuple_T_1154_3845f::<*const basic_string<i8>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}
