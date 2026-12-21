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

use crate::lib::hash_table::{HashNodeTestSuite, __hash_iterator};
use crate::lib::string::string;
use crate::lib::unordered_map::{UnorderedMapTestSuite, __hash_map_iterator};
use crate::lib::utility::pair;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestSuite;
use rt::{Place as _, Ptr, Text as _};

impl UnorderedMapTestSuite {
    #[inline]
    pub unsafe fn emplace_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<Ptr<TestSuite>>,
    ) -> pair<__hash_map_iterator<__hash_iterator<Ptr<HashNodeTestSuite>>>, bool> {
        pair::<__hash_map_iterator<__hash_iterator<Ptr<HashNodeTestSuite>>>, bool>::from_pair(
            self.__table.__emplace_unique_test_suite(__args, __args_2),
        )
    }
}
