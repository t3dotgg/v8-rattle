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
    unsafe fn destroy(this: *mut pair<string, f64>) { pair::<string, f64>::destroy_2(this) }
}

impl rt::Destroy for pair<string, isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, isize>) { pair::<string, isize>::destroy_2(this) }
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
    __with_key(get_mut_tuple_ref_3::<i32>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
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
    __with_key(get_mut_tuple_ref_2::<string>(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_object_template(
    __with_key: impl Fn(
        *const *mut WrapperTypeInfo,
        *mut *mut WrapperTypeInfo,
        *mut Global<ObjectTemplate>,
    ) -> pair<TreeIteratorObjectTemplate, bool>
    + Copy,
    __without_key: impl Fn(*mut *mut WrapperTypeInfo, *mut Global<ObjectTemplate>) -> pair<TreeIteratorObjectTemplate, bool>
    + Copy,
    __args: *mut *mut WrapperTypeInfo,
    __args_2: *mut Global<ObjectTemplate>,
) -> pair<TreeIteratorObjectTemplate, bool> {
    __try_key_extraction_impl_object_template(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}

pub unsafe fn __try_key_extraction_i32(
    __with_key: impl Fn(
        *const i32,
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypePerFamilyRunReports
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1_2<*mut i32>,
        *mut tuple_0,
    ) -> PairI32ValueTypePerFamilyRunReports
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1_2<*mut i32>,
    __args_3: *mut tuple_0,
) -> PairI32ValueTypePerFamilyRunReports {
    __try_key_extraction_impl_piecewise_construct_t_i32(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_tuple(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCounter
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCounter
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeCounter {
    __try_key_extraction_impl_piecewise_construct_t_string_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_tuple_2(
    __with_key: impl Fn(
        *const string,
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCounterStat
    + Copy,
    __without_key: impl Fn(
        *const piecewise_construct_t,
        *mut tuple_1<*const string>,
        *mut tuple_0,
    ) -> PairStringValueTypeCounterStat
    + Copy,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeCounterStat {
    __try_key_extraction_impl_piecewise_construct_t_string(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_counter_stat(
    __with_key: impl Fn(*const string, *const string, *mut CounterStat) -> PairStringValueTypeCounterStat + Copy,
    __without_key: impl Fn(*const string, *mut CounterStat) -> PairStringValueTypeCounterStat + Copy,
    __args: *const string,
    __args_2: *mut CounterStat,
) -> PairStringValueTypeCounterStat {
    __try_key_extraction_impl_counter_stat(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_string(
    __with_key: impl Fn(*const string, *const string, *const string) -> PairStringValueTypeStringBasicString + Copy,
    __without_key: impl Fn(*const string, *const string) -> PairStringValueTypeStringBasicString + Copy,
    __args: *const string,
    __args_2: *const string,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_string_basic_string(
    __with_key: impl Fn(*const string, *mut string, *mut string) -> PairStringValueTypeStringBasicString + Copy,
    __without_key: impl Fn(*mut string, *mut string) -> PairStringValueTypeStringBasicString + Copy,
    __args: *mut string,
    __args_2: *mut string,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_string_basic_string(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
    )
}
