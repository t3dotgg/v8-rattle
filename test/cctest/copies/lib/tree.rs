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

use crate::lib::memory::{allocator, allocator_traits, unique_ptr_2};
use crate::lib::tree::{TreeCodeEventEntry, TreeNodeCodeEventEntry, __tree_node_base, __tree_node_destructor};
use crate::lib::utility::pair;
use crate::test_::cctest::copies::lib::memory::__construct_at_void_value_type;
use crate::test_::cctest::test_sampler_api::CodeEventEntry;
use rt::{Place as _, Ptr, Text as _};

impl TreeNodeCodeEventEntry {
    #[inline]
    pub unsafe fn construct_void(&self, __na: allocator<Self>, __args: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::<allocator<Self>>::construct_void(__na, self.__get_value(), __args);
    }
}

impl TreeCodeEventEntry {
    pub unsafe fn __construct_node_void(
        &self,
        __args: Ptr<pair<Ptr<rt::c_void>, CodeEventEntry>>,
    ) -> unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>> {
        let na = self.__node_alloc_mut::<allocator<TreeNodeCodeEventEntry>>();
        let mut h = <unique_ptr_2<TreeNodeCodeEventEntry, __tree_node_destructor<allocator<TreeNodeCodeEventEntry>>>>::with_ptr_move(allocator_traits::<allocator<TreeNodeCodeEventEntry>>::allocate(na, 1), __tree_node_destructor::new(na, false));
        let _h = rt::guard(h.p());
        __construct_at_void_value_type(h.deref(), *na, __args);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
