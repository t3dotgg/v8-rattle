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

use crate::include::v8_local_handle::{Local_Context, Local_Message, MaybeLocal_Value};
use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__functional::identity::__identity;
use crate::lib::__type_traits::invoke::{__invoke_void_return_wrapper_bool_0, __invoke_void_return_wrapper_void_1};
use crate::lib::string::string;
use crate::src::builtins::copies::lib::__type_traits::invoke::__invoke_void_return_wrapper_TNode_Smi_0;
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_NameDictionary, TNode_OrderedHashMap, TNode_OrderedHashSet, TNode_OrderedNameDictionary,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{TNode_IntPtrT, TNode_JSAny, TNode_Object, TNode_Smi};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver_Observation, ObservableNodeState};
use crate::src::copies::lib::__type_traits::invoke::{
    __invoke_void_return_wrapper_f32_0, __invoke_void_return_wrapper_f64_0, __invoke_void_return_wrapper_usize_0,
    __invoke_void_return_wrapper_void_ptr_0,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    Handle_NameDictionary, Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_OrderedNameDictionary,
};
use crate::test_::cctest::test_api::{
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102, TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123, TestFastApiCallsString_Lambda_30934,
    TestFastApiCallsString_Lambda_30936, TestFastApiCallsString_Lambda_30937, TestFastApiCallsString_Lambda_30939,
    TestFastApiCallsString_Lambda_30941, TestFastApiCallsString_Lambda_30943, TestFastApiCallsString_Lambda_30945,
    TestFastApiCallsString_Lambda_30947, TestFastApiCallsString_Lambda_30949, TestFastApiCallsString_Lambda_30952,
    TestFastApiCallsString_Lambda_30954, TestFastApiCallsString_Lambda_30956, TestFastApiCallsString_Lambda_30958,
    TestFastApiCallsString_Lambda_30960, TestFastApiCallsString_Lambda_30962, TestFastApiCallsString_Lambda_30964,
    TestFastApiCallsString_Lambda_30966, TestFastApiCallsString_Lambda_30968, TestFastApiCallsString_Lambda_30970,
    TestFastApiCallsString_Lambda_30975, TestFastApiCallsString_Lambda_30979, TestFastApiCallsString_Lambda_30983,
    TestFastApiCallsString_Lambda_30989, TestFastApiCallsString_Lambda_30993, TestFastApiCallsString_Lambda_30997,
    TestFastApiCallsString_Lambda_31002, TestFastApiCallsString_Lambda_31006, TestFastApiCallsString_Lambda_31010,
    TestFastApiCallsString_Lambda_31016, TestFastApiCallsString_Lambda_31020, TestFastApiCallsString_Lambda_31024,
    TestMessageGetEndColumn_Lambda, TestMessageGetEndPosition_Lambda, TestMessageGetLineNumber_Lambda,
    TestMessageGetSourceLine_Lambda, TestMessageGetSource_Lambda, TestMessageGetStartColumn_Lambda,
    TestMessageGetStartPosition_Lambda,
};
use crate::test_::cctest::test_code_stub_assembler::{
    CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda, TestAllocateNameDictionary_Lambda_2159,
    TestAllocateNameDictionary_Lambda_2162, TestAllocateOrderedHashMap_Lambda_2192,
    TestAllocateOrderedHashMap_Lambda_2195, TestAllocateOrderedHashSet_Lambda_2180,
    TestAllocateOrderedHashSet_Lambda_2183, TestAllocateOrderedNameDictionary_Lambda_2169,
    TestAllocateOrderedNameDictionary_Lambda_2172, TestArgumentsForEach_Lambda,
};
use crate::test_::cctest::test_disasm_regex_helper::{
    RegexParser, RegexParser_ProcessSymbol_Lambda, RegexParser_SymbolVectorElem, TestRegexParserMultiLines_Lambda_261,
    TestRegexParserMultiLines_Lambda_272, TestRegexParserMultiLines_Lambda_285, TestRegexParserSingleLines_Lambda_146,
    TestRegexParserSingleLines_Lambda_153, TestRegexParserSingleLines_Lambda_173,
    TestRegexParserSingleLines_Lambda_180, TestRegexParserSingleLines_Lambda_187,
    TestRegexParserSingleLines_Lambda_195, TestRegexParserSingleLines_Lambda_203,
    TestRegexParserSingleLines_Lambda_211, TestRegexParserSingleLines_Lambda_219,
    TestRegexParserSingleLines_Lambda_229, TestRegexParserSingleLines_Lambda_236,
    TestRegexParserSingleLines_Lambda_244,
};
use crate::test_::cctest::test_js_to_wasm::{
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
};
use crate::test_::cctest::torque::test_torque::TestTestRunLazyTwice_Lambda;
use crate::test_::shared::copies::lib::__type_traits::invoke::{
    __invoke_void_return_wrapper_MaybeLocal_Value_0, __invoke_void_return_wrapper_Observation_0,
    __invoke_void_return_wrapper_i32_0, __invoke_void_return_wrapper_isize_0, __invoke_void_return_wrapper_u32_0,
};

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_61f4f(
    __args: *mut TestFastApiCallsString_Lambda_30934,
) -> *mut rt::c_void {
    TestFastApiCallsString_Lambda_30934::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_84f7d(__args: *mut TestFastApiCallsString_Lambda_30936) -> bool {
    TestFastApiCallsString_Lambda_30936::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4e35d(__args: *mut TestFastApiCallsString_Lambda_30937) -> bool {
    TestFastApiCallsString_Lambda_30937::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_fcc9b(__args: *mut TestFastApiCallsString_Lambda_30939) -> i32 {
    TestFastApiCallsString_Lambda_30939::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f2b15(__args: *mut TestFastApiCallsString_Lambda_30941) -> i32 {
    TestFastApiCallsString_Lambda_30941::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_cde84(__args: *mut TestFastApiCallsString_Lambda_30943) -> i32 {
    TestFastApiCallsString_Lambda_30943::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_55c5a(__args: *mut TestFastApiCallsString_Lambda_30945) -> i32 {
    TestFastApiCallsString_Lambda_30945::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c0728(__args: *mut TestFastApiCallsString_Lambda_30947) -> u32 {
    TestFastApiCallsString_Lambda_30947::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0398c(__args: *mut TestFastApiCallsString_Lambda_30949) -> u32 {
    TestFastApiCallsString_Lambda_30949::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_946b0(__args: *mut TestFastApiCallsString_Lambda_30952) -> i32 {
    TestFastApiCallsString_Lambda_30952::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9f9c2(__args: *mut TestFastApiCallsString_Lambda_30954) -> f32 {
    TestFastApiCallsString_Lambda_30954::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_84068(__args: *mut TestFastApiCallsString_Lambda_30956) -> f32 {
    TestFastApiCallsString_Lambda_30956::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_7ad49(__args: *mut TestFastApiCallsString_Lambda_30958) -> f32 {
    TestFastApiCallsString_Lambda_30958::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9c164(__args: *mut TestFastApiCallsString_Lambda_30960) -> f32 {
    TestFastApiCallsString_Lambda_30960::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_df66e(__args: *mut TestFastApiCallsString_Lambda_30962) -> i32 {
    TestFastApiCallsString_Lambda_30962::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_4537c(__args: *mut TestFastApiCallsString_Lambda_30964) -> f64 {
    TestFastApiCallsString_Lambda_30964::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_9bb13(__args: *mut TestFastApiCallsString_Lambda_30966) -> f64 {
    TestFastApiCallsString_Lambda_30966::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_0f813(__args: *mut TestFastApiCallsString_Lambda_30968) -> f64 {
    TestFastApiCallsString_Lambda_30968::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_92111(__args: *mut TestFastApiCallsString_Lambda_30970) -> f64 {
    TestFastApiCallsString_Lambda_30970::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_d6a71(__args: *mut TestFastApiCallsString_Lambda_30975) -> i32 {
    TestFastApiCallsString_Lambda_30975::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c2162(__args: *mut TestFastApiCallsString_Lambda_30979) -> isize {
    TestFastApiCallsString_Lambda_30979::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f2681(__args: *mut TestFastApiCallsString_Lambda_30983) -> isize {
    TestFastApiCallsString_Lambda_30983::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_c151e(__args: *mut TestFastApiCallsString_Lambda_30989) -> i32 {
    TestFastApiCallsString_Lambda_30989::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_376f3(__args: *mut TestFastApiCallsString_Lambda_30993) -> isize {
    TestFastApiCallsString_Lambda_30993::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5cdfc(__args: *mut TestFastApiCallsString_Lambda_30997) -> isize {
    TestFastApiCallsString_Lambda_30997::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8567e(__args: *mut TestFastApiCallsString_Lambda_31002) -> i32 {
    TestFastApiCallsString_Lambda_31002::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3ab00(__args: *mut TestFastApiCallsString_Lambda_31006) -> usize {
    TestFastApiCallsString_Lambda_31006::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_3f425(__args: *mut TestFastApiCallsString_Lambda_31010) -> usize {
    TestFastApiCallsString_Lambda_31010::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_58804(__args: *mut TestFastApiCallsString_Lambda_31016) -> i32 {
    TestFastApiCallsString_Lambda_31016::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_69172(__args: *mut TestFastApiCallsString_Lambda_31020) -> usize {
    TestFastApiCallsString_Lambda_31020::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_8d148(__args: *mut TestFastApiCallsString_Lambda_31024) -> usize {
    TestFastApiCallsString_Lambda_31024::call(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_f2eb1(
    __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
) {
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_5ca6e(
    __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
) {
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113::call(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_73183(
    __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
) {
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123::call(__args);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9cc9(
    __args: *mut TestMessageGetLineNumber_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    TestMessageGetLineNumber_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ec70(
    __args: *mut TestMessageGetStartColumn_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    TestMessageGetStartColumn_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_e46a(
    __args: *mut TestMessageGetEndColumn_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    TestMessageGetEndColumn_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_01d6(
    __args: *mut TestMessageGetStartPosition_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    TestMessageGetStartPosition_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_58ac(
    __args: *mut TestMessageGetEndPosition_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    TestMessageGetEndPosition_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ad8a(
    __args: *mut TestMessageGetSource_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    TestMessageGetSource_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2d94(
    __args: *mut TestMessageGetSourceLine_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    TestMessageGetSourceLine_Lambda::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_06f5(
    __args: *mut TestAllocateNameDictionary_Lambda_2159,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_NameDictionary {
    TestAllocateNameDictionary_Lambda_2159::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_26f49(
    __args: *mut TestAllocateNameDictionary_Lambda_2162,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_NameDictionary {
    TestAllocateNameDictionary_Lambda_2162::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8cd1(
    __args: *mut TestAllocateOrderedNameDictionary_Lambda_2169,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_OrderedNameDictionary {
    TestAllocateOrderedNameDictionary_Lambda_2169::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_65040(
    __args: *mut TestAllocateOrderedNameDictionary_Lambda_2172,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_OrderedNameDictionary {
    TestAllocateOrderedNameDictionary_Lambda_2172::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5202(
    __args: *mut TestAllocateOrderedHashSet_Lambda_2180,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_OrderedHashSet {
    TestAllocateOrderedHashSet_Lambda_2180::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_d6caa(
    __args: *mut TestAllocateOrderedHashSet_Lambda_2183,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_OrderedHashSet {
    TestAllocateOrderedHashSet_Lambda_2183::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b768(
    __args: *mut TestAllocateOrderedHashMap_Lambda_2192,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_OrderedHashMap {
    TestAllocateOrderedHashMap_Lambda_2192::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_2e5e2(
    __args: *mut TestAllocateOrderedHashMap_Lambda_2195,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_OrderedHashMap {
    TestAllocateOrderedHashMap_Lambda_2195::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_IntPtrT(
    __args: *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
    __args_2: TNode_IntPtrT,
) {
    CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_TNode_JSAny(__args: *mut TestArgumentsForEach_Lambda, __args_2: TNode_JSAny) {
    TestArgumentsForEach_Lambda::call(__args, TNode_Object::new_JSAny(__args_2));
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_5c5cd(
    __args: *mut TestRegexParserSingleLines_Lambda_146,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_146::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_5a7e2(
    __args: *mut TestRegexParserSingleLines_Lambda_153,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_153::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_a9390(
    __args: *mut TestRegexParserSingleLines_Lambda_173,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_173::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_ca501(
    __args: *mut TestRegexParserSingleLines_Lambda_180,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_180::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_1e03a(
    __args: *mut TestRegexParserSingleLines_Lambda_187,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_187::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_9d45b(
    __args: *mut TestRegexParserSingleLines_Lambda_195,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_195::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_f9737(
    __args: *mut TestRegexParserSingleLines_Lambda_203,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_203::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_89da5(
    __args: *mut TestRegexParserSingleLines_Lambda_211,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_211::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_cef64(
    __args: *mut TestRegexParserSingleLines_Lambda_219,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_219::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_6b1d4(
    __args: *mut TestRegexParserSingleLines_Lambda_229,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_229::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_0760e(
    __args: *mut TestRegexParserSingleLines_Lambda_236,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_236::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_39b6d(
    __args: *mut TestRegexParserSingleLines_Lambda_244,
    __args_2: *const RegexParser,
) {
    TestRegexParserSingleLines_Lambda_244::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_a28e6(
    __args: *mut TestRegexParserMultiLines_Lambda_261,
    __args_2: *const RegexParser,
) {
    TestRegexParserMultiLines_Lambda_261::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_ad16f(
    __args: *mut TestRegexParserMultiLines_Lambda_272,
    __args_2: *const RegexParser,
) {
    TestRegexParserMultiLines_Lambda_272::call(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_b39ee(
    __args: *mut TestRegexParserMultiLines_Lambda_285,
    __args_2: *const RegexParser,
) {
    TestRegexParserMultiLines_Lambda_285::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_SymbolVectorElem_ref(
    __args: *mut RegexParser_ProcessSymbol_Lambda,
    __args_2: *mut RegexParser_SymbolVectorElem,
) -> bool {
    RegexParser_ProcessSymbol_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_const_Node_ptr(
    __args: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    __args_2: *const Node,
) {
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3086(
    __args: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Lambda_ref_88_38bd4(__args: *mut TestTestRunLazyTwice_Lambda) -> TNode_Smi {
    TestTestRunLazyTwice_Lambda::call(__args)
}

#[inline]
pub unsafe fn __invoke___equal_to_ref_b500(__args: __equal_to, __args_2: *mut string, __args_3: *const string) -> bool {
    __args.call_string_string(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___identity_ref_3b13(
    __args: __identity,
    __args_2: *mut RegexParser_SymbolVectorElem,
) -> *mut RegexParser_SymbolVectorElem {
    __args.call_SymbolVectorElem_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke_fn_ref(__args: Option<unsafe fn() -> MaybeLocal_Value>) -> MaybeLocal_Value {
    rt::known(__args)()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_Handle_NameDictionary_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_Handle_OrderedHashMap_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_Handle_OrderedHashSet_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_Handle_OrderedNameDictionary_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_NameDictionary_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_OrderedHashMap_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_OrderedHashSet_0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __invoke_void_return_wrapper_TNode_OrderedNameDictionary_0 {
    pub _empty: u8,
}

impl __invoke_void_return_wrapper_bool_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_25bbe(
        __args: *mut TestFastApiCallsString_Lambda_30936,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_84f7d(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0635b(
        __args: *mut TestFastApiCallsString_Lambda_30937,
    ) -> bool {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4e35d(__args)
    }
}

impl __invoke_void_return_wrapper_f64_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_917c3(__args: *mut TestFastApiCallsString_Lambda_30962) -> f64 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_df66e(__args) as f64
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_995fe(__args: *mut TestFastApiCallsString_Lambda_30964) -> f64 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_4537c(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_c4394(__args: *mut TestFastApiCallsString_Lambda_30966) -> f64 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9bb13(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0c902(__args: *mut TestFastApiCallsString_Lambda_30968) -> f64 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0f813(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5073f(__args: *mut TestFastApiCallsString_Lambda_30970) -> f64 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_92111(__args)
    }
}

impl __invoke_void_return_wrapper_f32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5eb92(__args: *mut TestFastApiCallsString_Lambda_30952) -> f32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_946b0(__args) as f32
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a93a4(__args: *mut TestFastApiCallsString_Lambda_30954) -> f32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9f9c2(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_30488(__args: *mut TestFastApiCallsString_Lambda_30956) -> f32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_84068(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_a41c6(__args: *mut TestFastApiCallsString_Lambda_30958) -> f32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_7ad49(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f04fd(__args: *mut TestFastApiCallsString_Lambda_30960) -> f32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_9c164(__args)
    }
}

impl __invoke_void_return_wrapper_i32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1720e(__args: *mut TestFastApiCallsString_Lambda_30939) -> i32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_fcc9b(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_001e3(__args: *mut TestFastApiCallsString_Lambda_30941) -> i32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f2b15(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_b9154(__args: *mut TestFastApiCallsString_Lambda_30943) -> i32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_cde84(__args)
    }
}

impl __invoke_void_return_wrapper_isize_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8bd3d(
        __args: *mut TestFastApiCallsString_Lambda_30975,
    ) -> isize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_d6a71(__args) as isize
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ad4d6(
        __args: *mut TestFastApiCallsString_Lambda_30979,
    ) -> isize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c2162(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_62780(
        __args: *mut TestFastApiCallsString_Lambda_30983,
    ) -> isize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f2681(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8fa7b(
        __args: *mut TestFastApiCallsString_Lambda_30989,
    ) -> isize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c151e(__args) as isize
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ed36b(
        __args: *mut TestFastApiCallsString_Lambda_30993,
    ) -> isize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_376f3(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_5a4c6(
        __args: *mut TestFastApiCallsString_Lambda_30997,
    ) -> isize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5cdfc(__args)
    }
}

impl __invoke_void_return_wrapper_u32_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_0a2bb(__args: *mut TestFastApiCallsString_Lambda_30945) -> u32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_55c5a(__args) as u32
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_45887(__args: *mut TestFastApiCallsString_Lambda_30947) -> u32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_c0728(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_74354(__args: *mut TestFastApiCallsString_Lambda_30949) -> u32 {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_0398c(__args)
    }
}

impl __invoke_void_return_wrapper_usize_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_f199f(
        __args: *mut TestFastApiCallsString_Lambda_31002,
    ) -> usize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8567e(__args) as usize
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_8ac4b(
        __args: *mut TestFastApiCallsString_Lambda_31006,
    ) -> usize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3ab00(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_ac558(
        __args: *mut TestFastApiCallsString_Lambda_31010,
    ) -> usize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_3f425(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_46241(
        __args: *mut TestFastApiCallsString_Lambda_31016,
    ) -> usize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_58804(__args) as usize
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_25c8d(
        __args: *mut TestFastApiCallsString_Lambda_31020,
    ) -> usize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_69172(__args)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_79bcf(
        __args: *mut TestFastApiCallsString_Lambda_31024,
    ) -> usize {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_8d148(__args)
    }
}

impl __invoke_void_return_wrapper_MaybeLocal_Value_0 {
    #[inline]
    pub unsafe fn __call_fn_ref(__args: Option<unsafe fn() -> MaybeLocal_Value>) -> MaybeLocal_Value {
        __invoke_fn_ref(__args)
    }
}

impl __invoke_void_return_wrapper_Handle_NameDictionary_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_Isolate_ptr_i32(
        __args: *mut TestAllocateNameDictionary_Lambda_2162,
        __args_2: *mut Isolate,
        __args_3: i32,
    ) -> Handle_NameDictionary {
        __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_26f49(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_Handle_OrderedHashMap_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_Isolate_ptr_i32(
        __args: *mut TestAllocateOrderedHashMap_Lambda_2195,
        __args_2: *mut Isolate,
        __args_3: i32,
    ) -> Handle_OrderedHashMap {
        __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_2e5e2(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_Handle_OrderedHashSet_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_Isolate_ptr_i32(
        __args: *mut TestAllocateOrderedHashSet_Lambda_2183,
        __args_2: *mut Isolate,
        __args_3: i32,
    ) -> Handle_OrderedHashSet {
        __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_d6caa(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_Handle_OrderedNameDictionary_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_Isolate_ptr_i32(
        __args: *mut TestAllocateOrderedNameDictionary_Lambda_2172,
        __args_2: *mut Isolate,
        __args_3: i32,
    ) -> Handle_OrderedNameDictionary {
        __Cr___invoke_Lambda_ref_Isolate_ptr_i32_Lambda_ref_Isolate_ptr_ref_i32_ref_88_65040(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_TNode_NameDictionary_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_0a8e(
        __args: *mut TestAllocateNameDictionary_Lambda_2159,
        __args_2: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_NameDictionary {
        __invoke_Lambda_ref_06f5(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_TNode_OrderedHashMap_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_6c15(
        __args: *mut TestAllocateOrderedHashMap_Lambda_2192,
        __args_2: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_OrderedHashMap {
        __invoke_Lambda_ref_b768(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_TNode_OrderedHashSet_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_df4b(
        __args: *mut TestAllocateOrderedHashSet_Lambda_2180,
        __args_2: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_OrderedHashSet {
        __invoke_Lambda_ref_5202(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_TNode_OrderedNameDictionary_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_2b68(
        __args: *mut TestAllocateOrderedNameDictionary_Lambda_2169,
        __args_2: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_OrderedNameDictionary {
        __invoke_Lambda_ref_8cd1(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_TNode_Smi_0 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_341_1cd55(__args: *mut TestTestRunLazyTwice_Lambda) -> TNode_Smi {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_38bd4(__args)
    }
}

impl __invoke_void_return_wrapper_Observation_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_4add(
        __args: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
        __args_2: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        __invoke_Lambda_ref_3086(__args, __args_2, __args_3)
    }
}

impl __invoke_void_return_wrapper_void_ptr_0 {
    #[inline]
    pub unsafe fn __call_Lambda_ref(__args: *mut TestFastApiCallsString_Lambda_30934) -> *mut rt::c_void {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_61f4f(__args)
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_ff11a(
        __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_f2eb1(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_20427(
        __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_5ca6e(__args);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Lambda_ref_349_3da46(
        __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
    ) {
        __Cr___invoke_Lambda_ref_Lambda_ref_88_73183(__args);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_d1bf(
        __args: *mut TestMessageGetLineNumber_Lambda,
        __args_2: Local_Context,
        __args_3: Local_Message,
    ) {
        __invoke_Lambda_ref_9cc9(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_bbdd(
        __args: *mut TestMessageGetStartColumn_Lambda,
        __args_2: Local_Context,
        __args_3: Local_Message,
    ) {
        __invoke_Lambda_ref_ec70(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_edbe(
        __args: *mut TestMessageGetEndColumn_Lambda,
        __args_2: Local_Context,
        __args_3: Local_Message,
    ) {
        __invoke_Lambda_ref_e46a(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_51be(
        __args: *mut TestMessageGetStartPosition_Lambda,
        __args_2: Local_Context,
        __args_3: Local_Message,
    ) {
        __invoke_Lambda_ref_01d6(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_8561(
        __args: *mut TestMessageGetEndPosition_Lambda,
        __args_2: Local_Context,
        __args_3: Local_Message,
    ) {
        __invoke_Lambda_ref_58ac(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7383(
        __args: *mut TestMessageGetSource_Lambda,
        __args_2: Local_Context,
        __args_3: Local_Message,
    ) {
        __invoke_Lambda_ref_ad8a(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_64f2(
        __args: *mut TestMessageGetSourceLine_Lambda,
        __args_2: Local_Context,
        __args_3: Local_Message,
    ) {
        __invoke_Lambda_ref_2d94(__args, __args_2, __args_3);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_7e679(
        __args: *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
        __args_2: TNode_IntPtrT,
    ) {
        __invoke_Lambda_ref_TNode_IntPtrT(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_e5032(
        __args: *mut TestArgumentsForEach_Lambda,
        __args_2: TNode_JSAny,
    ) {
        __invoke_Lambda_ref_TNode_JSAny(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_b7e38(
        __args: *mut TestRegexParserSingleLines_Lambda_146,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_5c5cd(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_5f65c(
        __args: *mut TestRegexParserSingleLines_Lambda_153,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_5a7e2(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_2b913(
        __args: *mut TestRegexParserSingleLines_Lambda_173,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_a9390(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_238fd(
        __args: *mut TestRegexParserSingleLines_Lambda_180,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_ca501(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_566ac(
        __args: *mut TestRegexParserSingleLines_Lambda_187,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_1e03a(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_9b178(
        __args: *mut TestRegexParserSingleLines_Lambda_195,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_9d45b(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_69ea1(
        __args: *mut TestRegexParserSingleLines_Lambda_203,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_f9737(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_bd7d8(
        __args: *mut TestRegexParserSingleLines_Lambda_211,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_89da5(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_121be(
        __args: *mut TestRegexParserSingleLines_Lambda_219,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_cef64(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_52cca(
        __args: *mut TestRegexParserSingleLines_Lambda_229,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_6b1d4(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_9de1f(
        __args: *mut TestRegexParserSingleLines_Lambda_236,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_0760e(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_db41c(
        __args: *mut TestRegexParserSingleLines_Lambda_244,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_39b6d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_5bf70(
        __args: *mut TestRegexParserMultiLines_Lambda_261,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_a28e6(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_f377e(
        __args: *mut TestRegexParserMultiLines_Lambda_272,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_ad16f(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_38ce9(
        __args: *mut TestRegexParserMultiLines_Lambda_285,
        __args_2: *const RegexParser,
    ) {
        __Cr___invoke_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_88_b39ee(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_faeba(
        __args: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
        __args_2: *const Node,
    ) {
        __invoke_Lambda_ref_const_Node_ptr(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_8ea9e(
    __args: *mut TestFastApiCallsString_Lambda_30936,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_Lambda_ref_341_25bbe(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_d709a(
    __args: *mut TestFastApiCallsString_Lambda_30937,
) -> bool {
    __invoke_void_return_wrapper_bool_0::__Cr___call_Lambda_ref_Lambda_ref_341_0635b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_208bf(
    __args: *mut TestFastApiCallsString_Lambda_30962,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_Lambda_ref_341_917c3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2a310(
    __args: *mut TestFastApiCallsString_Lambda_30964,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_Lambda_ref_341_995fe(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2dc62(
    __args: *mut TestFastApiCallsString_Lambda_30966,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_Lambda_ref_341_c4394(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_29e00(
    __args: *mut TestFastApiCallsString_Lambda_30968,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_Lambda_ref_341_0c902(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_f49ea(
    __args: *mut TestFastApiCallsString_Lambda_30970,
) -> f64 {
    __invoke_void_return_wrapper_f64_0::__Cr___call_Lambda_ref_Lambda_ref_341_5073f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_67d6f(
    __args: *mut TestFastApiCallsString_Lambda_30952,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_Lambda_ref_341_5eb92(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_81d2b(
    __args: *mut TestFastApiCallsString_Lambda_30954,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_Lambda_ref_341_a93a4(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_2f686(
    __args: *mut TestFastApiCallsString_Lambda_30956,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_Lambda_ref_341_30488(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_d2134(
    __args: *mut TestFastApiCallsString_Lambda_30958,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_Lambda_ref_341_a41c6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_f1b9a(
    __args: *mut TestFastApiCallsString_Lambda_30960,
) -> f32 {
    __invoke_void_return_wrapper_f32_0::__Cr___call_Lambda_ref_Lambda_ref_341_f04fd(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_68cab(
    __args: *mut TestFastApiCallsString_Lambda_30939,
) -> i32 {
    __invoke_void_return_wrapper_i32_0::__Cr___call_Lambda_ref_Lambda_ref_341_1720e(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_1ef03(
    __args: *mut TestFastApiCallsString_Lambda_30941,
) -> i32 {
    __invoke_void_return_wrapper_i32_0::__Cr___call_Lambda_ref_Lambda_ref_341_001e3(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_79f72(
    __args: *mut TestFastApiCallsString_Lambda_30943,
) -> i32 {
    __invoke_void_return_wrapper_i32_0::__Cr___call_Lambda_ref_Lambda_ref_341_b9154(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_558e3(
    __args: *mut TestFastApiCallsString_Lambda_30975,
) -> isize {
    __invoke_void_return_wrapper_isize_0::__Cr___call_Lambda_ref_Lambda_ref_341_8bd3d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_c9e56(
    __args: *mut TestFastApiCallsString_Lambda_30979,
) -> isize {
    __invoke_void_return_wrapper_isize_0::__Cr___call_Lambda_ref_Lambda_ref_341_ad4d6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_0e4b7(
    __args: *mut TestFastApiCallsString_Lambda_30983,
) -> isize {
    __invoke_void_return_wrapper_isize_0::__Cr___call_Lambda_ref_Lambda_ref_341_62780(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_33047(
    __args: *mut TestFastApiCallsString_Lambda_30989,
) -> isize {
    __invoke_void_return_wrapper_isize_0::__Cr___call_Lambda_ref_Lambda_ref_341_8fa7b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_fe3ec(
    __args: *mut TestFastApiCallsString_Lambda_30993,
) -> isize {
    __invoke_void_return_wrapper_isize_0::__Cr___call_Lambda_ref_Lambda_ref_341_ed36b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_3315a(
    __args: *mut TestFastApiCallsString_Lambda_30997,
) -> isize {
    __invoke_void_return_wrapper_isize_0::__Cr___call_Lambda_ref_Lambda_ref_341_5a4c6(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_c6508(
    __args: *mut TestFastApiCallsString_Lambda_30945,
) -> u32 {
    __invoke_void_return_wrapper_u32_0::__Cr___call_Lambda_ref_Lambda_ref_341_0a2bb(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_6b310(
    __args: *mut TestFastApiCallsString_Lambda_30947,
) -> u32 {
    __invoke_void_return_wrapper_u32_0::__Cr___call_Lambda_ref_Lambda_ref_341_45887(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_bf044(
    __args: *mut TestFastApiCallsString_Lambda_30949,
) -> u32 {
    __invoke_void_return_wrapper_u32_0::__Cr___call_Lambda_ref_Lambda_ref_341_74354(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_0d69b(
    __args: *mut TestFastApiCallsString_Lambda_31002,
) -> usize {
    __invoke_void_return_wrapper_usize_0::__Cr___call_Lambda_ref_Lambda_ref_341_f199f(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_295c9(
    __args: *mut TestFastApiCallsString_Lambda_31006,
) -> usize {
    __invoke_void_return_wrapper_usize_0::__Cr___call_Lambda_ref_Lambda_ref_341_8ac4b(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_b7381(
    __args: *mut TestFastApiCallsString_Lambda_31010,
) -> usize {
    __invoke_void_return_wrapper_usize_0::__Cr___call_Lambda_ref_Lambda_ref_341_ac558(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_7c1db(
    __args: *mut TestFastApiCallsString_Lambda_31016,
) -> usize {
    __invoke_void_return_wrapper_usize_0::__Cr___call_Lambda_ref_Lambda_ref_341_46241(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_a0907(
    __args: *mut TestFastApiCallsString_Lambda_31020,
) -> usize {
    __invoke_void_return_wrapper_usize_0::__Cr___call_Lambda_ref_Lambda_ref_341_25c8d(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_17c38(
    __args: *mut TestFastApiCallsString_Lambda_31024,
) -> usize {
    __invoke_void_return_wrapper_usize_0::__Cr___call_Lambda_ref_Lambda_ref_341_79bcf(__args)
}

#[inline]
pub unsafe fn __invoke_r_MaybeLocal_Value_fn_ref(__args: Option<unsafe fn() -> MaybeLocal_Value>) -> MaybeLocal_Value {
    __invoke_void_return_wrapper_MaybeLocal_Value_0::__call_fn_ref(__args)
}

#[inline]
pub unsafe fn __invoke_r_d885(
    __args: *mut TestAllocateNameDictionary_Lambda_2162,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_NameDictionary {
    __invoke_void_return_wrapper_Handle_NameDictionary_0::__call_Lambda_ref_Isolate_ptr_i32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_f098(
    __args: *mut TestAllocateOrderedHashMap_Lambda_2195,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_OrderedHashMap {
    __invoke_void_return_wrapper_Handle_OrderedHashMap_0::__call_Lambda_ref_Isolate_ptr_i32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_0285(
    __args: *mut TestAllocateOrderedHashSet_Lambda_2183,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_OrderedHashSet {
    __invoke_void_return_wrapper_Handle_OrderedHashSet_0::__call_Lambda_ref_Isolate_ptr_i32(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_c4da(
    __args: *mut TestAllocateOrderedNameDictionary_Lambda_2172,
    __args_2: *mut Isolate,
    __args_3: i32,
) -> Handle_OrderedNameDictionary {
    __invoke_void_return_wrapper_Handle_OrderedNameDictionary_0::__call_Lambda_ref_Isolate_ptr_i32(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_r_b50f(
    __args: *mut TestAllocateNameDictionary_Lambda_2159,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_NameDictionary {
    __invoke_void_return_wrapper_TNode_NameDictionary_0::__call_Lambda_ref_0a8e(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_2652(
    __args: *mut TestAllocateOrderedHashMap_Lambda_2192,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_OrderedHashMap {
    __invoke_void_return_wrapper_TNode_OrderedHashMap_0::__call_Lambda_ref_6c15(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_e579(
    __args: *mut TestAllocateOrderedHashSet_Lambda_2180,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_OrderedHashSet {
    __invoke_void_return_wrapper_TNode_OrderedHashSet_0::__call_Lambda_ref_df4b(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_64ff(
    __args: *mut TestAllocateOrderedNameDictionary_Lambda_2169,
    __args_2: *mut CodeStubAssembler,
    __args_3: TNode_IntPtrT,
) -> TNode_OrderedNameDictionary {
    __invoke_void_return_wrapper_TNode_OrderedNameDictionary_0::__call_Lambda_ref_2b68(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_TNode_Smi_Lambda_ref(__args: *mut TestTestRunLazyTwice_Lambda) -> TNode_Smi {
    __invoke_void_return_wrapper_TNode_Smi_0::__Cr___call_Lambda_ref_Lambda_ref_341_1cd55(__args)
}

#[inline]
pub unsafe fn __invoke_r_Observation_7445(
    __args: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
    __args_2: *const Node,
    __args_3: *const ObservableNodeState,
) -> NodeObserver_Observation {
    __invoke_void_return_wrapper_Observation_0::__call_Lambda_ref_4add(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_r_void_ptr_Lambda_ref(__args: *mut TestFastApiCallsString_Lambda_30934) -> *mut rt::c_void {
    __invoke_void_return_wrapper_void_ptr_0::__call_Lambda_ref(__args)
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02c9e(
    __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_ff11a(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_cbcd0(
    __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_20427(__args);
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_4ba1f(
    __args: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Lambda_ref_349_3da46(__args);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_e522(
    __args: *mut TestMessageGetLineNumber_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_d1bf(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_893b(
    __args: *mut TestMessageGetStartColumn_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_bbdd(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7ecb(
    __args: *mut TestMessageGetEndColumn_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_edbe(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_aebf(
    __args: *mut TestMessageGetStartPosition_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_51be(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_cc3f(
    __args: *mut TestMessageGetEndPosition_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_8561(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_abc4(
    __args: *mut TestMessageGetSource_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7383(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_aee8(
    __args: *mut TestMessageGetSourceLine_Lambda,
    __args_2: Local_Context,
    __args_3: Local_Message,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_64f2(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_TNode_IntPtrT(
    __args: *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
    __args_2: TNode_IntPtrT,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_IntPtrT_Lambda_ref_TNode_IntPtrT_ref_349_7e679(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_TNode_JSAny(__args: *mut TestArgumentsForEach_Lambda, __args_2: TNode_JSAny) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_TNode_JSAny_Lambda_ref_TNode_JSAny_ref_349_e5032(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_6fb30(
    __args: *mut TestRegexParserSingleLines_Lambda_146,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_b7e38(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_7b365(
    __args: *mut TestRegexParserSingleLines_Lambda_153,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_5f65c(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e938a(
    __args: *mut TestRegexParserSingleLines_Lambda_173,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_2b913(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_92f5f(
    __args: *mut TestRegexParserSingleLines_Lambda_180,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_238fd(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_2c1c1(
    __args: *mut TestRegexParserSingleLines_Lambda_187,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_566ac(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_459c9(
    __args: *mut TestRegexParserSingleLines_Lambda_195,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_9b178(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_a158f(
    __args: *mut TestRegexParserSingleLines_Lambda_203,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_69ea1(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_cdc3e(
    __args: *mut TestRegexParserSingleLines_Lambda_211,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_bd7d8(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_03838(
    __args: *mut TestRegexParserSingleLines_Lambda_219,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_121be(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e87cc(
    __args: *mut TestRegexParserSingleLines_Lambda_229,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_52cca(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_35f3a(
    __args: *mut TestRegexParserSingleLines_Lambda_236,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_9de1f(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_f5f3c(
    __args: *mut TestRegexParserSingleLines_Lambda_244,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_db41c(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_75a9a(
    __args: *mut TestRegexParserMultiLines_Lambda_261,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_5bf70(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_66bbd(
    __args: *mut TestRegexParserMultiLines_Lambda_272,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_f377e(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_c9767(
    __args: *mut TestRegexParserMultiLines_Lambda_285,
    __args_2: *const RegexParser,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_349_38ce9(
        __args, __args_2,
    );
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_const_Node_ptr(
    __args: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    __args_2: *const Node,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_const_Node_ptr_Lambda_ref_Node_ptr_ref_349_faeba(
        __args, __args_2,
    );
}
