//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::experimental::fuzztests::modules_fuzztest::SourceModuleSpec;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_2c3e, __in_out_result_47f3, __in_out_result_48cd, __in_out_result_52a0,
    __in_out_result_710b, __in_out_result_9b43, __in_out_result_bd83, __in_out_result_const_i8_ptr_88eb,
    __in_out_result_const_u8_ptr_eb6d,
};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___rewrap_iter_T_T_75_2e6a1, __Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_4b333,
    __Cr___unwrap_iter_T_62_5a597,
};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___rewrap_range_T_T_46_1c8f7, __Cr___rewrap_range_T_T_46_45445, __Cr___rewrap_range_T_T_46_4586f,
    __Cr___rewrap_range_T_T_46_6ca5d, __Cr___rewrap_range_T_T_46_974fb, __Cr___unwrap_range_T_T_35_4158b,
    __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__bit_reference::{__bit_iterator, __bit_iterator_vector_bool_0};
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__wrap_iter, __wrap_iter_const_DictionaryEntry_string_ptr};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::json::value::Value;
use crate::lib::string::basic_string;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, Module, RecursionGroup, SubType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::DictionaryEntry;

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a3c9(
    __first: *const bool,
    __last: *const bool,
    __out_first: __bit_iterator_vector_bool_0,
) -> __in_out_result<*const bool, __bit_iterator_vector_bool_0> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const bool>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_const_bool_ptr_88e2(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__bit_iterator_vector_bool_0>(__out_first),
    );
    __in_out_result::<*const bool, __bit_iterator_vector_bool_0> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<bool>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__bit_iterator_vector_bool_0>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e5d8(
    __first: *const i8,
    __last: *const i8,
    __out_first: back_insert_iterator<basic_string<i8>>,
) -> __in_out_result_const_i8_ptr_88eb {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const i8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_const_i8_ptr_a69a(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<back_insert_iterator<basic_string<i8>>>(__out_first),
    );
    __in_out_result_const_i8_ptr_88eb {
        __in_: __Cr___rewrap_range_T_T_46_45445::<i8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<back_insert_iterator<basic_string<i8>>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e6ca(
    __first: *const i8,
    __last: *const i8,
    __out_first: *mut u16,
) -> __in_out_result<*const i8, *mut u16> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const i8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_const_i8_ptr_f230(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut u16>(__out_first),
    );
    __in_out_result::<*const i8, *mut u16> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<i8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<u16>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_25dd(
    __first: *const ASTNode,
    __last: *const ASTNode,
    __out_first: *mut ASTNode,
) -> __in_out_result<*const ASTNode, *mut ASTNode> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const ASTNode>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_61cb(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut ASTNode>(__out_first),
    );
    __in_out_result::<*const ASTNode, *mut ASTNode> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<ASTNode>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<ASTNode>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c287(
    __first: *const u8,
    __last: *const u8,
    __out_first: back_insert_iterator<vector_JsType>,
) -> __in_out_result_const_u8_ptr_eb6d {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const u8>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_const_u8_ptr_5ca6(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<back_insert_iterator<vector_JsType>>(__out_first),
    );
    __in_out_result_const_u8_ptr_eb6d {
        __in_: __Cr___rewrap_range_T_T_46_45445::<u8>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<back_insert_iterator<vector_JsType>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_11ad(
    __first: *const NonTrivial_i32,
    __last: *const NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result<*const NonTrivial_i32, *mut NonTrivial_i32> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*const NonTrivial_i32>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_1433(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut NonTrivial_i32>(__out_first),
    );
    __in_out_result::<*const NonTrivial_i32, *mut NonTrivial_i32> {
        __in_: __Cr___rewrap_range_T_T_46_45445::<NonTrivial_i32>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<NonTrivial_i32>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_930c(
    __first: __bit_iterator<vector_bool, true>,
    __last: __bit_iterator<vector_bool, true>,
    __out_first: __bit_iterator_vector_bool_0,
) -> __in_out_result_9b43 {
    let range = __Cr___unwrap_range_T_T_35_8a49b::<__bit_iterator<vector_bool, true>>(__first, __last);
    let result = __copy_impl::call_f05a(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_4b333::<__bit_iterator_vector_bool_0>(__out_first),
    );
    __in_out_result_9b43 {
        __in_: __Cr___rewrap_range_T_T_46_974fb::<__bit_iterator<vector_bool, true>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_2e6a1::<__bit_iterator_vector_bool_0>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9e70(
    __first: __wrap_iter<*const CopyableAny>,
    __last: __wrap_iter<*const CopyableAny>,
    __out_first: *mut CopyableAny,
) -> __in_out_result_47f3 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const CopyableAny>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_5b8b(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut CopyableAny>(__out_first),
    );
    __in_out_result_47f3 {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<CopyableAny>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<CopyableAny>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_94f9(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __last: __wrap_iter_const_DictionaryEntry_string_ptr,
    __out_first: *mut DictionaryEntry<basic_string<i8>>,
) -> __in_out_result_52a0 {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const DictionaryEntry<basic_string<i8>>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_4731(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<basic_string<i8>>>(__out_first),
    );
    __in_out_result_52a0 {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<DictionaryEntry<basic_string<i8>>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<basic_string<i8>>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_4066(
    __first: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    __last: __wrap_iter<*const DictionaryEntry<vector_JsType>>,
    __out_first: *mut DictionaryEntry<vector_JsType>,
) -> __in_out_result_2c3e {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const DictionaryEntry<vector_JsType>>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_b112(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<vector_JsType>>(__out_first),
    );
    __in_out_result_2c3e {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<DictionaryEntry<vector_JsType>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<vector_JsType>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2684(
    __first: __wrap_iter<*const FieldType>,
    __last: __wrap_iter<*const FieldType>,
    __out_first: *mut FieldType,
) -> __in_out_result_48cd {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*const FieldType>(__first, __last);
    let result = rt::zeroed!(__copy_impl).__Cr_call_T_T_T_const_115_8b465::<FieldType, 29>(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut FieldType>(__out_first),
    );
    __in_out_result_48cd {
        __in_: __Cr___rewrap_range_T_T_46_6ca5d::<FieldType>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<FieldType>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c6b5(
    __first: __wrap_iter<*mut NonTrivial_i32>,
    __last: __wrap_iter<*mut NonTrivial_i32>,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result_710b {
    let range = __Cr___unwrap_range_T_T_35_4158b::<*mut NonTrivial_i32>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_8419(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut NonTrivial_i32>(__out_first),
    );
    __in_out_result_710b {
        __in_: __Cr___rewrap_range_T_T_46_4586f::<NonTrivial_i32>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<NonTrivial_i32>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5622(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut NonTrivial_i32>(__first, __last);
    let result = rt::zeroed!(__copy_impl).call_8419(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut NonTrivial_i32>(__out_first),
    );
    __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<NonTrivial_i32>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<NonTrivial_i32>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e4b8(
    __first: *mut Value,
    __last: *mut Value,
    __out_first: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut Value>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_Value_ptr_Value_ptr_Value_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Value>(__out_first),
    );
    __in_out_result::<*mut Value, *mut Value> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<Value>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Value>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a7bb(
    __first: *mut CopyableAny,
    __last: *mut CopyableAny,
    __out_first: *mut CopyableAny,
) -> __in_out_result<*mut CopyableAny, *mut CopyableAny> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut CopyableAny>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_CopyableAny_ptr_82e8(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut CopyableAny>(__out_first),
    );
    __in_out_result::<*mut CopyableAny, *mut CopyableAny> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<CopyableAny>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<CopyableAny>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5b69(
    __first: *mut DictionaryEntry<basic_string<i8>>,
    __last: *mut DictionaryEntry<basic_string<i8>>,
    __out_first: *mut DictionaryEntry<basic_string<i8>>,
) -> __in_out_result_bd83 {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut DictionaryEntry<basic_string<i8>>>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_ef37(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut DictionaryEntry<basic_string<i8>>>(__out_first),
    );
    __in_out_result_bd83 {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<DictionaryEntry<basic_string<i8>>>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<DictionaryEntry<basic_string<i8>>>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8997(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __out_first: *mut SourceModuleSpec,
) -> __in_out_result<*mut SourceModuleSpec, *mut SourceModuleSpec> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut SourceModuleSpec>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_a051(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut SourceModuleSpec>(__out_first),
    );
    __in_out_result::<*mut SourceModuleSpec, *mut SourceModuleSpec> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<SourceModuleSpec>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<SourceModuleSpec>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8df9(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut NonTrivial_i32>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_ed0f(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut NonTrivial_i32>(__out_first),
    );
    __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<NonTrivial_i32>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<NonTrivial_i32>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5267(
    __first: *mut Module,
    __last: *mut Module,
    __out_first: *mut Module,
) -> __in_out_result<*mut Module, *mut Module> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut Module>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_Module_ptr_Module_ptr_Module_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Module>(__out_first),
    );
    __in_out_result::<*mut Module, *mut Module> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<Module>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Module>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2ac9(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __out_first: *mut RecursionGroup,
) -> __in_out_result<*mut RecursionGroup, *mut RecursionGroup> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut RecursionGroup>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_2611(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut RecursionGroup>(__out_first),
    );
    __in_out_result::<*mut RecursionGroup, *mut RecursionGroup> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<RecursionGroup>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<RecursionGroup>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f0ad(
    __first: *mut SubType,
    __last: *mut SubType,
    __out_first: *mut SubType,
) -> __in_out_result<*mut SubType, *mut SubType> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut SubType>(__first, __last);
    let result = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_SubType_ptr_bcf1(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut SubType>(__out_first),
    );
    __in_out_result::<*mut SubType, *mut SubType> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<SubType>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<SubType>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cc0d(
    __first: *mut Value,
    __last: *mut Value,
    __out_first: *mut Value,
) -> __in_out_result<*mut Value, *mut Value> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut Value>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Value_ptr_Value_ptr_Value_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Value>(__out_first),
    );
    __in_out_result::<*mut Value, *mut Value> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<Value>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Value>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_030b(
    __first: *mut ASTNode,
    __last: *mut ASTNode,
    __out_first: *mut ASTNode,
) -> __in_out_result<*mut ASTNode, *mut ASTNode> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut ASTNode>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_ASTNode_ptr_2f02(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut ASTNode>(__out_first),
    );
    __in_out_result::<*mut ASTNode, *mut ASTNode> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<ASTNode>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<ASTNode>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b16a(
    __first: *mut SourceModuleSpec,
    __last: *mut SourceModuleSpec,
    __out_first: *mut SourceModuleSpec,
) -> __in_out_result<*mut SourceModuleSpec, *mut SourceModuleSpec> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut SourceModuleSpec>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_d062(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut SourceModuleSpec>(__out_first),
    );
    __in_out_result::<*mut SourceModuleSpec, *mut SourceModuleSpec> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<SourceModuleSpec>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<SourceModuleSpec>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8609(
    __first: *mut NonTrivial_i32,
    __last: *mut NonTrivial_i32,
    __out_first: *mut NonTrivial_i32,
) -> __in_out_result<*mut NonTrivial_i32, *mut NonTrivial_i32> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut NonTrivial_i32>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_f8d6(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut NonTrivial_i32>(__out_first),
    );
    __in_out_result::<*mut NonTrivial_i32, *mut NonTrivial_i32> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<NonTrivial_i32>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<NonTrivial_i32>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b9c8(
    __first: *mut Module,
    __last: *mut Module,
    __out_first: *mut Module,
) -> __in_out_result<*mut Module, *mut Module> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut Module>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Module_ptr_Module_ptr_Module_ptr(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Module>(__out_first),
    );
    __in_out_result::<*mut Module, *mut Module> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<Module>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<Module>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_cc66(
    __first: *mut RecursionGroup,
    __last: *mut RecursionGroup,
    __out_first: *mut RecursionGroup,
) -> __in_out_result<*mut RecursionGroup, *mut RecursionGroup> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut RecursionGroup>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_e3dd(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut RecursionGroup>(__out_first),
    );
    __in_out_result::<*mut RecursionGroup, *mut RecursionGroup> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<RecursionGroup>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<RecursionGroup>(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_32a2(
    __first: *mut SubType,
    __last: *mut SubType,
    __out_first: *mut SubType,
) -> __in_out_result<*mut SubType, *mut SubType> {
    let range = __Cr___unwrap_range_T_T_35_8c377::<*mut SubType>(__first, __last);
    let result = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SubType_ptr_2188(
        range.first,
        range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut SubType>(__out_first),
    );
    __in_out_result::<*mut SubType, *mut SubType> {
        __in_: __Cr___rewrap_range_T_T_46_1c8f7::<SubType>(__first, result.__in_),
        __out_: __Cr___rewrap_iter_T_T_75_3dc93::<SubType>(__out_first, result.__out_),
    }
}
