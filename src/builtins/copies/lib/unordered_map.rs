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

use crate::lib::hash_table::HashTableProfileDataFromFileInternal;
use crate::lib::string::string;
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_with_arg, tuple_1};
use crate::lib::unordered_map::UnorderedMapProfileDataFromFileInternal;
use crate::lib::utility::PIECEWISE_CONSTRUCT_STATIC;
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;

impl UnorderedMapProfileDataFromFileInternal {
    pub unsafe fn index_copy_profile_data_from_file_internal(
        this: *mut Self,
        __k: *const string,
    ) -> *mut ProfileDataFromFileInternal {
        &raw mut (*HashTableProfileDataFromFileInternal::__emplace_unique_string_tuple(
            &raw mut (*this).__table,
            PIECEWISE_CONSTRUCT_STATIC.p(),
            &mut forward_as_tuple_with_arg::<_, tuple_1<*const string>>(__k),
            &mut forward_as_tuple(),
        )
        .first
        .arrow())
        .second
    }
}
