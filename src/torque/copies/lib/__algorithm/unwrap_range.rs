//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__utility::pair::{
    pair_0ef7, pair_const_string_ptr_be35, pair_string_ptr_ptr_string_ptr_ptr, pair_string_ptr_string_ptr,
    pair_string_string,
};
use crate::lib::string::string;
use crate::src::torque::ast::{
    ClassFieldExpression, ConditionalAnnotation, Declaration, Expression, GenericParameter, Identifier, Statement,
    TypeExpression,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_0b1c, __rewrap_iter_0dca, __rewrap_iter_0f3d, __rewrap_iter_141f, __rewrap_iter_3158,
    __rewrap_iter_33d2, __rewrap_iter_3813, __rewrap_iter_3d07, __rewrap_iter_3e13, __rewrap_iter_3f03,
    __rewrap_iter_4007, __rewrap_iter_51a6, __rewrap_iter_61fa, __rewrap_iter_706f, __rewrap_iter_8c2a,
    __rewrap_iter_92d3, __rewrap_iter_94b5, __rewrap_iter_9b60, __rewrap_iter_Block_ptr_ptr_f1a4,
    __rewrap_iter_Field_ptr_1311, __rewrap_iter_Instruction_ptr_91d3, __rewrap_iter_TypeChecker_ptr_79cc,
    __rewrap_iter_Type_ptr_ptr_4b5a, __rewrap_iter_VisitResult_ptr_5113, __rewrap_iter_a34a, __rewrap_iter_a376,
    __rewrap_iter_af6c, __rewrap_iter_bca0, __rewrap_iter_bcb3, __rewrap_iter_c15f, __rewrap_iter_c170,
    __rewrap_iter_c3ca, __rewrap_iter_const_string_ptr_9c5b, __rewrap_iter_dd2f, __rewrap_iter_f37e,
    __rewrap_iter_f87a, __rewrap_iter_string_ptr_e357, __rewrap_iter_string_ptr_ptr_3d28, __unwrap_iter_0146,
    __unwrap_iter_0bce, __unwrap_iter_1c0a, __unwrap_iter_21f0, __unwrap_iter_2325, __unwrap_iter_2338,
    __unwrap_iter_3652, __unwrap_iter_3cb0, __unwrap_iter_42d1, __unwrap_iter_4cc3, __unwrap_iter_5050,
    __unwrap_iter_5ae2, __unwrap_iter_5e6b, __unwrap_iter_63e4, __unwrap_iter_655d, __unwrap_iter_6b9d,
    __unwrap_iter_6fde, __unwrap_iter_7e5a, __unwrap_iter_816f, __unwrap_iter_8a55, __unwrap_iter_8ba1,
    __unwrap_iter_8e9f, __unwrap_iter_9c93, __unwrap_iter_Block_ptr_ptr_26c3, __unwrap_iter_Field_ptr_44fe,
    __unwrap_iter_Instruction_ptr_c4c1, __unwrap_iter_TypeChecker_ptr_e456, __unwrap_iter_Type_ptr_ptr_396e,
    __unwrap_iter_VisitResult_ptr_108b, __unwrap_iter_a41b, __unwrap_iter_ad54, __unwrap_iter_b11d, __unwrap_iter_b6cf,
    __unwrap_iter_c302, __unwrap_iter_const_string_ptr_da07, __unwrap_iter_d297, __unwrap_iter_db18,
    __unwrap_iter_eac9, __unwrap_iter_ec27, __unwrap_iter_ee49, __unwrap_iter_f1db, __unwrap_iter_fc41,
    __unwrap_iter_feb9, __unwrap_iter_ff39, __unwrap_iter_string_ptr_8fdb, __unwrap_iter_string_ptr_ptr_9ad2,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::reverse_iterator_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Instruction_ptr,
    __wrap_iter_TypeChecker_ptr, __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
    __wrap_iter_const_Type_ptr_ptr,
};
use crate::src::torque::copies::lib::__utility::pair::{
    pair_3b92, pair_4ab9, pair_4d08, pair_5f4b, pair_6343, pair_66cb, pair_702d, pair_70a7, pair_7ef4, pair_883d,
    pair_8f2c, pair_9072, pair_97e8, pair_9ff0, pair_Block_ptr_ptr_Block_ptr_ptr, pair_Field_ptr_Field_ptr,
    pair_GenericCallable_ptr_string, pair_Instruction_ptr_Instruction_ptr, pair_TypeChecker_ptr_TypeChecker_ptr,
    pair_Type_ptr_ptr_Type_ptr_ptr, pair_VisitResult_ptr_VisitResult_ptr, pair_a085, pair_a154, pair_c525, pair_c570,
    pair_c59f, pair_const_Field_ptr_const_Field_ptr, pair_d4bd, pair_ddbf, pair_df3e, pair_e239, pair_ef85, pair_f071,
    pair_f8b1, pair_fb50, pair_fc89,
};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::cpp_builder::TemplateParameter;
use crate::src::torque::declarable::{Declarable, ExternMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Field, LabelDeclaration, Type, TypeChecker, VisitResult};

#[inline]
pub unsafe fn __unwrap_range_d6b4(__first: *mut *const JsonObject, __last: *mut *const JsonObject) -> pair_3b92 {
    pair_3b92::new_6bda(__unwrap_iter_f1db(__first), __unwrap_iter_f1db(__last))
}

#[inline]
pub unsafe fn __unwrap_range_dc94(__first: *const *const JsonObject, __last: *const *const JsonObject) -> pair_a154 {
    pair_a154::new_0736(__unwrap_iter_2325(__first), __unwrap_iter_2325(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8dff(__first: *const pair_string_string, __last: *const pair_string_string) -> pair_0ef7 {
    pair_0ef7::new_af72(__unwrap_iter_c302(__first), __unwrap_iter_c302(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6ffe(
    __first: *const pair_GenericCallable_ptr_string,
    __last: *const pair_GenericCallable_ptr_string,
) -> pair_e239 {
    pair_e239::new_72d5(__unwrap_iter_7e5a(__first), __unwrap_iter_7e5a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_string_ptr_f41a(
    __first: *const string,
    __last: *const string,
) -> pair_const_string_ptr_be35 {
    pair_const_string_ptr_be35::new_const_string_ptr_7d76(
        __unwrap_iter_const_string_ptr_da07(__first),
        __unwrap_iter_const_string_ptr_da07(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_2eff(
    __first: *const ClassFieldExpression,
    __last: *const ClassFieldExpression,
) -> pair_9072 {
    pair_9072::new_9997(__unwrap_iter_5ae2(__first), __unwrap_iter_5ae2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_841a(
    __first: *const ConditionalAnnotation,
    __last: *const ConditionalAnnotation,
) -> pair_c525 {
    pair_c525::new_5e30(__unwrap_iter_21f0(__first), __unwrap_iter_21f0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b051(__first: *const DefinitionLocation, __last: *const DefinitionLocation) -> pair_70a7 {
    pair_70a7::new_babd(__unwrap_iter_6fde(__first), __unwrap_iter_6fde(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4c58(__first: *mut *const ExternMacro, __last: *mut *const ExternMacro) -> pair_702d {
    pair_702d::new_29e5(__unwrap_iter_2338(__first), __unwrap_iter_2338(__last))
}

#[inline]
pub unsafe fn __unwrap_range_12d5(__first: *const GenericParameter, __last: *const GenericParameter) -> pair_d4bd {
    pair_d4bd::new_fe32(__unwrap_iter_8a55(__first), __unwrap_iter_8a55(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d71d(__first: *const LabelDeclaration, __last: *const LabelDeclaration) -> pair_f8b1 {
    pair_f8b1::new_9219(__unwrap_iter_63e4(__first), __unwrap_iter_63e4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b20c(__first: *const SourceId, __last: *const SourceId) -> pair_c59f {
    pair_c59f::new_9b38(__unwrap_iter_3cb0(__first), __unwrap_iter_3cb0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Type_ptr_ptr_Type_ptr_ptr(
    __first: *mut *const Type,
    __last: *mut *const Type,
) -> pair_Type_ptr_ptr_Type_ptr_ptr {
    pair_Type_ptr_ptr_Type_ptr_ptr::new_Type_ptr_ptr_Type_ptr_ptr_0(
        __unwrap_iter_Type_ptr_ptr_396e(__first),
        __unwrap_iter_Type_ptr_ptr_396e(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_2d25(__first: *const *const Type, __last: *const *const Type) -> pair_4d08 {
    pair_4d08::new_73d5(__unwrap_iter_ec27(__first), __unwrap_iter_ec27(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0434(__first: *const TypeChecker, __last: *const TypeChecker) -> pair_97e8 {
    pair_97e8::new_d81e(__unwrap_iter_8e9f(__first), __unwrap_iter_8e9f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1d9c(__first: *const VisitResult, __last: *const VisitResult) -> pair_c570 {
    pair_c570::new_875b(__unwrap_iter_db18(__first), __unwrap_iter_db18(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ef7e(__first: *const TemplateParameter, __last: *const TemplateParameter) -> pair_66cb {
    pair_66cb::new_5822(__unwrap_iter_0146(__first), __unwrap_iter_0146(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d77b(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
) -> pair_const_string_ptr_be35 {
    pair_const_string_ptr_be35::new_const_string_ptr_7d76(__unwrap_iter_8ba1(__first), __unwrap_iter_8ba1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_34ab(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
) -> pair_702d {
    pair_702d::new_29e5(__unwrap_iter_816f(__first), __unwrap_iter_816f(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5a79(
    __first: __wrap_iter_const_Field_ptr,
    __last: __wrap_iter_const_Field_ptr,
) -> pair_const_Field_ptr_const_Field_ptr {
    pair_const_Field_ptr_const_Field_ptr::new_const_Field_ptr_3a5c(
        __unwrap_iter_ee49(__first),
        __unwrap_iter_ee49(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_990c(
    __first: __wrap_iter_const_Type_ptr_ptr,
    __last: __wrap_iter_const_Type_ptr_ptr,
) -> pair_4d08 {
    pair_4d08::new_73d5(__unwrap_iter_ad54(__first), __unwrap_iter_ad54(__last))
}

#[inline]
pub unsafe fn __unwrap_range_569a(
    __first: __wrap_iter_Declaration_ptr_ptr,
    __last: __wrap_iter_Declaration_ptr_ptr,
) -> pair_fc89 {
    pair_fc89::new_ae47(__unwrap_iter_d297(__first), __unwrap_iter_d297(__last))
}

#[inline]
pub unsafe fn __unwrap_range_149e(
    __first: __wrap_iter_Instruction_ptr,
    __last: __wrap_iter_Instruction_ptr,
) -> pair_Instruction_ptr_Instruction_ptr {
    pair_Instruction_ptr_Instruction_ptr::new_Instruction_ptr_6e5c(
        __unwrap_iter_a41b(__first),
        __unwrap_iter_a41b(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_f98b(
    __first: __wrap_iter_TypeChecker_ptr,
    __last: __wrap_iter_TypeChecker_ptr,
) -> pair_TypeChecker_ptr_TypeChecker_ptr {
    pair_TypeChecker_ptr_TypeChecker_ptr::new_TypeChecker_ptr_42d8(
        __unwrap_iter_b11d(__first),
        __unwrap_iter_b11d(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_9a39(
    __first: __wrap_iter_VisitResult_ptr,
    __last: __wrap_iter_VisitResult_ptr,
) -> pair_VisitResult_ptr_VisitResult_ptr {
    pair_VisitResult_ptr_VisitResult_ptr::new_VisitResult_ptr_71b3(
        __unwrap_iter_9c93(__first),
        __unwrap_iter_9c93(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_1ac4(
    __first: reverse_iterator_ExternMacro_ptr_ptr,
    __last: reverse_iterator_ExternMacro_ptr_ptr,
) -> pair_df3e {
    pair_df3e::new_cbfc(__unwrap_iter_3652(__first), __unwrap_iter_3652(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8979(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __last: reverse_iterator___wrap_iter_string_ptr,
) -> pair_883d {
    pair_883d::new_b4f6(__unwrap_iter_655d(__first), __unwrap_iter_655d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_string_ptr_ptr_string_ptr_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
) -> pair_string_ptr_ptr_string_ptr_ptr {
    pair_string_ptr_ptr_string_ptr_ptr::__Cr_new_string_ptr_ptr_string_ptr_ptr_0_string_ptr_ptr_ref_string_ptr_ptr_ref_155_44624(__unwrap_iter_string_ptr_ptr_9ad2(__first), __unwrap_iter_string_ptr_ptr_9ad2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_string_ptr_string_ptr(
    __first: *mut string,
    __last: *mut string,
) -> pair_string_ptr_string_ptr {
    pair_string_ptr_string_ptr::__Cr_new_string_ptr_string_ptr_0_string_ptr_ref_string_ptr_ref_155_7a33d(
        __unwrap_iter_string_ptr_8fdb(__first),
        __unwrap_iter_string_ptr_8fdb(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_1e64(
    __first: *const *mut Binding_LocalLabel,
    __last: *const *mut Binding_LocalLabel,
) -> pair_fb50 {
    pair_fb50::new_bd87(__unwrap_iter_42d1(__first), __unwrap_iter_42d1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0cd0(__first: *mut *mut *mut Block, __last: *mut *mut *mut Block) -> pair_5f4b {
    pair_5f4b::new_b32b(__unwrap_iter_4cc3(__first), __unwrap_iter_4cc3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Block_ptr_ptr_Block_ptr_ptr(
    __first: *mut *mut Block,
    __last: *mut *mut Block,
) -> pair_Block_ptr_ptr_Block_ptr_ptr {
    pair_Block_ptr_ptr_Block_ptr_ptr::new_Block_ptr_ptr_Block_ptr_ptr_0(
        __unwrap_iter_Block_ptr_ptr_26c3(__first),
        __unwrap_iter_Block_ptr_ptr_26c3(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_fd50(__first: *const *mut Block, __last: *const *mut Block) -> pair_ef85 {
    pair_ef85::new_047f(__unwrap_iter_fc41(__first), __unwrap_iter_fc41(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b982(__first: *const *mut Declarable, __last: *const *mut Declarable) -> pair_9ff0 {
    pair_9ff0::new_60c0(__unwrap_iter_6b9d(__first), __unwrap_iter_6b9d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0ed1(__first: *mut *mut Declaration, __last: *mut *mut Declaration) -> pair_fc89 {
    pair_fc89::new_ae47(__unwrap_iter_eac9(__first), __unwrap_iter_eac9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3975(__first: *const *mut Declaration, __last: *const *mut Declaration) -> pair_a085 {
    pair_a085::new_b1ee(__unwrap_iter_0bce(__first), __unwrap_iter_0bce(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2044(__first: *const *mut Expression, __last: *const *mut Expression) -> pair_4ab9 {
    pair_4ab9::new_7872(__unwrap_iter_5e6b(__first), __unwrap_iter_5e6b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Field_ptr_Field_ptr(__first: *mut Field, __last: *mut Field) -> pair_Field_ptr_Field_ptr {
    pair_Field_ptr_Field_ptr::new_Field_ptr_Field_ptr_0(
        __unwrap_iter_Field_ptr_44fe(__first),
        __unwrap_iter_Field_ptr_44fe(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_80fd(__first: *mut *mut Identifier, __last: *mut *mut Identifier) -> pair_6343 {
    pair_6343::new_57b0(__unwrap_iter_5050(__first), __unwrap_iter_5050(__last))
}

#[inline]
pub unsafe fn __unwrap_range_edfc(__first: *const *mut Identifier, __last: *const *mut Identifier) -> pair_ddbf {
    pair_ddbf::new_f724(__unwrap_iter_feb9(__first), __unwrap_iter_feb9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Instruction_ptr_Instruction_ptr(
    __first: *mut Instruction,
    __last: *mut Instruction,
) -> pair_Instruction_ptr_Instruction_ptr {
    pair_Instruction_ptr_Instruction_ptr::new_Instruction_ptr_6e5c(
        __unwrap_iter_Instruction_ptr_c4c1(__first),
        __unwrap_iter_Instruction_ptr_c4c1(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_3f21(__first: *const *mut Statement, __last: *const *mut Statement) -> pair_f071 {
    pair_f071::new_fb92(__unwrap_iter_ff39(__first), __unwrap_iter_ff39(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b248(__first: *const *mut Symbol, __last: *const *mut Symbol) -> pair_8f2c {
    pair_8f2c::new_3236(__unwrap_iter_1c0a(__first), __unwrap_iter_1c0a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_TypeChecker_ptr_TypeChecker_ptr(
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
) -> pair_TypeChecker_ptr_TypeChecker_ptr {
    pair_TypeChecker_ptr_TypeChecker_ptr::new_TypeChecker_ptr_42d8(
        __unwrap_iter_TypeChecker_ptr_e456(__first),
        __unwrap_iter_TypeChecker_ptr_e456(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_52ef(
    __first: *const *mut TypeExpression,
    __last: *const *mut TypeExpression,
) -> pair_7ef4 {
    pair_7ef4::new_e890(__unwrap_iter_b6cf(__first), __unwrap_iter_b6cf(__last))
}

#[inline]
pub unsafe fn __unwrap_range_VisitResult_ptr_VisitResult_ptr(
    __first: *mut VisitResult,
    __last: *mut VisitResult,
) -> pair_VisitResult_ptr_VisitResult_ptr {
    pair_VisitResult_ptr_VisitResult_ptr::new_VisitResult_ptr_71b3(
        __unwrap_iter_VisitResult_ptr_108b(__first),
        __unwrap_iter_VisitResult_ptr_108b(__last),
    )
}

#[inline]
pub unsafe fn __rewrap_range_14e0(
    __orig_iter: *mut *const JsonObject,
    __iter: *mut *const JsonObject,
) -> *mut *const JsonObject {
    __rewrap_iter_0dca(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_393d(
    __orig_iter: *const *const JsonObject,
    __iter: *const *const JsonObject,
) -> *const *const JsonObject {
    __rewrap_iter_c3ca(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_string_ptr_f758(__orig_iter: *const string, __iter: *const string) -> *const string {
    __rewrap_iter_const_string_ptr_9c5b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d982(
    __orig_iter: *const ClassFieldExpression,
    __iter: *const ClassFieldExpression,
) -> *const ClassFieldExpression {
    __rewrap_iter_33d2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1eb9(
    __orig_iter: *const ConditionalAnnotation,
    __iter: *const ConditionalAnnotation,
) -> *const ConditionalAnnotation {
    __rewrap_iter_bcb3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_b7f1(
    __orig_iter: *const DefinitionLocation,
    __iter: *const DefinitionLocation,
) -> *const DefinitionLocation {
    __rewrap_iter_706f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ed4f(
    __orig_iter: *mut *const ExternMacro,
    __iter: *mut *const ExternMacro,
) -> *mut *const ExternMacro {
    __rewrap_iter_8c2a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_dec2(
    __orig_iter: *const GenericParameter,
    __iter: *const GenericParameter,
) -> *const GenericParameter {
    __rewrap_iter_bca0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ce4a(__orig_iter: *const SourceId, __iter: *const SourceId) -> *const SourceId {
    __rewrap_iter_af6c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Type_ptr_ptr_6746(
    __orig_iter: *mut *const Type,
    __iter: *mut *const Type,
) -> *mut *const Type {
    __rewrap_iter_Type_ptr_ptr_4b5a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4790(__orig_iter: *const *const Type, __iter: *const *const Type) -> *const *const Type {
    __rewrap_iter_0f3d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_36f1(
    __orig_iter: __wrap_iter_ExternMacro_ptr_ptr,
    __iter: *mut *const ExternMacro,
) -> __wrap_iter_ExternMacro_ptr_ptr {
    __rewrap_iter_141f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ccb9(
    __orig_iter: __wrap_iter_const_Field_ptr,
    __iter: *const Field,
) -> __wrap_iter_const_Field_ptr {
    __rewrap_iter_3158(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2990(
    __orig_iter: __wrap_iter_Declaration_ptr_ptr,
    __iter: *mut *mut Declaration,
) -> __wrap_iter_Declaration_ptr_ptr {
    __rewrap_iter_c170(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9c8f(
    __orig_iter: __wrap_iter_Instruction_ptr,
    __iter: *mut Instruction,
) -> __wrap_iter_Instruction_ptr {
    __rewrap_iter_f87a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_f977(
    __orig_iter: __wrap_iter_TypeChecker_ptr,
    __iter: *mut TypeChecker,
) -> __wrap_iter_TypeChecker_ptr {
    __rewrap_iter_94b5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bb83(
    __orig_iter: __wrap_iter_VisitResult_ptr,
    __iter: *mut VisitResult,
) -> __wrap_iter_VisitResult_ptr {
    __rewrap_iter_f37e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3a2b(
    __orig_iter: reverse_iterator_ExternMacro_ptr_ptr,
    __iter: reverse_iterator_ExternMacro_ptr_ptr,
) -> reverse_iterator_ExternMacro_ptr_ptr {
    __rewrap_iter_0b1c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_610b(
    __orig_iter: reverse_iterator___wrap_iter_string_ptr,
    __iter: reverse_iterator___wrap_iter_string_ptr,
) -> reverse_iterator___wrap_iter_string_ptr {
    __rewrap_iter_c15f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_string_ptr_ptr_981a(
    __orig_iter: *mut *mut string,
    __iter: *mut *mut string,
) -> *mut *mut string {
    __rewrap_iter_string_ptr_ptr_3d28(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_string_ptr_string_ptr_string_ptr(
    __orig_iter: *mut string,
    __iter: *mut string,
) -> *mut string {
    __rewrap_iter_string_ptr_e357(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_88c9(
    __orig_iter: *const *mut Binding_LocalLabel,
    __iter: *const *mut Binding_LocalLabel,
) -> *const *mut Binding_LocalLabel {
    __rewrap_iter_92d3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2f2d(
    __orig_iter: *mut *mut *mut Block,
    __iter: *mut *mut *mut Block,
) -> *mut *mut *mut Block {
    __rewrap_iter_51a6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Block_ptr_ptr_a4e4(
    __orig_iter: *mut *mut Block,
    __iter: *mut *mut Block,
) -> *mut *mut Block {
    __rewrap_iter_Block_ptr_ptr_f1a4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c7ae(__orig_iter: *const *mut Block, __iter: *const *mut Block) -> *const *mut Block {
    __rewrap_iter_a34a(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_929c(
    __orig_iter: *const *mut Declarable,
    __iter: *const *mut Declarable,
) -> *const *mut Declarable {
    __rewrap_iter_9b60(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_66bd(
    __orig_iter: *mut *mut Declaration,
    __iter: *mut *mut Declaration,
) -> *mut *mut Declaration {
    __rewrap_iter_4007(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6d12(
    __orig_iter: *const *mut Declaration,
    __iter: *const *mut Declaration,
) -> *const *mut Declaration {
    __rewrap_iter_3813(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6e84(
    __orig_iter: *const *mut Expression,
    __iter: *const *mut Expression,
) -> *const *mut Expression {
    __rewrap_iter_dd2f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Field_ptr_Field_ptr_Field_ptr(__orig_iter: *mut Field, __iter: *mut Field) -> *mut Field {
    __rewrap_iter_Field_ptr_1311(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9cb1(
    __orig_iter: *mut *mut Identifier,
    __iter: *mut *mut Identifier,
) -> *mut *mut Identifier {
    __rewrap_iter_3f03(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9d96(
    __orig_iter: *const *mut Identifier,
    __iter: *const *mut Identifier,
) -> *const *mut Identifier {
    __rewrap_iter_61fa(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Instruction_ptr_c500(
    __orig_iter: *mut Instruction,
    __iter: *mut Instruction,
) -> *mut Instruction {
    __rewrap_iter_Instruction_ptr_91d3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c4d4(
    __orig_iter: *const *mut Statement,
    __iter: *const *mut Statement,
) -> *const *mut Statement {
    __rewrap_iter_a376(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1f88(__orig_iter: *const *mut Symbol, __iter: *const *mut Symbol) -> *const *mut Symbol {
    __rewrap_iter_3d07(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_TypeChecker_ptr_51fe(
    __orig_iter: *mut TypeChecker,
    __iter: *mut TypeChecker,
) -> *mut TypeChecker {
    __rewrap_iter_TypeChecker_ptr_79cc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8419(
    __orig_iter: *const *mut TypeExpression,
    __iter: *const *mut TypeExpression,
) -> *const *mut TypeExpression {
    __rewrap_iter_3e13(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_VisitResult_ptr_656e(
    __orig_iter: *mut VisitResult,
    __iter: *mut VisitResult,
) -> *mut VisitResult {
    __rewrap_iter_VisitResult_ptr_5113(__orig_iter, __iter)
}
