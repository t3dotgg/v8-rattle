// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__functional::identity::__identity;
use crate::lib::__ostream::basic_ostream::ostream;
use crate::lib::__type_traits::invoke::__invoke_void_return_wrapper_void_1;
use crate::lib::string::string;
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::cfg::{Block, CfgAssembler_OptimizeCfg_Lambda};
use crate::src::torque::copies::lib::__algorithm::find::{
    __find_generic_Type_ptr_ptr_740c_Lambda, __find_generic_const_i8_ptr_ptr_09ec_Lambda,
    __find_generic_const_i8_ptr_ptr_62c5_Lambda,
};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_b7f8, HashKey_hash_Item_Item_0_8,
};
use crate::src::torque::declarable::{ExternMacro, Macro, Method};
use crate::src::torque::implementation_visitor::{
    ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda, ImplementationVisitor_GenerateArrayLength_Lambda,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda, ImplementationVisitor_Visit_Lambda,
    LocationReference, ReportAllUnusedMacros_Lambda,
};
use crate::src::torque::layout_loader::ExpressionKey_Lambda;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::rust_generator::{NameOverloads_Lambda_1469, NameOverloads_Lambda_1474, NameOverloads_Lambda_1489};
use crate::src::torque::torque_parser::MakeClassDeclaration_Lambda;
use crate::src::torque::types::{AggregateType_Methods_Lambda, Type};
use crate::src::torque::utils::ContainsUpperCase_Lambda;

#[inline]
pub unsafe fn __invoke_Lambda_ref_Block_ptr_ref(
    __args: *mut CfgAssembler_OptimizeCfg_Lambda,
    __args_2: *mut Block,
) -> bool {
    CfgAssembler_OptimizeCfg_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref(
    ret: *mut LocationReference,
    __args: *mut ImplementationVisitor_GenerateArrayLength_Lambda,
) {
    rt::ok!(ImplementationVisitor_GenerateArrayLength_Lambda::call(ret, __args));
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f554(
    __args: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_1cc30(
    __args: *mut ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    rt::ok!(ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda::call(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_81919(
    __args: *mut ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    rt::ok!(ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda::call(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_f7267(
    __args: *mut ImplementationVisitor_Visit_Lambda,
    __args_2: *mut ostream,
) {
    rt::ok!(ImplementationVisitor_Visit_Lambda::call(__args, __args_2));
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_8834e(
    __args: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    __args_2: *mut ostream,
) {
    ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_4d6f(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_64c37(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    __args_2: *mut ostream,
) {
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_ref(__args: *mut ReportAllUnusedMacros_Lambda, __args_2: *mut string) -> bool {
    ReportAllUnusedMacros_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3e25d(
    __args: *mut ExpressionKey_Lambda,
    __args_2: i8,
) -> bool {
    ExpressionKey_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_e4812(
    __args: *mut NameOverloads_Lambda_1469,
    __args_2: *const ExternMacro,
) -> bool {
    NameOverloads_Lambda_1469::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_55d3(
    __args: *mut NameOverloads_Lambda_1474,
    __args_2: *const ExternMacro,
    __args_3: *const ExternMacro,
) -> bool {
    NameOverloads_Lambda_1474::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9158(
    __args: *mut NameOverloads_Lambda_1474,
    __args_2: *const ExternMacro,
    __args_3: *const ExternMacro,
) -> bool {
    NameOverloads_Lambda_1474::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_ef558(
    __args: *mut NameOverloads_Lambda_1489,
    __args_2: *const ExternMacro,
) -> bool {
    NameOverloads_Lambda_1489::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1139(
    __args: *mut MakeClassDeclaration_Lambda,
    __args_2: *mut ClassFieldExpression,
) -> bool {
    rt::ok!(MakeClassDeclaration_Lambda::call(__args, __args_2))
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Method_ptr_ref(
    __args: *mut AggregateType_Methods_Lambda,
    __args_2: *mut Method,
) -> bool {
    AggregateType_Methods_Lambda::call(__args, __args_2 as *mut Macro)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_4467d(
    __args: *mut ContainsUpperCase_Lambda,
    __args_2: i8,
) -> i32 {
    ContainsUpperCase_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_7e239(
    __args: *mut __find_generic_const_i8_ptr_ptr_09ec_Lambda,
    __args_2: *const i8,
) -> bool {
    __find_generic_const_i8_ptr_ptr_09ec_Lambda::call_i8_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_01107(
    __args: *mut __find_generic_const_i8_ptr_ptr_62c5_Lambda,
    __args_2: *const i8,
) -> bool {
    __find_generic_const_i8_ptr_ptr_62c5_Lambda::call_i8_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Type_ptr_ref(
    __args: *mut __find_generic_Type_ptr_ptr_740c_Lambda,
    __args_2: *const Type,
) -> bool {
    __find_generic_Type_ptr_ptr_740c_Lambda::call_Type_ptr_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ab4e(__args: *mut HashKey_b7f8, __args_2: usize) -> usize {
    HashKey_b7f8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_40a6(__args: *mut HashKey_hash_Item_Item_0_8, __args_2: usize) -> usize {
    HashKey_hash_Item_Item_0_8::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_c4e6(__args: __equal_to, __args_2: *const Type, __args_3: *const Type) -> bool {
    __args.call_const_Type_ptr_const_Type_ptr(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___identity_ref_i8_ptr_ref(__args: __identity, __args_2: *const *const i8) -> *const *const i8 {
    __args.__Cr_call_i8_ptr_ref_i8_ptr_ref_const_29_c4755(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_8643(
    __args: __identity,
    __args_2: *mut *const ExternMacro,
) -> *mut *const ExternMacro {
    __args.call_ExternMacro_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_Type_ptr_ref___identity_ref_Type_ptr_ref_88_6f6fd(
    __args: __identity,
    __args_2: *mut *const Type,
) -> *mut *const Type {
    __args.__Cr_call_Type_ptr_ref_Type_ptr_ref_const_29_40e69(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_Type_ptr_ref___identity_ref_Type_ptr_ref_88_b9a75(
    __args: __identity,
    __args_2: *const *const Type,
) -> *const *const Type {
    __args.__Cr_call_Type_ptr_ref_Type_ptr_ref_const_29_1dd38(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_string_ref(__args: __identity, __args_2: *mut string) -> *mut string {
    __args.__Cr_call_string_ref_string_ref_const_29_d50b8(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_usize_ref(__args: __identity, __args_2: *mut usize) -> *mut usize {
    __args.__Cr_call_usize_ref_usize_ref_const_29_44178(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Block_ptr_ref(__args: __identity, __args_2: *mut *mut Block) -> *mut *mut Block {
    __args.__Cr_call_Block_ptr_ref_Block_ptr_ref_const_29_77e56(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_a088(
    __args: __identity,
    __args_2: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    __args.call_ClassFieldExpression_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_Method_ptr_ref(
    __args: __identity,
    __args_2: *const *mut Method,
) -> *const *mut Method {
    __args.call_Method_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke_fn_ref_JsonValue(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: *mut JsonValue) {
    {
        rt::temp!(t_1, JsonValue);
        rt::known(__args)({
            JsonValue::ctor_JsonValue_ref(t_1.p(), __args_2);
            t_1.live()
        });
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_LocationReference_0 {
    pub _empty: u8,
}

impl __invoke_void_return_wrapper_LocationReference_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref(
        ret: *mut LocationReference,
        __args: *mut ImplementationVisitor_GenerateArrayLength_Lambda,
    ) {
        rt::ok!(__invoke_Lambda_ref(ret, __args));
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_2ea7(
        __args: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
        __args_2: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        __invoke_Lambda_ref_f554(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_58b4d(
        __args: *mut ImplementationVisitor_Visit_Lambda,
        __args_2: *mut ostream,
    ) {
        rt::ok!(__Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_f7267(__args, __args_2));
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_7d9c9(
        __args: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
        __args_2: *mut ostream,
    ) {
        __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_8834e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_1a78(
        __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
        __args_2: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        __invoke_Lambda_ref_4d6f(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_44257(
        __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
        __args_2: *mut ostream,
    ) {
        __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_64c37(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_fn_ref_JsonValue(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: *mut JsonValue) {
        __invoke_fn_ref_JsonValue(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_LocationReference_Lambda_ref(
    ret: *mut LocationReference,
    __args: *mut ImplementationVisitor_GenerateArrayLength_Lambda,
) {
    rt::ok!(__invoke_void_return_wrapper_LocationReference_0::__call_Lambda_ref(ret, __args));
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_213f(
    __args: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_2ea7(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_a01bb(
    __args: *mut ImplementationVisitor_Visit_Lambda,
    __args_2: *mut ostream,
) {
    rt::ok!(__invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_58b4d(
        __args, __args_2
    ));
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_4c756(
    __args: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    __args_2: *mut ostream,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_7d9c9(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_3361(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4503,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_1a78(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_6bbdb(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    __args_2: *mut ostream,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_44257(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_fn_ref_JsonValue(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: *mut JsonValue) {
    __invoke_void_return_wrapper_void_1::__call_fn_ref_JsonValue(__args, __args_2);
}
