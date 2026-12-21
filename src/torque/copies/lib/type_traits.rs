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

use crate::lib::ostream::ostream;
use crate::lib::string::string;
use crate::lib::type_traits::{InvokeVoidReturnWrapperVoid, __invoke_void_return_wrapper};
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::cfg::{Block, OptimizeCfgClosure};
use crate::src::torque::declarable::{ExternMacro, Method};
use crate::src::torque::implementation_visitor::{
    GenerateArrayLengthClosure, GenerateMacroFunctionDeclarationClosure,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure,
    ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2, LocationReference, LookupCallableClosureDeclarable,
    LookupCallableClosureMethod, ReportAllUnusedMacrosClosure, VisitClosure, WriteFieldOffsetGetterClosure,
};
use crate::src::torque::layout_loader::ExpressionKeyClosure;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::rust_generator::{NameOverloadsClosure_3, NameOverloadsClosure_4};
use crate::src::torque::torque_parser::MakeClassDeclarationClosure;
use crate::src::torque::types::MethodsClosure;
use crate::src::torque::utils::ContainsUpperCaseClosure;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn __invoke_optimize_cfg_closure(__args: Ptr<OptimizeCfgClosure>, __args_2: Ptr<Block>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_generate_array_length_closure(
    ret: Ptr<LocationReference>,
    __args: Ptr<GenerateArrayLengthClosure>,
) {
    rt::ok!(__args.call(ret));
}

#[inline]
pub unsafe fn __invoke_generate_macro_function_declaration_closure(
    __args: Ptr<GenerateMacroFunctionDeclarationClosure>,
    __args_2: Ptr<ostream>,
    __args_3: usize,
    __args_4: usize,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_lookup_callable_closure(
    __args: Ptr<LookupCallableClosureMethod>,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    rt::ok!(__args.call(__args_2, __args_3))
}

#[inline]
pub unsafe fn __invoke_lookup_callable_closure_2(
    __args: Ptr<LookupCallableClosureDeclarable>,
    __args_2: usize,
    __args_3: usize,
) -> bool {
    rt::ok!(__args.call(__args_2, __args_3))
}

#[inline]
pub unsafe fn __invoke_visit_closure(__args: Ptr<VisitClosure>, __args_2: Ptr<ostream>) {
    rt::ok!(__args.call(__args_2));
}

#[inline]
pub unsafe fn __invoke_write_field_offset_getter_closure(
    __args: Ptr<WriteFieldOffsetGetterClosure>,
    __args_2: Ptr<ostream>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_generate_exported_macros_assembler_closure_usize(
    __args: Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure>,
    __args_2: Ptr<ostream>,
    __args_3: usize,
    __args_4: usize,
) {
    __args.call(__args_2, __args_3, __args_4);
}

#[inline]
pub unsafe fn __invoke_generate_exported_macros_assembler_closure_generate_exported_macros_assembler_closure(
    __args: Ptr<ImplementationVisitorGenerateExportedMacrosAssemblerClosure_2>,
    __args_2: Ptr<ostream>,
) {
    __args.call(__args_2);
}

#[inline]
pub unsafe fn __invoke_report_all_unused_macros_closure(
    __args: Ptr<ReportAllUnusedMacrosClosure>,
    __args_2: Ptr<string>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_expression_key_closure(__args: Ptr<ExpressionKeyClosure>, __args_2: i8) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_name_overloads_closure(__args: Ptr<NameOverloadsClosure_3>, __args_2: Ptr<ExternMacro>) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_name_overloads_closure_2(
    __args: Ptr<NameOverloadsClosure_4>,
    __args_2: Ptr<ExternMacro>,
) -> bool {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_make_class_declaration_closure(
    __args: Ptr<MakeClassDeclarationClosure>,
    __args_2: Ptr<ClassFieldExpression>,
) -> bool {
    rt::ok!(__args.call(__args_2))
}

#[inline]
pub unsafe fn __invoke_methods_closure(__args: Ptr<MethodsClosure>, __args_2: Ptr<Method>) -> bool {
    __args.call(__args_2.cast())
}

#[inline]
pub unsafe fn __invoke_contains_upper_case_closure(__args: Ptr<ContainsUpperCaseClosure>, __args_2: i8) -> i32 {
    __args.call(__args_2)
}

#[inline]
pub unsafe fn __invoke_fn(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: Ptr<JsonValue>) {
    rt::known(__args)(Ptr::to(&mut rt::scoped(JsonValue::new_move(__args_2)).0).raw());
}

impl __invoke_void_return_wrapper<LocationReference> {
    #[inline]
    pub unsafe fn __call(ret: Ptr<LocationReference>, __args: Ptr<GenerateArrayLengthClosure>) {
        rt::ok!(__invoke_generate_array_length_closure(ret, __args));
    }
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_visit_closure(__args: Ptr<VisitClosure>, __args_2: Ptr<ostream>) {
        rt::ok!(__invoke_visit_closure(__args, __args_2));
    }
}

#[inline]
pub unsafe fn __invoke_r_location_reference(ret: Ptr<LocationReference>, __args: Ptr<GenerateArrayLengthClosure>) {
    rt::ok!(__invoke_void_return_wrapper::<LocationReference>::__call(ret, __args));
}

#[inline]
pub unsafe fn __invoke_r_void(__args: Ptr<VisitClosure>, __args_2: Ptr<ostream>) {
    rt::ok!(InvokeVoidReturnWrapperVoid::__call_visit_closure(__args, __args_2));
}
