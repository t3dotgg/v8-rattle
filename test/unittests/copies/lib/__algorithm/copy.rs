//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy::{__Cr___copy_T_T_T_122_8ebf7, __Cr___copy_T_T_T_122_bf46f, __copy_impl};
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_1e6a, __in_out_result_1ea8, __in_out_result_2c3e, __in_out_result_47f3,
    __in_out_result_48cd, __in_out_result_52a0, __in_out_result_710b, __in_out_result_9b43,
    __in_out_result_const_i8_ptr_88eb, __in_out_result_const_u8_ptr_eb6d,
};
use crate::lib::__bit_reference::{
    __bit_iterator, __bit_iterator_vector_bool_0, __bit_reference, __specialized_algorithm___copy_14b5,
};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_DictionaryEntry_string_ptr};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::string::basic_string;
use crate::src::copies::lib::__algorithm::copy::__copy_50e9;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_11ad, __copy_move_unwrap_iters___copy_impl_25dd,
    __copy_move_unwrap_iters___copy_impl_2684, __copy_move_unwrap_iters___copy_impl_4066,
    __copy_move_unwrap_iters___copy_impl_5622, __copy_move_unwrap_iters___copy_impl_930c,
    __copy_move_unwrap_iters___copy_impl_94f9, __copy_move_unwrap_iters___copy_impl_9e70,
    __copy_move_unwrap_iters___copy_impl_a3c9, __copy_move_unwrap_iters___copy_impl_c287,
    __copy_move_unwrap_iters___copy_impl_c6b5, __copy_move_unwrap_iters___copy_impl_e5d8,
    __copy_move_unwrap_iters___copy_impl_e6ca,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::FieldType;
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

impl __copy_impl {
    #[inline]
    pub unsafe fn call_const_bool_ptr_88e2(
        self,
        mut __first: *const bool,
        __last: *const bool,
        mut __result: __bit_iterator_vector_bool_0,
    ) -> __in_out_result<*const bool, __bit_iterator_vector_bool_0> {
        while __first != __last {
            __bit_reference::<vector_bool>::op_assign(&mut __result.__Cr_op_deref_const_6aca9(), *__first);
            __first = __first.add(1);
            __bit_iterator_vector_bool_0::__Cr_op_inc_8690f(&raw mut __result);
        }
        __in_out_result::<*const bool, __bit_iterator_vector_bool_0> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_i8_ptr_f230(
        self,
        mut __first: *const i8,
        __last: *const i8,
        mut __result: *mut u16,
    ) -> __in_out_result<*const i8, *mut u16> {
        while __first != __last {
            *__result = *__first as u16;
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const i8, *mut u16> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5b8b(
        self,
        mut __first: *const CopyableAny,
        __last: *const CopyableAny,
        mut __result: *mut CopyableAny,
    ) -> __in_out_result<*const CopyableAny, *mut CopyableAny> {
        while __first != __last {
            CopyableAny::internal_op_assign_CopyableAny_ref_e5c9b(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const CopyableAny, *mut CopyableAny> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_4731(
        self,
        mut __first: *const DictionaryEntry<basic_string<i8>>,
        __last: *const DictionaryEntry<basic_string<i8>>,
        mut __result: *mut DictionaryEntry<basic_string<i8>>,
    ) -> __in_out_result_1e6a {
        while __first != __last {
            DictionaryEntry::<basic_string<i8>>::internal_op_assign_DictionaryEntry_string_ref_61846(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_1e6a { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_b112(
        self,
        mut __first: *const DictionaryEntry<vector_JsType>,
        __last: *const DictionaryEntry<vector_JsType>,
        mut __result: *mut DictionaryEntry<vector_JsType>,
    ) -> __in_out_result_1ea8 {
        while __first != __last {
            DictionaryEntry::<vector_JsType>::op_assign_DictionaryEntry_vector_u8_ref(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_1ea8 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_61cb(
        self,
        mut __first: *const ASTNode,
        __last: *const ASTNode,
        mut __result: *mut ASTNode,
    ) -> __in_out_result<*const ASTNode, *mut ASTNode> {
        while __first != __last {
            ASTNode::grammar_op_assign_ASTNode_ref_3c489(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const ASTNode, *mut ASTNode> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_u8_ptr_5ca6(
        self,
        mut __first: *const u8,
        __last: *const u8,
        mut __result: back_insert_iterator<vector_JsType>,
    ) -> __in_out_result_const_u8_ptr_eb6d {
        while __first != __last {
            back_insert_iterator::<vector_JsType>::__Cr_op_assign_T_6d237(
                back_insert_iterator::<vector_JsType>::op_deref(&raw mut __result),
                *__first,
            );
            __first = __first.add(1);
        }
        __in_out_result_const_u8_ptr_eb6d { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_1433(
        self,
        mut __first: *const NonTrivial_i32,
        __last: *const NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result<*const NonTrivial_i32, *mut NonTrivial_i32> {
        while __first != __last {
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_f0727(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const NonTrivial_i32, *mut NonTrivial_i32> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_8419(
        self,
        mut __first: *mut NonTrivial_i32,
        __last: *mut NonTrivial_i32,
        mut __result: *mut NonTrivial_i32,
    ) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
        while __first != __last {
            NonTrivial_i32::local_op_assign_NonTrivial_i32_ref_f0727(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_f05a(
        __first: __bit_iterator<vector_bool, true>,
        __last: __bit_iterator<vector_bool, true>,
        __result: __bit_iterator_vector_bool_0,
    ) -> __in_out_result_9b43 {
        __specialized_algorithm___copy_14b5::call(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_const_bool_ptr_b7b7(
    __first: *const bool,
    __last: *const bool,
    __result: __bit_iterator_vector_bool_0,
) -> __in_out_result<*const bool, __bit_iterator_vector_bool_0> {
    __copy_move_unwrap_iters___copy_impl_a3c9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_421e(
    __first: *const i8,
    __last: *const i8,
    __result: back_insert_iterator<basic_string<i8>>,
) -> __in_out_result_const_i8_ptr_88eb {
    __copy_move_unwrap_iters___copy_impl_e5d8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_i8_ptr_7c48(
    __first: *const i8,
    __last: *const i8,
    __result: *mut u16,
) -> __in_out_result<*const i8, *mut u16> {
    __copy_move_unwrap_iters___copy_impl_e6ca(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d04e(
    __first: *const ASTNode,
    __last: *const ASTNode,
    __result: *mut ASTNode,
) -> __in_out_result<*const ASTNode, *mut ASTNode> {
    __copy_move_unwrap_iters___copy_impl_25dd(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_u8_ptr_691d(
    __first: *const u8,
    __last: *const u8,
    __result: back_insert_iterator<vector_JsType>,
) -> __in_out_result_const_u8_ptr_eb6d {
    __copy_move_unwrap_iters___copy_impl_c287(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_78b1(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result<*const NonTrivial_i32, *mut NonTrivial_i32> {
    __copy_move_unwrap_iters___copy_impl_11ad(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d4a6(
    __first: __bit_iterator<vector_bool, true>,
    __last: __bit_iterator<vector_bool, true>,
    __result: __bit_iterator_vector_bool_0,
) -> __in_out_result_9b43 {
    __copy_move_unwrap_iters___copy_impl_930c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e32d(
    __first: __wrap_iter<*const CopyableAny>,
    __last: __wrap_iter<*const CopyableAny>,
    __result: *mut CopyableAny,
) -> __in_out_result_47f3 {
    __copy_move_unwrap_iters___copy_impl_9e70(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_85d3(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last: __wrap_iter_const_DictionaryEntry_string_ptr,
    __result: *mut DictionaryEntry<basic_string<i8>>,
) -> __in_out_result_52a0 {
    __copy_move_unwrap_iters___copy_impl_94f9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_db15(
    __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    __last: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    __result: *mut DictionaryEntry<vector_JsType>,
) -> __in_out_result_2c3e {
    __copy_move_unwrap_iters___copy_impl_4066(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6d41(
    __first: __wrap_iter<*const FieldType>,
    __last: __wrap_iter<*const FieldType>,
    __result: *mut FieldType,
) -> __in_out_result_48cd {
    __copy_move_unwrap_iters___copy_impl_2684(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9855(
    __first: __wrap_iter<*mut NonTrivial_i32>,
    __last: __wrap_iter<*mut NonTrivial_i32>,
    __result: *mut NonTrivial_i32,
) -> __in_out_result_710b {
    __copy_move_unwrap_iters___copy_impl_c6b5(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0e3c(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    __copy_move_unwrap_iters___copy_impl_5622(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_const_i8_ptr_dcd2(
    __first: *const i8,
    __last: *const i8,
    __result: back_insert_iterator<basic_string<i8>>,
) -> back_insert_iterator<basic_string<i8>> {
    __copy_const_i8_ptr_421e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_i8_ptr_u16_ptr(__first: *const i8, __last: *const i8, __result: *mut u16) -> *mut u16 {
    __copy_const_i8_ptr_7c48(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_u8_ptr_8c4c(
    __first: *const u8,
    __last: *const u8,
    __result: back_insert_iterator<vector_JsType>,
) -> back_insert_iterator<vector_JsType> {
    __copy_const_u8_ptr_691d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_aa30(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __copy_78b1(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy___wrap_iter_i32_ptr_i32_ptr(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __result: *mut i32,
) -> *mut i32 {
    __Cr___copy_T_T_T_122_bf46f::<i32>(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_50be(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __result: __wrap_iter<*mut u8>,
) -> __wrap_iter<*mut u8> {
    __copy_50e9(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy___wrap_iter_u8_ptr_u8_ptr(
    __first: __wrap_iter<*mut u8>,
    __last: __wrap_iter<*mut u8>,
    __result: *mut u8,
) -> *mut u8 {
    __Cr___copy_T_T_T_122_8ebf7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_27d7(
    __first: __wrap_iter<*mut NonTrivial_i32>,
    __last: __wrap_iter<*mut NonTrivial_i32>,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __copy_9855(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_1018(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __result: *mut NonTrivial_i32,
) -> *mut NonTrivial_i32 {
    __copy_0e3c(__first, __last, __result).__out_
}
