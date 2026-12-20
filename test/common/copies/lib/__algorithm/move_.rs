//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::include::v8_context::Context;
use crate::include::v8_persistent_handle::Global;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_5461, __in_out_result_a81d, __in_out_result_dfa4, __in_out_result_string_ptr_0f4e,
};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__hash_table::__hash_const_iterator___hash_node_string_void_ptr_ptr;
use crate::lib::__iterator::insert_iterator::{insert_iterator, insert_iterator_vector_string};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::string;
use crate::lib::unordered_set::unordered_set_string;
use crate::test_::common::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_3200, __copy_move_unwrap_iters_4516, __copy_move_unwrap_iters_fc24,
};

impl __move_impl__ClassicAlgPolicy {
    #[inline]
    pub unsafe fn call_string_ptr_f2f7(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>,
    ) -> __in_out_result_string_ptr_0f4e {
        while __first != __last {
            insert_iterator::<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>::__Cr_op_assign_string_ref_f2372(insert_iterator::<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>::op_deref(&raw mut __result), _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<string>(__first));
            __first = __first.add(1);
        }
        __in_out_result_string_ptr_0f4e { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr_8c62(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: insert_iterator_vector_string,
    ) -> __in_out_result<*mut string, insert_iterator_vector_string> {
        while __first != __last {
            insert_iterator_vector_string::__Cr_op_assign_string_ref_3f12e(
                insert_iterator_vector_string::op_deref(&raw mut __result),
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<string>(__first),
            );
            __first = __first.add(1);
        }
        __in_out_result::<*mut string, insert_iterator_vector_string> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_9ace(
        self,
        mut __first: *mut Global<Context>,
        __last: *mut Global<Context>,
        mut __result: *mut Global<Context>,
    ) -> __in_out_result_5461 {
        while __first != __last {
            Global::<Context>::op_assign(
                __result,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Global<Context>>(__first),
            );
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_5461 { __in_: __first, __out_: __result }
    }
}

#[inline]
pub unsafe fn __move_40d9(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __result: insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>,
) -> __in_out_result_dfa4 {
    __copy_move_unwrap_iters_4516(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_8f41(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __result: insert_iterator_vector_string,
) -> __in_out_result_a81d {
    __copy_move_unwrap_iters_3200(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d514(
    __first: *mut Global<Context>,
    __last: *mut Global<Context>,
    __result: *mut Global<Context>,
) -> __in_out_result_5461 {
    __copy_move_unwrap_iters_fc24(__first, __last, __result)
}

#[inline]
pub unsafe fn move__1974(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __result: insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr>,
) -> insert_iterator<unordered_set_string, __hash_const_iterator___hash_node_string_void_ptr_ptr> {
    __move_40d9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__4951(
    __first: __wrap_iter<*mut string>,
    __last: __wrap_iter<*mut string>,
    __result: insert_iterator_vector_string,
) -> insert_iterator_vector_string {
    __move_8f41(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn move__a37a(
    __first: *mut Global<Context>,
    __last: *mut Global<Context>,
    __result: *mut Global<Context>,
) -> *mut Global<Context> {
    __move_d514(__first, __last, __result).__out_
}
