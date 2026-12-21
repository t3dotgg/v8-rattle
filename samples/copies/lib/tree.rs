// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__tree

use crate::lib::memory::{UniquePtrStringValueTypeString, __construct_at_tuple_string_tuple_2, allocator, allocator_traits};
use crate::lib::string::string;
use crate::lib::tree::{TreeNodeStringConst, TreeStringBasicStringString, __tree_node_destructor};
use crate::lib::tuple::{tuple_0, tuple_1};
use crate::lib::utility::piecewise_construct_t;
use rt::{Place as _, Ptr, Text as _};

impl TreeStringBasicStringString {
    pub unsafe fn __construct_node_string_tuple_string_2(
        &self,
        __args: Ptr<piecewise_construct_t>,
        __args_2: Ptr<tuple_1<Ptr<string>>>,
        __args_3: Ptr<tuple_0>,
    ) -> UniquePtrStringValueTypeString {
        let na = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h = UniquePtrStringValueTypeString::new(
            allocator_traits::<allocator<TreeNodeStringConst>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_tuple_string_tuple_2(h.deref(), *na, *__args, *__args_2, *__args_3);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
