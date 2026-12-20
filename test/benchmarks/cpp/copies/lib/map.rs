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

use crate::lib::map::{
    MapCounterStat, MapIteratorCounterStat, MapIteratorStringConst, MapPerFamilyRunReports, MapStringBasicStringString,
    UserCounters,
};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeCounter, TreeCounterStat, TreeNodeCounter, TreeNodeCounterStat, TreeNodePerFamilyRunReports,
    TreeNodeStringConst, TreePerFamilyRunReports, TreeStringBasicStringString, __tree_iterator,
};
use crate::lib::tuple::{forward_as_tuple, forward_as_tuple_9, forward_as_tuple_move, tuple_1, tuple_1_2};
use crate::lib::utility::{PIECEWISE_CONSTRUCT_STATIC, pair};
use crate::opaque::__value_type;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;
use crate::third_party::google_benchmark_chrome::src::include::benchmark::reporter::PerFamilyRunReports;
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;

impl MapCounterStat {
    #[inline]
    pub unsafe fn emplace_counter_stat(
        this: *mut Self,
        __args: *const string,
        __args_2: *mut CounterStat,
    ) -> pair<MapIteratorCounterStat, bool> {
        pair::<MapIteratorCounterStat, bool>::from_pair::<
            __tree_iterator<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>,
        >(TreeCounterStat::__emplace_unique_counter_stat(&raw mut (*this).__tree, __args, __args_2))
    }

    pub unsafe fn index_copy_counter_stat(this: *mut Self, __k: *const string) -> *mut CounterStat {
        &raw mut (*__tree_iterator::<__value_type<string, CounterStat>, *mut TreeNodeCounterStat>::arrow(
            &TreeCounterStat::__emplace_unique_string_tuple_counter_stat(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapStringBasicStringString {
    #[inline]
    pub unsafe fn emplace_string(
        this: *mut Self,
        __args: *const string,
        __args_2: *const string,
    ) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair::<
            __tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>,
        >(TreeStringBasicStringString::__emplace_unique_string(&raw mut (*this).__tree, __args, __args_2))
    }

    #[inline]
    pub unsafe fn emplace_string_basic_string(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
    ) -> pair<MapIteratorStringConst, bool> {
        pair::<MapIteratorStringConst, bool>::from_pair::<
            __tree_iterator<__value_type<string, string>, *mut TreeNodeStringConst>,
        >(TreeStringBasicStringString::__emplace_unique_string_basic_string_string_value_type(
            &raw mut (*this).__tree,
            __args,
            __args_2,
        ))
    }
}

impl rt::Destroy for MapPerFamilyRunReports {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapPerFamilyRunReports) {
        MapPerFamilyRunReports::destroy::<TreeNodePerFamilyRunReports, ()>(this)
    }
}

impl rt::Destroy for MapCounterStat {
    #[inline(always)]
    unsafe fn destroy(this: *mut MapCounterStat) { MapCounterStat::destroy_5(this) }
}

impl UserCounters {
    pub unsafe fn index_copy_counter(this: *mut Self, __k: *const string) -> *mut Counter {
        &raw mut (*__tree_iterator::<__value_type<string, Counter>, *mut TreeNodeCounter>::arrow(
            &TreeCounter::__emplace_unique_string_tuple_counter(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_9::<*const string, tuple_1<*const string>>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}

impl MapPerFamilyRunReports {
    pub unsafe fn index_per_family_run_reports(this: *mut Self, __k: *mut i32) -> *mut PerFamilyRunReports {
        &raw mut (*__tree_iterator::<__value_type<i32, PerFamilyRunReports>, *mut TreeNodePerFamilyRunReports>::arrow(
            &TreePerFamilyRunReports::__emplace_unique_i32_move_per_family_run_reports(
                &raw mut (*this).__tree,
                PIECEWISE_CONSTRUCT_STATIC.p(),
                &mut forward_as_tuple_move::<*mut i32, tuple_1_2<*mut i32>, i32>(__k),
                &mut forward_as_tuple(),
            )
            .first,
        ))
        .second
    }
}
