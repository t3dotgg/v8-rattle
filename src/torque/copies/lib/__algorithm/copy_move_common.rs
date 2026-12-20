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
use crate::lib::__algorithm::in_out_result::{
    __in_out_result_const_string_ptr_string_ptr, __in_out_result_string_ptr_ptr_string_ptr_ptr,
    __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::src::torque::ast::{
    ClassFieldExpression, ConditionalAnnotation, Declaration, Expression, GenericParameter, Identifier, Statement,
    TypeExpression,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0052, __in_out_result_07df, __in_out_result_0b41, __in_out_result_1368, __in_out_result_1878,
    __in_out_result_269e, __in_out_result_2bd6, __in_out_result_36e7, __in_out_result_39a3, __in_out_result_3c2d,
    __in_out_result_3e94, __in_out_result_43e5, __in_out_result_49e8, __in_out_result_4f6a, __in_out_result_5d65,
    __in_out_result_6296, __in_out_result_72b7, __in_out_result_738f, __in_out_result_7536, __in_out_result_881e,
    __in_out_result_97f6, __in_out_result_9bb8, __in_out_result_Block_ptr_ptr_Block_ptr_ptr,
    __in_out_result_Field_ptr_Field_ptr, __in_out_result_Instruction_ptr_Instruction_ptr,
    __in_out_result_TypeChecker_ptr_TypeChecker_ptr, __in_out_result_Type_ptr_ptr_Type_ptr_ptr,
    __in_out_result_VisitResult_ptr_VisitResult_ptr, __in_out_result_ae76, __in_out_result_b3b0, __in_out_result_b4e3,
    __in_out_result_const_Field_ptr_Field_ptr, __in_out_result_const_SourceId_ptr_SourceId_ptr,
    __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr, __in_out_result_ed49, __in_out_result_f133, __in_out_result_ff85,
};
use crate::src::torque::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_0dca, __rewrap_iter_141f, __rewrap_iter_3976, __rewrap_iter_3f03, __rewrap_iter_4007,
    __rewrap_iter_51a6, __rewrap_iter_59bd, __rewrap_iter_78a2, __rewrap_iter_9859, __rewrap_iter_Block_ptr_ptr_f1a4,
    __rewrap_iter_Field_ptr_1311, __rewrap_iter_Instruction_ptr_91d3, __rewrap_iter_SourceId_ptr_db97,
    __rewrap_iter_Symbol_ptr_ptr_19ac, __rewrap_iter_TypeChecker_ptr_79cc, __rewrap_iter_Type_ptr_ptr_4b5a,
    __rewrap_iter_VisitResult_ptr_5113, __rewrap_iter_a3d1, __rewrap_iter_b4d3, __rewrap_iter_c71b, __rewrap_iter_cbd2,
    __rewrap_iter_cfcd, __rewrap_iter_d52a, __rewrap_iter_string_ptr_e357, __rewrap_iter_string_ptr_ptr_3d28,
    __unwrap_iter_0684, __unwrap_iter_39b1, __unwrap_iter_4cc3, __unwrap_iter_5050, __unwrap_iter_565a,
    __unwrap_iter_5a94, __unwrap_iter_6ecf, __unwrap_iter_7c48, __unwrap_iter_816f, __unwrap_iter_9f41,
    __unwrap_iter_Block_ptr_ptr_26c3, __unwrap_iter_Field_ptr_44fe, __unwrap_iter_Instruction_ptr_c4c1,
    __unwrap_iter_SourceId_ptr_b31f, __unwrap_iter_Symbol_ptr_ptr_4467, __unwrap_iter_TypeChecker_ptr_e456,
    __unwrap_iter_Type_ptr_ptr_396e, __unwrap_iter_VisitResult_ptr_108b, __unwrap_iter_adcb, __unwrap_iter_dae5,
    __unwrap_iter_e61f, __unwrap_iter_eac9, __unwrap_iter_f1db, __unwrap_iter_string_ptr_8fdb,
    __unwrap_iter_string_ptr_ptr_9ad2,
};
use crate::src::torque::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_14e0, __rewrap_range_1eb9, __rewrap_range_1f88, __rewrap_range_2990, __rewrap_range_2f2d,
    __rewrap_range_36f1, __rewrap_range_393d, __rewrap_range_3a2b, __rewrap_range_4790, __rewrap_range_610b,
    __rewrap_range_66bd, __rewrap_range_6d12, __rewrap_range_6e84, __rewrap_range_8419, __rewrap_range_88c9,
    __rewrap_range_929c, __rewrap_range_9c8f, __rewrap_range_9cb1, __rewrap_range_9d96,
    __rewrap_range_Block_ptr_ptr_a4e4, __rewrap_range_Field_ptr_Field_ptr_Field_ptr,
    __rewrap_range_Instruction_ptr_c500, __rewrap_range_TypeChecker_ptr_51fe, __rewrap_range_Type_ptr_ptr_6746,
    __rewrap_range_VisitResult_ptr_656e, __rewrap_range_b7f1, __rewrap_range_bb83, __rewrap_range_c4d4,
    __rewrap_range_c7ae, __rewrap_range_ccb9, __rewrap_range_ce4a, __rewrap_range_const_string_ptr_f758,
    __rewrap_range_d982, __rewrap_range_dec2, __rewrap_range_ed4f, __rewrap_range_f977,
    __rewrap_range_string_ptr_ptr_981a, __rewrap_range_string_ptr_string_ptr_string_ptr, __unwrap_range_0cd0,
    __unwrap_range_0ed1, __unwrap_range_12d5, __unwrap_range_149e, __unwrap_range_1ac4, __unwrap_range_1e64,
    __unwrap_range_2044, __unwrap_range_2d25, __unwrap_range_2eff, __unwrap_range_34ab, __unwrap_range_3975,
    __unwrap_range_3f21, __unwrap_range_4c58, __unwrap_range_52ef, __unwrap_range_569a, __unwrap_range_5a79,
    __unwrap_range_80fd, __unwrap_range_841a, __unwrap_range_8979, __unwrap_range_9a39,
    __unwrap_range_Block_ptr_ptr_Block_ptr_ptr, __unwrap_range_Field_ptr_Field_ptr,
    __unwrap_range_Instruction_ptr_Instruction_ptr, __unwrap_range_TypeChecker_ptr_TypeChecker_ptr,
    __unwrap_range_Type_ptr_ptr_Type_ptr_ptr, __unwrap_range_VisitResult_ptr_VisitResult_ptr, __unwrap_range_b051,
    __unwrap_range_b20c, __unwrap_range_b248, __unwrap_range_b982, __unwrap_range_const_string_ptr_f41a,
    __unwrap_range_d6b4, __unwrap_range_dc94, __unwrap_range_edfc, __unwrap_range_f98b, __unwrap_range_fd50,
    __unwrap_range_string_ptr_ptr_string_ptr_ptr, __unwrap_range_string_ptr_string_ptr,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_ExternMacro_ptr_ptr, reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Instruction_ptr,
    __wrap_iter_TypeChecker_ptr, __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
};
use crate::src::torque::copies::lib::__string::constexpr_c_functions::{
    __Cr___constexpr_memmove_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr___element_count_207_51072,
    __Cr___constexpr_memmove_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr___element_count_207_b1992,
    __constexpr_memmove_1c13, __constexpr_memmove_2276, __constexpr_memmove_81cb,
    __constexpr_memmove_Block_ptr_Block_ptr, __constexpr_memmove_Block_ptr_const_Block_ptr,
    __constexpr_memmove_Block_ptr_ptr_Block_ptr_ptr, __constexpr_memmove_Declarable_ptr_5d97,
    __constexpr_memmove_Declaration_ptr_1c89, __constexpr_memmove_Declaration_ptr_Declaration_ptr,
    __constexpr_memmove_Expression_ptr_3b49, __constexpr_memmove_GenericParameter_6a45,
    __constexpr_memmove_Identifier_ptr_3811, __constexpr_memmove_Identifier_ptr_Identifier_ptr,
    __constexpr_memmove_SourceId_const_SourceId, __constexpr_memmove_Statement_ptr_2338,
    __constexpr_memmove_Symbol_ptr_const_Symbol_ptr, __constexpr_memmove_aaaa, __constexpr_memmove_dffe,
    __constexpr_memmove_e6b5, __constexpr_memmove_string_ptr_string_ptr,
};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::declarable::{Declarable, ExternMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Field, Type, TypeChecker, VisitResult};

#[inline]
pub unsafe fn __copy_trivial_impl_d04f(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __result: *mut *const JsonObject,
) -> __in_out_result_36e7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_dffe(__result, __first, n);
    __in_out_result_36e7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_c9fc(
    __first: *const *const JsonObject,
    __last: *const *const JsonObject,
    __result: *mut *const JsonObject,
) -> __in_out_result_97f6 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_2276(__result, __first, n);
    __in_out_result_97f6 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_282d(
    __first: *const DefinitionLocation,
    __last: *const DefinitionLocation,
    __result: *mut DefinitionLocation,
) -> __in_out_result_738f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_e6b5(__result, __first, n);
    __in_out_result_738f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_5164(
    __first: *mut *const ExternMacro,
    __last: *mut *const ExternMacro,
    __result: *mut *const ExternMacro,
) -> __in_out_result_43e5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_1c13(__result, __first, n);
    __in_out_result_43e5 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_98e9(
    __first: *const GenericParameter,
    __last: *const GenericParameter,
    __result: *mut GenericParameter,
) -> __in_out_result_881e {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_GenericParameter_6a45(__result, __first, n);
    __in_out_result_881e { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_SourceId_SourceId(
    __first: *const SourceId,
    __last: *const SourceId,
    __result: *mut SourceId,
) -> __in_out_result_const_SourceId_ptr_SourceId_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SourceId_const_SourceId(__result, __first, n);
    __in_out_result_const_SourceId_ptr_SourceId_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr_Type_ptr_ptr_58_b312b(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __result: *mut *const Type,
) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr___element_count_207_b1992(
        __result, __first, n,
    );
    __in_out_result_Type_ptr_ptr_Type_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __Cr___copy_trivial_impl_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr_Type_ptr_ptr_58_4bb92(
    __first: *const *const Type,
    __last: *const *const Type,
    __result: *mut *const Type,
) -> __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __Cr___constexpr_memmove_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr___element_count_207_51072(
        __result, __first, n,
    );
    __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_string_ptr_string_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_string_ptr_string_ptr(__result, __first, n);
    __in_out_result_string_ptr_ptr_string_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_d7bc(
    __first: *const *mut Binding_LocalLabel,
    __last: *const *mut Binding_LocalLabel,
    __result: *mut *mut Binding_LocalLabel,
) -> __in_out_result_07df {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_81cb(__result, __first, n);
    __in_out_result_07df { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Block_ptr_ptr_Block_ptr_ptr(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    __result: *mut *mut *mut Block,
) -> __in_out_result_b3b0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Block_ptr_ptr_Block_ptr_ptr(__result, __first, n);
    __in_out_result_b3b0 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Block_ptr_Block_ptr(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __result: *mut *mut Block,
) -> __in_out_result_Block_ptr_ptr_Block_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Block_ptr_Block_ptr(__result, __first, n);
    __in_out_result_Block_ptr_ptr_Block_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Block_ptr_Block_ptr(
    __first: *const *mut Block,
    __last: *const *mut Block,
    __result: *mut *mut Block,
) -> __in_out_result_ff85 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Block_ptr_const_Block_ptr(__result, __first, n);
    __in_out_result_ff85 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_2a3d(
    __first: *const *mut Declarable,
    __last: *const *mut Declarable,
    __result: *mut *mut Declarable,
) -> __in_out_result_f133 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Declarable_ptr_5d97(__result, __first, n);
    __in_out_result_f133 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Declaration_ptr_Declaration_ptr(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) -> __in_out_result_72b7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Declaration_ptr_Declaration_ptr(__result, __first, n);
    __in_out_result_72b7 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6d98(
    __first: *const *mut Declaration,
    __last: *const *mut Declaration,
    __result: *mut *mut Declaration,
) -> __in_out_result_4f6a {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Declaration_ptr_1c89(__result, __first, n);
    __in_out_result_4f6a { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_3de0(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_b4e3 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Expression_ptr_3b49(__result, __first, n);
    __in_out_result_b4e3 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Identifier_ptr_Identifier_ptr(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __result: *mut *mut Identifier,
) -> __in_out_result_49e8 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Identifier_ptr_Identifier_ptr(__result, __first, n);
    __in_out_result_49e8 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_cc1c(
    __first: *const *mut Identifier,
    __last: *const *mut Identifier,
    __result: *mut *mut Identifier,
) -> __in_out_result_0052 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Identifier_ptr_3811(__result, __first, n);
    __in_out_result_0052 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_53e3(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_3e94 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Statement_ptr_2338(__result, __first, n);
    __in_out_result_3e94 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Symbol_ptr_Symbol_ptr(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __result: *mut *mut Symbol,
) -> __in_out_result_7536 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Symbol_ptr_const_Symbol_ptr(__result, __first, n);
    __in_out_result_7536 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6de7(
    __first: *const *mut TypeExpression,
    __last: *const *mut TypeExpression,
    __result: *mut *mut TypeExpression,
) -> __in_out_result_1368 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_aaaa(__result, __first, n);
    __in_out_result_1368 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_38d6(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    mut __result: *mut *const JsonObject,
) -> __in_out_result_36e7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_dffe(__result, __first, n);
    __in_out_result_36e7 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_e99c(
    __first: *mut *const ExternMacro,
    __last: *mut *const ExternMacro,
    mut __result: *mut *const ExternMacro,
) -> __in_out_result_43e5 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_1c13(__result, __first, n);
    __in_out_result_43e5 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_const_Type_ptr_const_Type_ptr(
    __first: *mut *const Type,
    __last: *mut *const Type,
    mut __result: *mut *const Type,
) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __Cr___constexpr_memmove_const_Type_ptr_const_Type_ptr_Type_ptr_ptr_Type_ptr_ptr___element_count_207_b1992(
        __result, __first, n,
    );
    __in_out_result_Type_ptr_ptr_Type_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_string_ptr_string_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    mut __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_string_ptr_string_ptr(__result, __first, n);
    __in_out_result_string_ptr_ptr_string_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Block_ptr_ptr_Block_ptr_ptr(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    mut __result: *mut *mut *mut Block,
) -> __in_out_result_b3b0 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Block_ptr_ptr_Block_ptr_ptr(__result, __first, n);
    __in_out_result_b3b0 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Declaration_ptr_Declaration_ptr(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    mut __result: *mut *mut Declaration,
) -> __in_out_result_72b7 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Declaration_ptr_Declaration_ptr(__result, __first, n);
    __in_out_result_72b7 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Identifier_ptr_Identifier_ptr(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    mut __result: *mut *mut Identifier,
) -> __in_out_result_49e8 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Identifier_ptr_Identifier_ptr(__result, __first, n);
    __in_out_result_49e8 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0d20(
    __first: *const *const JsonObject,
    __last: *const *const JsonObject,
    __out_first: *mut *const JsonObject,
) -> __in_out_result_97f6 {
    let range = __unwrap_range_dc94(__first, __last);
    let result: __in_out_result_97f6 =
        rt::zeroed!(__copy_impl).call_2f6e(range.first, range.second, __unwrap_iter_f1db(__out_first));
    __in_out_result_97f6 {
        __in_: __rewrap_range_393d(__first, result.__in_),
        __out_: __rewrap_iter_0dca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ec41(
    __first: *const string,
    __last: *const string,
    __out_first: *mut string,
) -> __in_out_result_const_string_ptr_string_ptr {
    let range = __unwrap_range_const_string_ptr_f41a(__first, __last);
    let result: __in_out_result_const_string_ptr_string_ptr = rt::zeroed!(__copy_impl).call_const_string_ptr_d10c(
        range.first,
        range.second,
        __unwrap_iter_string_ptr_8fdb(__out_first),
    );
    __in_out_result_const_string_ptr_string_ptr {
        __in_: __rewrap_range_const_string_ptr_f758(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_e357(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_16a2(
    __first: *const ClassFieldExpression,
    __last: *const ClassFieldExpression,
    __out_first: *mut ClassFieldExpression,
) -> __in_out_result_269e {
    let range = __unwrap_range_2eff(__first, __last);
    let result: __in_out_result_269e =
        rt::zeroed!(__copy_impl).call_e3c2(range.first, range.second, __unwrap_iter_7c48(__out_first));
    __in_out_result_269e {
        __in_: __rewrap_range_d982(__first, result.__in_),
        __out_: __rewrap_iter_cbd2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8adf(
    __first: *const ConditionalAnnotation,
    __last: *const ConditionalAnnotation,
    __out_first: *mut ConditionalAnnotation,
) -> __in_out_result_2bd6 {
    let range = __unwrap_range_841a(__first, __last);
    let result: __in_out_result_2bd6 =
        rt::zeroed!(__copy_impl).call_4118(range.first, range.second, __unwrap_iter_6ecf(__out_first));
    __in_out_result_2bd6 {
        __in_: __rewrap_range_1eb9(__first, result.__in_),
        __out_: __rewrap_iter_cfcd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5a06(
    __first: *const DefinitionLocation,
    __last: *const DefinitionLocation,
    __out_first: *mut DefinitionLocation,
) -> __in_out_result_738f {
    let range = __unwrap_range_b051(__first, __last);
    let result: __in_out_result_738f =
        rt::zeroed!(__copy_impl).call_3d61(range.first, range.second, __unwrap_iter_adcb(__out_first));
    __in_out_result_738f {
        __in_: __rewrap_range_b7f1(__first, result.__in_),
        __out_: __rewrap_iter_d52a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2bd8(
    __first: *const GenericParameter,
    __last: *const GenericParameter,
    __out_first: *mut GenericParameter,
) -> __in_out_result_881e {
    let range = __unwrap_range_12d5(__first, __last);
    let result: __in_out_result_881e =
        rt::zeroed!(__copy_impl).call_01aa(range.first, range.second, __unwrap_iter_565a(__out_first));
    __in_out_result_881e {
        __in_: __rewrap_range_dec2(__first, result.__in_),
        __out_: __rewrap_iter_a3d1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d875(
    __first: *const SourceId,
    __last: *const SourceId,
    __out_first: *mut SourceId,
) -> __in_out_result_const_SourceId_ptr_SourceId_ptr {
    let range = __unwrap_range_b20c(__first, __last);
    let result: __in_out_result_const_SourceId_ptr_SourceId_ptr = rt::zeroed!(__copy_impl)
        .call_const_SourceId_SourceId_0(range.first, range.second, __unwrap_iter_SourceId_ptr_b31f(__out_first));
    __in_out_result_const_SourceId_ptr_SourceId_ptr {
        __in_: __rewrap_range_ce4a(__first, result.__in_),
        __out_: __rewrap_iter_SourceId_ptr_db97(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_beb0(
    __first: *const *const Type,
    __last: *const *const Type,
    __out_first: *mut *const Type,
) -> __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr {
    let range = __unwrap_range_2d25(__first, __last);
    let result: __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr = rt::zeroed!(__copy_impl)
        .call_const_Type_ptr_const_Type_ptr_0(range.first, range.second, __unwrap_iter_Type_ptr_ptr_396e(__out_first));
    __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr {
        __in_: __rewrap_range_4790(__first, result.__in_),
        __out_: __rewrap_iter_Type_ptr_ptr_4b5a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f4b8(
    __first: __wrap_iter_const_Field_ptr,
    __last: __wrap_iter_const_Field_ptr,
    __out_first: *mut Field,
) -> __in_out_result_39a3 {
    let range = __unwrap_range_5a79(__first, __last);
    let result: __in_out_result_const_Field_ptr_Field_ptr = rt::zeroed!(__copy_impl).call_const_Field_ptr_d5ee(
        range.first,
        range.second,
        __unwrap_iter_Field_ptr_44fe(__out_first),
    );
    __in_out_result_39a3 {
        __in_: __rewrap_range_ccb9(__first, result.__in_),
        __out_: __rewrap_iter_Field_ptr_1311(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_1d50(
    __first: __wrap_iter_Declaration_ptr_ptr,
    __last: __wrap_iter_Declaration_ptr_ptr,
    __out_first: *mut *mut Declaration,
) -> __in_out_result_5d65 {
    let range = __unwrap_range_569a(__first, __last);
    let result: __in_out_result_72b7 =
        rt::zeroed!(__copy_impl).call_Declaration_ptr_6ca9(range.first, range.second, __unwrap_iter_eac9(__out_first));
    __in_out_result_5d65 {
        __in_: __rewrap_range_2990(__first, result.__in_),
        __out_: __rewrap_iter_4007(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bd01(
    __first: __wrap_iter_Instruction_ptr,
    __last: __wrap_iter_Instruction_ptr,
    __out_first: *mut Instruction,
) -> __in_out_result_3c2d {
    let range = __unwrap_range_149e(__first, __last);
    let result: __in_out_result_Instruction_ptr_Instruction_ptr = rt::zeroed!(__copy_impl).call_Instruction_ptr_06c7(
        range.first,
        range.second,
        __unwrap_iter_Instruction_ptr_c4c1(__out_first),
    );
    __in_out_result_3c2d {
        __in_: __rewrap_range_9c8f(__first, result.__in_),
        __out_: __rewrap_iter_Instruction_ptr_91d3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_378a(
    __first: __wrap_iter_TypeChecker_ptr,
    __last: __wrap_iter_TypeChecker_ptr,
    __out_first: *mut TypeChecker,
) -> __in_out_result_1878 {
    let range = __unwrap_range_f98b(__first, __last);
    let result: __in_out_result_TypeChecker_ptr_TypeChecker_ptr = rt::zeroed!(__copy_impl).call_TypeChecker_ptr_b69e(
        range.first,
        range.second,
        __unwrap_iter_TypeChecker_ptr_e456(__out_first),
    );
    __in_out_result_1878 {
        __in_: __rewrap_range_f977(__first, result.__in_),
        __out_: __rewrap_iter_TypeChecker_ptr_79cc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_fb9d(
    __first: __wrap_iter_VisitResult_ptr,
    __last: __wrap_iter_VisitResult_ptr,
    __out_first: *mut VisitResult,
) -> __in_out_result_0b41 {
    let range = __unwrap_range_9a39(__first, __last);
    let result: __in_out_result_VisitResult_ptr_VisitResult_ptr = rt::zeroed!(__copy_impl).call_VisitResult_ptr_d99b(
        range.first,
        range.second,
        __unwrap_iter_VisitResult_ptr_108b(__out_first),
    );
    __in_out_result_0b41 {
        __in_: __rewrap_range_bb83(__first, result.__in_),
        __out_: __rewrap_iter_VisitResult_ptr_5113(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_058e(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __last: reverse_iterator___wrap_iter_string_ptr,
    __out_first: *mut string,
) -> __in_out_result_9bb8 {
    let range = __unwrap_range_8979(__first, __last);
    let result: __in_out_result_9bb8 =
        rt::zeroed!(__copy_impl).call_5789(range.first, range.second, __unwrap_iter_string_ptr_8fdb(__out_first));
    __in_out_result_9bb8 {
        __in_: __rewrap_range_610b(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_e357(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_9bf2(
    __first: *const *mut Binding_LocalLabel,
    __last: *const *mut Binding_LocalLabel,
    __out_first: *mut *mut Binding_LocalLabel,
) -> __in_out_result_07df {
    let range = __unwrap_range_1e64(__first, __last);
    let result: __in_out_result_07df =
        rt::zeroed!(__copy_impl).call_e687(range.first, range.second, __unwrap_iter_39b1(__out_first));
    __in_out_result_07df {
        __in_: __rewrap_range_88c9(__first, result.__in_),
        __out_: __rewrap_iter_c71b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_57c1(
    __first: *const *mut Block,
    __last: *const *mut Block,
    __out_first: *mut *mut Block,
) -> __in_out_result_ff85 {
    let range = __unwrap_range_fd50(__first, __last);
    let result: __in_out_result_ff85 = rt::zeroed!(__copy_impl).call_const_Block_ptr_Block_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_Block_ptr_ptr_26c3(__out_first),
    );
    __in_out_result_ff85 {
        __in_: __rewrap_range_c7ae(__first, result.__in_),
        __out_: __rewrap_iter_Block_ptr_ptr_f1a4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d979(
    __first: *const *mut Declarable,
    __last: *const *mut Declarable,
    __out_first: *mut *mut Declarable,
) -> __in_out_result_f133 {
    let range = __unwrap_range_b982(__first, __last);
    let result: __in_out_result_f133 =
        rt::zeroed!(__copy_impl).call_a855(range.first, range.second, __unwrap_iter_5a94(__out_first));
    __in_out_result_f133 {
        __in_: __rewrap_range_929c(__first, result.__in_),
        __out_: __rewrap_iter_59bd(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ebcf(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __out_first: *mut *mut Declaration,
) -> __in_out_result_72b7 {
    let range = __unwrap_range_0ed1(__first, __last);
    let result: __in_out_result_72b7 =
        rt::zeroed!(__copy_impl).call_Declaration_ptr_6ca9(range.first, range.second, __unwrap_iter_eac9(__out_first));
    __in_out_result_72b7 {
        __in_: __rewrap_range_66bd(__first, result.__in_),
        __out_: __rewrap_iter_4007(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_def7(
    __first: *const *mut Declaration,
    __last: *const *mut Declaration,
    __out_first: *mut *mut Declaration,
) -> __in_out_result_4f6a {
    let range = __unwrap_range_3975(__first, __last);
    let result: __in_out_result_4f6a =
        rt::zeroed!(__copy_impl).call_4308(range.first, range.second, __unwrap_iter_eac9(__out_first));
    __in_out_result_4f6a {
        __in_: __rewrap_range_6d12(__first, result.__in_),
        __out_: __rewrap_iter_4007(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6f27(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __out_first: *mut *mut Expression,
) -> __in_out_result_b4e3 {
    let range = __unwrap_range_2044(__first, __last);
    let result: __in_out_result_b4e3 =
        rt::zeroed!(__copy_impl).call_df68(range.first, range.second, __unwrap_iter_dae5(__out_first));
    __in_out_result_b4e3 {
        __in_: __rewrap_range_6e84(__first, result.__in_),
        __out_: __rewrap_iter_9859(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_73a2(
    __first: *const *mut Identifier,
    __last: *const *mut Identifier,
    __out_first: *mut *mut Identifier,
) -> __in_out_result_0052 {
    let range = __unwrap_range_edfc(__first, __last);
    let result: __in_out_result_0052 =
        rt::zeroed!(__copy_impl).call_08ac(range.first, range.second, __unwrap_iter_5050(__out_first));
    __in_out_result_0052 {
        __in_: __rewrap_range_9d96(__first, result.__in_),
        __out_: __rewrap_iter_3f03(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a133(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __out_first: *mut *mut Statement,
) -> __in_out_result_3e94 {
    let range = __unwrap_range_3f21(__first, __last);
    let result: __in_out_result_3e94 =
        rt::zeroed!(__copy_impl).call_430c(range.first, range.second, __unwrap_iter_e61f(__out_first));
    __in_out_result_3e94 {
        __in_: __rewrap_range_c4d4(__first, result.__in_),
        __out_: __rewrap_iter_3976(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5d2f(
    __first: *const *mut Symbol,
    __last: *const *mut Symbol,
    __out_first: *mut *mut Symbol,
) -> __in_out_result_7536 {
    let range = __unwrap_range_b248(__first, __last);
    let result: __in_out_result_7536 = rt::zeroed!(__copy_impl)
        .__Cr_call_const_Symbol_ptr_Symbol_ptr_0_Symbol_ptr_ptr_Symbol_ptr_ptr_Symbol_ptr_ptr_co_7ae31(
            range.first,
            range.second,
            __unwrap_iter_Symbol_ptr_ptr_4467(__out_first),
        );
    __in_out_result_7536 {
        __in_: __rewrap_range_1f88(__first, result.__in_),
        __out_: __rewrap_iter_Symbol_ptr_ptr_19ac(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_42fa(
    __first: *const *mut TypeExpression,
    __last: *const *mut TypeExpression,
    __out_first: *mut *mut TypeExpression,
) -> __in_out_result_1368 {
    let range = __unwrap_range_52ef(__first, __last);
    let result: __in_out_result_1368 =
        rt::zeroed!(__copy_impl).call_6858(range.first, range.second, __unwrap_iter_0684(__out_first));
    __in_out_result_1368 {
        __in_: __rewrap_range_8419(__first, result.__in_),
        __out_: __rewrap_iter_78a2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_232d(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __out_first: *mut *const JsonObject,
) -> __in_out_result_36e7 {
    let range = __unwrap_range_d6b4(__first, __last);
    let result: __in_out_result_36e7 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_1f34(
        range.first,
        range.second,
        __unwrap_iter_f1db(__out_first),
    );
    __in_out_result_36e7 {
        __in_: __rewrap_range_14e0(__first, result.__in_),
        __out_: __rewrap_iter_0dca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5efc(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __out_first: *mut *const Type,
) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
    let range = __unwrap_range_Type_ptr_ptr_Type_ptr_ptr(__first, __last);
    let result: __in_out_result_Type_ptr_ptr_Type_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_const_Type_ptr_const_Type_ptr_0(range.first, range.second, __unwrap_iter_Type_ptr_ptr_396e(__out_first));
    __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
        __in_: __rewrap_range_Type_ptr_ptr_6746(__first, result.__in_),
        __out_: __rewrap_iter_Type_ptr_ptr_4b5a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4750(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __out_first: __wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_ae76 {
    let range = __unwrap_range_34ab(__first, __last);
    let result: __in_out_result_43e5 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_d1d6(
        range.first,
        range.second,
        __unwrap_iter_816f(__out_first),
    );
    __in_out_result_ae76 {
        __in_: __rewrap_range_36f1(__first, result.__in_),
        __out_: __rewrap_iter_141f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5f07(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __out_first: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let range = __unwrap_range_string_ptr_ptr_string_ptr_ptr(__first, __last);
    let result: __in_out_result_string_ptr_ptr_string_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_c5342(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_ptr_9ad2(__out_first),
        );
    __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __in_: __rewrap_range_string_ptr_ptr_981a(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_ptr_3d28(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_84de(
    __first: *mut string,
    __last: *mut string,
    __out_first: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    let range = __unwrap_range_string_ptr_string_ptr(__first, __last);
    let result: __in_out_result_string_ptr_string_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_45_4c2c4(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_8fdb(__out_first),
        );
    __in_out_result_string_ptr_string_ptr {
        __in_: __rewrap_range_string_ptr_string_ptr_string_ptr(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_e357(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1903(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    __out_first: *mut *mut *mut Block,
) -> __in_out_result_b3b0 {
    let range = __unwrap_range_0cd0(__first, __last);
    let result: __in_out_result_b3b0 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Block_ptr_ptr_Block_ptr_ptr_0(range.first, range.second, __unwrap_iter_4cc3(__out_first));
    __in_out_result_b3b0 {
        __in_: __rewrap_range_2f2d(__first, result.__in_),
        __out_: __rewrap_iter_51a6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bcb9(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __out_first: *mut *mut Declaration,
) -> __in_out_result_72b7 {
    let range = __unwrap_range_0ed1(__first, __last);
    let result: __in_out_result_72b7 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_Declaration_ptr_3e31(
        range.first,
        range.second,
        __unwrap_iter_eac9(__out_first),
    );
    __in_out_result_72b7 {
        __in_: __rewrap_range_66bd(__first, result.__in_),
        __out_: __rewrap_iter_4007(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_00b6(
    __first: *mut Field,
    __last: *mut Field,
    __out_first: *mut Field,
) -> __in_out_result_Field_ptr_Field_ptr {
    let range = __unwrap_range_Field_ptr_Field_ptr(__first, __last);
    let result: __in_out_result_Field_ptr_Field_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Field_ptr_Field_ptr_Field_ptr(range.first, range.second, __unwrap_iter_Field_ptr_44fe(__out_first));
    __in_out_result_Field_ptr_Field_ptr {
        __in_: __rewrap_range_Field_ptr_Field_ptr_Field_ptr(__first, result.__in_),
        __out_: __rewrap_iter_Field_ptr_1311(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8d7b(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __out_first: *mut *mut Identifier,
) -> __in_out_result_49e8 {
    let range = __unwrap_range_80fd(__first, __last);
    let result: __in_out_result_49e8 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Identifier_ptr_Identifier_ptr_0(range.first, range.second, __unwrap_iter_5050(__out_first));
    __in_out_result_49e8 {
        __in_: __rewrap_range_9cb1(__first, result.__in_),
        __out_: __rewrap_iter_3f03(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_913f(
    __first: *mut Instruction,
    __last: *mut Instruction,
    __out_first: *mut Instruction,
) -> __in_out_result_Instruction_ptr_Instruction_ptr {
    let range = __unwrap_range_Instruction_ptr_Instruction_ptr(__first, __last);
    let result: __in_out_result_Instruction_ptr_Instruction_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Instruction_ptr_7fe2(range.first, range.second, __unwrap_iter_Instruction_ptr_c4c1(__out_first));
    __in_out_result_Instruction_ptr_Instruction_ptr {
        __in_: __rewrap_range_Instruction_ptr_c500(__first, result.__in_),
        __out_: __rewrap_iter_Instruction_ptr_91d3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f247(
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
    __out_first: *mut TypeChecker,
) -> __in_out_result_TypeChecker_ptr_TypeChecker_ptr {
    let range = __unwrap_range_TypeChecker_ptr_TypeChecker_ptr(__first, __last);
    let result: __in_out_result_TypeChecker_ptr_TypeChecker_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_TypeChecker_ptr_eb93(range.first, range.second, __unwrap_iter_TypeChecker_ptr_e456(__out_first));
    __in_out_result_TypeChecker_ptr_TypeChecker_ptr {
        __in_: __rewrap_range_TypeChecker_ptr_51fe(__first, result.__in_),
        __out_: __rewrap_iter_TypeChecker_ptr_79cc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_aabb(
    __first: *mut VisitResult,
    __last: *mut VisitResult,
    __out_first: *mut VisitResult,
) -> __in_out_result_VisitResult_ptr_VisitResult_ptr {
    let range = __unwrap_range_VisitResult_ptr_VisitResult_ptr(__first, __last);
    let result: __in_out_result_VisitResult_ptr_VisitResult_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_VisitResult_ptr_7983(range.first, range.second, __unwrap_iter_VisitResult_ptr_108b(__out_first));
    __in_out_result_VisitResult_ptr_VisitResult_ptr {
        __in_: __rewrap_range_VisitResult_ptr_656e(__first, result.__in_),
        __out_: __rewrap_iter_VisitResult_ptr_5113(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3900(
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __out_first: *mut *const JsonObject,
) -> __in_out_result_36e7 {
    let range = __unwrap_range_d6b4(__first, __last);
    let result: __in_out_result_36e7 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_f537(
        range.first,
        range.second,
        __unwrap_iter_f1db(__out_first),
    );
    __in_out_result_36e7 {
        __in_: __rewrap_range_14e0(__first, result.__in_),
        __out_: __rewrap_iter_0dca(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_39aa(
    __first: *mut *const ExternMacro,
    __last: *mut *const ExternMacro,
    __out_first: __wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_6296 {
    let range = __unwrap_range_4c58(__first, __last);
    let result: __in_out_result_43e5 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_0d2b(
        range.first,
        range.second,
        __unwrap_iter_816f(__out_first),
    );
    __in_out_result_6296 {
        __in_: __rewrap_range_ed4f(__first, result.__in_),
        __out_: __rewrap_iter_141f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_303e(
    __first: *mut *const Type,
    __last: *mut *const Type,
    __out_first: *mut *const Type,
) -> __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
    let range = __unwrap_range_Type_ptr_ptr_Type_ptr_ptr(__first, __last);
    let result: __in_out_result_Type_ptr_ptr_Type_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_const_Type_ptr_const_Type_ptr_0(range.first, range.second, __unwrap_iter_Type_ptr_ptr_396e(__out_first));
    __in_out_result_Type_ptr_ptr_Type_ptr_ptr {
        __in_: __rewrap_range_Type_ptr_ptr_6746(__first, result.__in_),
        __out_: __rewrap_iter_Type_ptr_ptr_4b5a(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5877(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
    __out_first: __wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_ae76 {
    let range = __unwrap_range_34ab(__first, __last);
    let result: __in_out_result_43e5 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_0d2b(
        range.first,
        range.second,
        __unwrap_iter_816f(__out_first),
    );
    __in_out_result_ae76 {
        __in_: __rewrap_range_36f1(__first, result.__in_),
        __out_: __rewrap_iter_141f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_0c7f(
    __first: reverse_iterator_ExternMacro_ptr_ptr,
    __last: reverse_iterator_ExternMacro_ptr_ptr,
    __out_first: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
) -> __in_out_result_ed49 {
    let range = __unwrap_range_1ac4(__first, __last);
    let result: __in_out_result_ed49 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_94ca(
        range.first,
        range.second,
        __unwrap_iter_9f41(__out_first),
    );
    __in_out_result_ed49 {
        __in_: __rewrap_range_3a2b(__first, result.__in_),
        __out_: __rewrap_iter_b4d3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_326a(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __out_first: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let range = __unwrap_range_string_ptr_ptr_string_ptr_ptr(__first, __last);
    let result: __in_out_result_string_ptr_ptr_string_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_d8f12(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_ptr_9ad2(__out_first),
        );
    __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __in_: __rewrap_range_string_ptr_ptr_981a(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_ptr_3d28(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_a47b(
    __first: *mut string,
    __last: *mut string,
    __out_first: *mut string,
) -> __in_out_result_string_ptr_string_ptr {
    let range = __unwrap_range_string_ptr_string_ptr(__first, __last);
    let result: __in_out_result_string_ptr_string_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_string_ptr_const_44_7771e(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_8fdb(__out_first),
        );
    __in_out_result_string_ptr_string_ptr {
        __in_: __rewrap_range_string_ptr_string_ptr_string_ptr(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_e357(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_62a6(
    __first: *mut *mut *mut Block,
    __last: *mut *mut *mut Block,
    __out_first: *mut *mut *mut Block,
) -> __in_out_result_b3b0 {
    let range = __unwrap_range_0cd0(__first, __last);
    let result: __in_out_result_b3b0 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Block_ptr_ptr_Block_ptr_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_4cc3(__out_first),
    );
    __in_out_result_b3b0 {
        __in_: __rewrap_range_2f2d(__first, result.__in_),
        __out_: __rewrap_iter_51a6(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5a9f(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __out_first: *mut *mut Block,
) -> __in_out_result_Block_ptr_ptr_Block_ptr_ptr {
    let range = __unwrap_range_Block_ptr_ptr_Block_ptr_ptr(__first, __last);
    let result: __in_out_result_Block_ptr_ptr_Block_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Block_ptr_Block_ptr_0(range.first, range.second, __unwrap_iter_Block_ptr_ptr_26c3(__out_first));
    __in_out_result_Block_ptr_ptr_Block_ptr_ptr {
        __in_: __rewrap_range_Block_ptr_ptr_a4e4(__first, result.__in_),
        __out_: __rewrap_iter_Block_ptr_ptr_f1a4(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_7c27(
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __out_first: *mut *mut Identifier,
) -> __in_out_result_49e8 {
    let range = __unwrap_range_80fd(__first, __last);
    let result: __in_out_result_49e8 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Identifier_ptr_Identifier_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_5050(__out_first),
    );
    __in_out_result_49e8 {
        __in_: __rewrap_range_9cb1(__first, result.__in_),
        __out_: __rewrap_iter_3f03(__out_first, result.__out_),
    }
}
