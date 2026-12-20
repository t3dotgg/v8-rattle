//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::include::v8_persistent_handle::Global;
use crate::include::v8_template::ObjectTemplate;
use crate::lib::string::string;
use crate::lib::tree::TreeIteratorObjectTemplate;
use crate::lib::tuple::{get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    PairI32ValueTypePerFamilyRunReports, PairStringValueTypeCounter, PairStringValueTypeCounterStat,
    PairStringValueTypeStringBasicString, __priority_tag_1, pair, piecewise_construct_t,
};
use crate::test_::benchmarks::cpp::bindings::WrapperTypeInfo;
use crate::third_party::google_benchmark_chrome::src::src::statistics::CounterStat;

impl rt::Destroy for pair<string, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, f64>) { pair::destroy_2(this) }
}

impl rt::Destroy for pair<string, isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, isize>) { pair::destroy_2(this) }
}

pub unsafe fn __try_key_extraction_impl_object_template(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const *mut WrapperTypeInfo,
        *mut *mut WrapperTypeInfo,
        *mut Global<ObjectTemplate>,
    ) -> pair<TreeIteratorObjectTemplate, bool>
    + Copy,
    p3: impl Fn(*mut *mut WrapperTypeInfo, *mut Global<ObjectTemplate>) -> pair<TreeIteratorObjectTemplate, bool> + Copy,
    __arg1: *mut *mut WrapperTypeInfo,
    __arg2: *mut Global<ObjectTemplate>,
) -> pair<TreeIteratorObjectTemplate, bool> {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_counter_stat(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string, *mut CounterStat) -> PairStringValueTypeCounterStat + Copy,
    p3: impl Fn(*const string, *mut CounterStat) -> PairStringValueTypeCounterStat + Copy,
    __arg1: *const string,
    __arg2: *mut CounterStat,
) -> PairStringValueTypeCounterStat {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *const string, *const string) -> PairStringValueTypeStringBasicString + Copy,
    p3: impl Fn(*const string, *const string) -> PairStringValueTypeStringBasicString + Copy,
    __arg1: *const string,
    __arg2: *const string,
) -> PairStringValueTypeStringBasicString {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_string_basic_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(*const string, *mut string, *mut string) -> PairStringValueTypeStringBasicString + Copy,
    p3: impl Fn(*mut string, *mut string) -> PairStringValueTypeStringBasicString + Copy,
    __arg1: *mut string,
    __arg2: *mut string,
) -> PairStringValueTypeStringBasicString {
    __with_key(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_i32(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypePerFamilyRunReports
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1_2<*mut i32>, *mut tuple_0) -> PairI32ValueTypePerFamilyRunReports
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1_2<*mut i32>,
    __tuple2: *mut tuple_0,
) -> PairI32ValueTypePerFamilyRunReports {
    __with_key(get_mut_tuple_ref_3(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCounterStat
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCounterStat
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeCounterStat {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_string_2(
    p1: __priority_tag_1,
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCounter
    + Copy,
    p3: impl Fn(*const piecewise_construct_t, *mut tuple_1<*const string>, *mut tuple_0) -> PairStringValueTypeCounter
    + Copy,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeCounter {
    __with_key(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}
