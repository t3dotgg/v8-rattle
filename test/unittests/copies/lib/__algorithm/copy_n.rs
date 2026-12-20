//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_2c3e, __in_out_result_47f3, __in_out_result_48cd, __in_out_result_52a0,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_DictionaryEntry_string_ptr};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::string::basic_string;
use crate::test_::unittests::copies::lib::__algorithm::copy::{
    __copy_6d41, __copy_85d3, __copy_d04e, __copy_db15, __copy_e32d,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::FieldType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[inline]
pub unsafe fn __copy_n_93af(
    __first: *const ASTNode,
    __n: isize,
    __result: *mut ASTNode,
) -> __in_out_result<*const ASTNode, *mut ASTNode> {
    if __n <= 0 {
        return __in_out_result::<*const ASTNode, *mut ASTNode> { __in_: __first, __out_: __result };
    }
    __copy_d04e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_cd0a(
    __first: __wrap_iter<*const CopyableAny>,
    __n: isize,
    __result: *mut CopyableAny,
) -> __in_out_result_47f3 {
    if __n <= 0 {
        return __in_out_result_47f3 { __in_: __first, __out_: __result };
    }
    __copy_e32d(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_47c3(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __n: isize,
    __result: *mut DictionaryEntry<basic_string<i8>>,
) -> __in_out_result_52a0 {
    if __n <= 0 {
        return __in_out_result_52a0 { __in_: __first, __out_: __result };
    }
    __copy_85d3(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_7b1a(
    __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    __n: isize,
    __result: *mut DictionaryEntry<vector_JsType>,
) -> __in_out_result_2c3e {
    if __n <= 0 {
        return __in_out_result_2c3e { __in_: __first, __out_: __result };
    }
    __copy_db15(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_def5(
    __first: __wrap_iter<*const FieldType>,
    __n: isize,
    __result: *mut FieldType,
) -> __in_out_result_48cd {
    if __n <= 0 {
        return __in_out_result_48cd { __in_: __first, __out_: __result };
    }
    __copy_6d41(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}
