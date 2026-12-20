//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{__in_out_result, __in_out_result_e94b};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_4b333,
    __Cr___unwrap_iter_T_62_5a597,
};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_1c8f7, __Cr___rewrap_range_T_T_46_4586f, __Cr___unwrap_range_T_T_35_4158b,
    __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::ostream_iterator::ostream_iterator_string;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::unique_ptr::unique_ptr_SerializationData;
use crate::lib::string::basic_string;
use crate::lib::tuple::tuple_Global_Promise_67ea;

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c0b1(
    __first: __wrap_iter<*mut basic_string<i8>>,
    __last: __wrap_iter<*mut basic_string<i8>>,
    __out_first: ostream_iterator_string,
) -> __in_out_result_e94b {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut basic_string<i8>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_string_ptr_199e(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<ostream_iterator_string>(__out_first),
    );
    __in_out_result_e94b {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<basic_string<i8>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<ostream_iterator_string>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_ccfb(
    __first: *mut tuple_Global_Promise_67ea,
    __last: *mut tuple_Global_Promise_67ea,
    __out_first: *mut tuple_Global_Promise_67ea,
) -> __in_out_result<*mut tuple_Global_Promise_67ea, *mut tuple_Global_Promise_67ea> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut tuple_Global_Promise_67ea>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_703b(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut tuple_Global_Promise_67ea>(__out_first),
    );
    __in_out_result::<*mut tuple_Global_Promise_67ea, *mut tuple_Global_Promise_67ea> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<tuple_Global_Promise_67ea>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<tuple_Global_Promise_67ea>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c884(
    __first: *mut unique_ptr_SerializationData,
    __last: *mut unique_ptr_SerializationData,
    __out_first: *mut unique_ptr_SerializationData,
) -> __in_out_result<*mut unique_ptr_SerializationData, *mut unique_ptr_SerializationData> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut unique_ptr_SerializationData>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ba05(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut unique_ptr_SerializationData>(__out_first),
    );
    __in_out_result::<*mut unique_ptr_SerializationData, *mut unique_ptr_SerializationData> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<unique_ptr_SerializationData>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<unique_ptr_SerializationData>(__out_first, result.__out_),
    }
}
