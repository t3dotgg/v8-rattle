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

use crate::lib::memory::{UniquePtrStringValueTypeString, __construct_at_with_3_args, allocator, allocator_traits};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCounter, TreeNodeCounter, TreeNodeCounterStat, TreeNodePerFamilyRunReports, TreeNodeStringConst,
    TreeStringBasicStringString, __tree_iterator, __tree_node_base, __tree_node_destructor,
};
use crate::lib::utility::pair;
use crate::opaque::__value_type;
use crate::test_::benchmarks::cpp::copies::lib::memory::__construct_at_string;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;
use rt::{Place as _, Ptr, Text as _};

impl TreeNodeStringConst {
    #[inline]
    pub unsafe fn construct_string_2(
        &self,
        __na: allocator<TreeNodeStringConst>,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) {
        *self.p().cast::<__tree_node_base>().m() = __tree_node_base::new();
        allocator_traits::construct_string_ptr_pair_string(__na, self.__get_value(), __args, __args_2);
    }
}

rt::leads!(__tree_iterator<__value_type<i32, PerFamilyRunReports>, Ptr<TreeNodePerFamilyRunReports>> => pair<i32, PerFamilyRunReports>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, CounterStat>, Ptr<TreeNodeCounterStat>> => pair<string, CounterStat>, |this| this.arrow());

rt::leads!(__tree_iterator<__value_type<string, Counter>, Ptr<TreeNodeCounter>> => pair<string, Counter>, |this| this.arrow());

impl TreeCounter {
    #[inline]
    pub unsafe fn __assign_value(__lhs: Ptr<pair<string, Counter>>, __rhs: Ptr<pair<string, Counter>>) {
        // This is technically UB, since the object was constructed as `const`.
        // Clang doesn't optimize on this currently though.
        __lhs.first.assign_str_str_2(__rhs.first.p());
        __lhs.m().second = __rhs.second;
    }
}

impl TreeStringBasicStringString {
    pub unsafe fn __construct_node_string_3(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> UniquePtrStringValueTypeString {
        let na = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h = UniquePtrStringValueTypeString::new(
            allocator_traits::<allocator<TreeNodeStringConst>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_string(h.deref(), *na, __args, __args_2);
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }

    pub unsafe fn __construct_node_string_basic_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> UniquePtrStringValueTypeString {
        let na = self.__node_alloc_mut::<allocator<TreeNodeStringConst>>();
        let mut h = UniquePtrStringValueTypeString::new(
            allocator_traits::<allocator<TreeNodeStringConst>>::allocate(na, 1),
            __tree_node_destructor::new(na, false),
        );
        let _h = rt::guard(h.p());
        __construct_at_with_3_args::<_, _, _, _, allocator<TreeNodeStringConst>, string, string, _>(
            h.deref(),
            *na,
            __args,
            __args_2,
        );
        h.get_deleter().m().__value_constructed = true;
        core::mem::forget(_h);
        h
    }
}
