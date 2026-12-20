//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::include::v8_context::Context;
use crate::include::v8_persistent_handle::Global;
use crate::lib::__algorithm::in_out_result::{__in_out_result_5461, __in_out_result_a81d, __in_out_result_dfa4};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_4b333,
    __Cr___unwrap_iter_T_62_5a597,
};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_1c8f7, __Cr___rewrap_range_T_T_46_4586f, __Cr___unwrap_range_T_T_35_4158b,
    __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__hash_table::__hash_const_iterator___hash_node_string_void_ptr_ptr;
use crate::lib::__iterator::insert_iterator::{insert_iterator, insert_iterator_vector_string};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::string;
use crate::lib::unordered_set::unordered_set_string;

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4516(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __out_first: insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>,
) -> __in_out_result_dfa4 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut string>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_string_ptr_f2f7(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<
            insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>,
        >(__out_first),
    );
    __in_out_result_dfa4 {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<string>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<
            insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>,
        >(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3200(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __out_first: insert_iterator_vector_string,
) -> __in_out_result_a81d {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut string>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_string_ptr_8c62(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<insert_iterator_vector_string>(__out_first),
    );
    __in_out_result_a81d {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<string>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<insert_iterator_vector_string>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_fc24(
    __first: *mut Global<Context>,
    __last: *mut Global<Context>,
    __out_first: *mut Global<Context>,
) -> __in_out_result_5461 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut Global<Context>>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_9ace(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Global<Context>>(__out_first),
    );
    __in_out_result_5461 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<Global<Context>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Global<Context>>(__out_first, result.__out_),
    }
}
