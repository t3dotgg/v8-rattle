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

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::find::{
    __find_generic_const_i8_ptr_ptr_09ec_Lambda, __find_generic_const_i8_ptr_ptr_62c5_Lambda,
};
use crate::lib::__type_traits::invoke::{__invoke_void_return_wrapper, __invoke_void_return_wrapper_void_1};
use crate::lib::string::basic_string;
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::cfg::{Block, CfgAssembler_OptimizeCfg_Lambda};
use crate::src::torque::declarable::{ExternMacro, Macro, Method};
use crate::src::torque::implementation_visitor::{
    ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda, ImplementationVisitor_GenerateArrayLength_Lambda,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
    ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda, ImplementationVisitor_Visit_Lambda,
    LocationReference, ReportAllUnusedMacros_Lambda,
};
use crate::src::torque::layout_loader::ExpressionKey_Lambda;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::rust_generator::{NameOverloads_Lambda_1469, NameOverloads_Lambda_1489};
use crate::src::torque::torque_parser::MakeClassDeclaration_Lambda;
use crate::src::torque::types::{AggregateType_Methods_Lambda, Type};
use crate::src::torque::utils::ContainsUpperCase_Lambda;
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{
    HashKey_b7f8, HashKey_hash_Item_Item_0_8,
};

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
pub unsafe fn __invoke_Lambda_ref_af3a(
    __args: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_86d41(
    __args: *mut ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    rt::ok!(ImplementationVisitor_LookupCallable_vector_Method_ptr_Lambda::call(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_usize_ref_usize_ref_Lambda_ref_usize_ref_usize_ref_88_3812c(
    __args: *mut ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    rt::ok!(ImplementationVisitor_LookupCallable_vector_Declarable_ptr_Lambda::call(__args, __args_2, __args_3))
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_134e5(
    __args: *mut ImplementationVisitor_Visit_Lambda,
    __args_2: *mut ostream,
) {
    rt::ok!(ImplementationVisitor_Visit_Lambda::call(__args, __args_2));
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_5c44d(
    __args: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    __args_2: *mut ostream,
) {
    ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1945(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519::call(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_f3235(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
    __args_2: *mut ostream,
) {
    ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_string_ref(
    __args: *mut ReportAllUnusedMacros_Lambda,
    __args_2: *mut basic_string<i8>,
) -> bool {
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
    __find_generic_const_i8_ptr_ptr_09ec_Lambda::__Cr_call_i8_ptr_ref_i8_ptr_ref_const_55_29f4c(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_01107(
    __args: *mut __find_generic_const_i8_ptr_ptr_62c5_Lambda,
    __args_2: *const i8,
) -> bool {
    __find_generic_const_i8_ptr_ptr_62c5_Lambda::__Cr_call_i8_ptr_ref_i8_ptr_ref_const_55_43c67(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_ab4e(__args: *mut HashKey_b7f8, __args_2: usize) -> usize {
    HashKey_b7f8::container_internal_call_usize_const_2b737(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_40a6(__args: *mut HashKey_hash_Item_Item_0_8, __args_2: usize) -> usize {
    HashKey_hash_Item_Item_0_8::container_internal_call_usize_const_841ea(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_c4e6(__args: __equal_to, __args_2: *const Type, __args_3: *const Type) -> bool {
    __args.call_const_Type_ptr_const_Type_ptr(__args_2, __args_3)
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

impl __invoke_void_return_wrapper<LocationReference> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_52ae2(
        ret: *mut LocationReference,
        __args: *mut ImplementationVisitor_GenerateArrayLength_Lambda,
    ) {
        rt::ok!(__invoke_Lambda_ref(ret, __args));
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_8ba7(
        __args: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
        __args_2: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        __invoke_Lambda_ref_af3a(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_3067f(
        __args: *mut ImplementationVisitor_Visit_Lambda,
        __args_2: *mut ostream,
    ) {
        rt::ok!(__Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_134e5(__args, __args_2));
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_fa767(
        __args: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
        __args_2: *mut ostream,
    ) {
        __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_5c44d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_6af7(
        __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
        __args_2: *mut ostream,
        __args_3: usize,
        __args_4: usize,
    ) {
        __invoke_Lambda_ref_1945(__args, __args_2, __args_3, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_f5254(
        __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
        __args_2: *mut ostream,
    ) {
        __Cr___invoke_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_88_f3235(__args, __args_2);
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
    rt::ok!(__invoke_void_return_wrapper::<LocationReference>::__Cr___call_Lambda_ref_Lambda_ref_341_52ae2(
        ret, __args
    ));
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_a515(
    __args: *mut ImplementationVisitor_GenerateMacroFunctionDeclaration_Lambda,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8ba7(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_8e48b(
    __args: *mut ImplementationVisitor_Visit_Lambda,
    __args_2: *mut ostream,
) {
    rt::ok!(__invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_3067f(
        __args, __args_2
    ));
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_b466c(
    __args: *mut ClassFieldOffsetGenerator_WriteFieldOffsetGetter_Lambda,
    __args_2: *mut ostream,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_fa767(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_61be(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4519,
    __args_2: *mut ostream,
    __args_3: usize,
    __args_4: usize,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_6af7(__args, __args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_355_cf8a1(
    __args: *mut ImplementationVisitor_GenerateExportedMacrosAssembler_Lambda_4535,
    __args_2: *mut ostream,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_ostream_ref_Lambda_ref_ostream_ref_349_f5254(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_fn_ref_JsonValue(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: *mut JsonValue) {
    __invoke_void_return_wrapper_void_1::__call_fn_ref_JsonValue(__args, __args_2);
}
