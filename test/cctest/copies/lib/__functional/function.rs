// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/function.h

use crate::include::v8_local_handle::{Local_Context, Local_Message, MaybeLocal_Value};
use crate::lib::__functional::function::{
    __Cr_function_fn_d0930, __function___policy_func_fn_0d5fa, __policy, __policy_storage,
};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::typeinfo::type_info;
use crate::src::builtins::copies::lib::__functional::function::{
    __Cr_function_fn_12ddf, __Cr_function_fn_2a477, __Cr_function_fn_dc6de, __function___policy_func_fn_8f259,
    __function___policy_func_fn_be504, __function___policy_func_fn_d3f08,
};
use crate::src::builtins::copies::src::codegen::tnode::{
    TNode_NameDictionary, TNode_OrderedHashMap, TNode_OrderedHashSet, TNode_OrderedNameDictionary,
};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{TNode_IntPtrT, TNode_JSAny, TNode_Smi};
use crate::src::compiler::node::Node;
use crate::src::compiler::node_observer::{NodeObserver_Observation, ObservableNodeState};
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_3bd7d, __Cr_function_fn_44e11, __Cr_function_fn_d717d, __function___policy_func_fn_21674,
    __function___policy_func_fn_54a6b, __function___policy_func_fn_e53eb,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    Handle_NameDictionary, Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_OrderedNameDictionary,
};
use crate::test_::cctest::copies::lib::__type_traits::invoke::{
    __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_8ea9e, __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_d709a,
    __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_2f686, __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_67d6f,
    __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_81d2b, __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_d2134,
    __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_f1b9a, __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_208bf,
    __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_29e00, __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2a310,
    __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2dc62, __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_f49ea,
    __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_1ef03, __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_68cab,
    __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_79f72, __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_0e4b7,
    __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_33047, __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_3315a,
    __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_558e3, __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_c9e56,
    __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_fe3ec, __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_6b310,
    __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_bf044, __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_c6508,
    __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_0d69b, __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_17c38,
    __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_295c9, __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_7c1db,
    __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_a0907, __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_b7381,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02c9e, __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_4ba1f,
    __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_cbcd0,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_03838,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_2c1c1,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_35f3a,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_459c9,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_66bbd,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_6fb30,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_75a9a,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_7b365,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_92f5f,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_a158f,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_c9767,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_cdc3e,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e87cc,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e938a,
    __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_f5f3c, __invoke_r_0285,
    __invoke_r_2652, __invoke_r_64ff, __invoke_r_MaybeLocal_Value_fn_ref, __invoke_r_Observation_7445,
    __invoke_r_TNode_Smi_Lambda_ref, __invoke_r_b50f, __invoke_r_c4da, __invoke_r_d885, __invoke_r_e579,
    __invoke_r_f098, __invoke_r_void_Lambda_ref_7ecb, __invoke_r_void_Lambda_ref_893b,
    __invoke_r_void_Lambda_ref_TNode_IntPtrT, __invoke_r_void_Lambda_ref_TNode_JSAny, __invoke_r_void_Lambda_ref_abc4,
    __invoke_r_void_Lambda_ref_aebf, __invoke_r_void_Lambda_ref_aee8, __invoke_r_void_Lambda_ref_cc3f,
    __invoke_r_void_Lambda_ref_const_Node_ptr, __invoke_r_void_Lambda_ref_e522, __invoke_r_void_ptr_Lambda_ref,
};
use crate::test_::cctest::test_api::{
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102, TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123, TestFastApiCallsString_Lambda_30931,
    TestFastApiCallsString_Lambda_30934, TestFastApiCallsString_Lambda_30936, TestFastApiCallsString_Lambda_30937,
    TestFastApiCallsString_Lambda_30939, TestFastApiCallsString_Lambda_30941, TestFastApiCallsString_Lambda_30943,
    TestFastApiCallsString_Lambda_30945, TestFastApiCallsString_Lambda_30947, TestFastApiCallsString_Lambda_30949,
    TestFastApiCallsString_Lambda_30952, TestFastApiCallsString_Lambda_30954, TestFastApiCallsString_Lambda_30956,
    TestFastApiCallsString_Lambda_30958, TestFastApiCallsString_Lambda_30960, TestFastApiCallsString_Lambda_30962,
    TestFastApiCallsString_Lambda_30964, TestFastApiCallsString_Lambda_30966, TestFastApiCallsString_Lambda_30968,
    TestFastApiCallsString_Lambda_30970, TestFastApiCallsString_Lambda_30975, TestFastApiCallsString_Lambda_30979,
    TestFastApiCallsString_Lambda_30983, TestFastApiCallsString_Lambda_30989, TestFastApiCallsString_Lambda_30993,
    TestFastApiCallsString_Lambda_30997, TestFastApiCallsString_Lambda_31002, TestFastApiCallsString_Lambda_31006,
    TestFastApiCallsString_Lambda_31010, TestFastApiCallsString_Lambda_31016, TestFastApiCallsString_Lambda_31020,
    TestFastApiCallsString_Lambda_31024, TestMessageGetEndColumn_Lambda, TestMessageGetEndPosition_Lambda,
    TestMessageGetLineNumber_Lambda, TestMessageGetSourceLine_Lambda, TestMessageGetSource_Lambda,
    TestMessageGetStartColumn_Lambda, TestMessageGetStartPosition_Lambda,
};
use crate::test_::cctest::test_code_stub_assembler::{
    CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda, TestAllocateNameDictionary_Lambda_2159,
    TestAllocateNameDictionary_Lambda_2162, TestAllocateOrderedHashMap_Lambda_2192,
    TestAllocateOrderedHashMap_Lambda_2195, TestAllocateOrderedHashSet_Lambda_2180,
    TestAllocateOrderedHashSet_Lambda_2183, TestAllocateOrderedNameDictionary_Lambda_2169,
    TestAllocateOrderedNameDictionary_Lambda_2172, TestArgumentsForEach_Lambda,
};
use crate::test_::cctest::test_disasm_regex_helper::{
    Lambda_72, Lambda_99, RegexParser, TestRegexParserMultiLines_Lambda_261, TestRegexParserMultiLines_Lambda_272,
    TestRegexParserMultiLines_Lambda_285, TestRegexParserSingleLines_Lambda_146, TestRegexParserSingleLines_Lambda_153,
    TestRegexParserSingleLines_Lambda_173, TestRegexParserSingleLines_Lambda_180,
    TestRegexParserSingleLines_Lambda_187, TestRegexParserSingleLines_Lambda_195,
    TestRegexParserSingleLines_Lambda_203, TestRegexParserSingleLines_Lambda_211,
    TestRegexParserSingleLines_Lambda_219, TestRegexParserSingleLines_Lambda_229,
    TestRegexParserSingleLines_Lambda_236, TestRegexParserSingleLines_Lambda_244,
};
use crate::test_::cctest::test_js_to_wasm::{
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
};
use crate::test_::cctest::torque::test_torque::TestTestRunLazyTwice_Lambda;
use crate::test_::shared::copies::lib::__functional::function::{
    __Cr_function_fn_83bf0, __Cr_function_fn_addf3, __function___policy_func_fn_09693,
    __function___policy_func_fn_a21a3,
};

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_fbffa(p1: *const TestFastApiCallsString_Lambda_30931) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4ae78(p1: *const TestFastApiCallsString_Lambda_30934) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_2d82d(p1: *const TestFastApiCallsString_Lambda_30936) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_b7e07(p1: *const TestFastApiCallsString_Lambda_30937) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_2aded(p1: *const TestFastApiCallsString_Lambda_30939) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_1560b(p1: *const TestFastApiCallsString_Lambda_30941) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_0767e(p1: *const TestFastApiCallsString_Lambda_30943) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_083f7(p1: *const TestFastApiCallsString_Lambda_30945) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_dbe64(p1: *const TestFastApiCallsString_Lambda_30947) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f296b(p1: *const TestFastApiCallsString_Lambda_30949) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_65cd0(p1: *const TestFastApiCallsString_Lambda_30952) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_b2c2b(p1: *const TestFastApiCallsString_Lambda_30954) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_d4602(p1: *const TestFastApiCallsString_Lambda_30956) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4350e(p1: *const TestFastApiCallsString_Lambda_30958) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_63ee2(p1: *const TestFastApiCallsString_Lambda_30960) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_c138a(p1: *const TestFastApiCallsString_Lambda_30962) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_54209(p1: *const TestFastApiCallsString_Lambda_30964) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_3c1e0(p1: *const TestFastApiCallsString_Lambda_30966) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_301bb(p1: *const TestFastApiCallsString_Lambda_30968) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_d30e2(p1: *const TestFastApiCallsString_Lambda_30970) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_5f2ee(p1: *const TestFastApiCallsString_Lambda_30975) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_81dfc(p1: *const TestFastApiCallsString_Lambda_30979) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e9760(p1: *const TestFastApiCallsString_Lambda_30983) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_b536c(p1: *const TestFastApiCallsString_Lambda_30989) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e4342(p1: *const TestFastApiCallsString_Lambda_30993) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_8b0b8(p1: *const TestFastApiCallsString_Lambda_30997) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_79b7a(p1: *const TestFastApiCallsString_Lambda_31002) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_36852(p1: *const TestFastApiCallsString_Lambda_31006) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_bfaca(p1: *const TestFastApiCallsString_Lambda_31010) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f948b(p1: *const TestFastApiCallsString_Lambda_31016) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_fa36e(p1: *const TestFastApiCallsString_Lambda_31020) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_3b980(p1: *const TestFastApiCallsString_Lambda_31024) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4b5fe(
    p1: *const TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_3ce46(
    p1: *const TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_70ae5(
    p1: *const TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_ec89b(p1: *const TestMessageGetLineNumber_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_12d17(p1: *const TestMessageGetStartColumn_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_90667(p1: *const TestMessageGetEndColumn_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_e0a21(p1: *const TestMessageGetStartPosition_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_472bb(p1: *const TestMessageGetEndPosition_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_2a863(p1: *const TestMessageGetSource_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_ff5d1(p1: *const TestMessageGetSourceLine_Lambda) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_dfe73(
    p1: *const TestAllocateNameDictionary_Lambda_2159,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_227d1(
    p1: *const TestAllocateNameDictionary_Lambda_2162,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_b9549(
    p1: *const TestAllocateOrderedNameDictionary_Lambda_2169,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_337c5(
    p1: *const TestAllocateOrderedNameDictionary_Lambda_2172,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_159c5(
    p1: *const TestAllocateOrderedHashSet_Lambda_2180,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_7b1df(
    p1: *const TestAllocateOrderedHashSet_Lambda_2183,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_6cf0d(
    p1: *const TestAllocateOrderedHashMap_Lambda_2192,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_56c9a(
    p1: *const TestAllocateOrderedHashMap_Lambda_2195,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_9f4b2(
    p1: *const CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_8acb5(p1: *const TestArgumentsForEach_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_de951(
    p1: *const TestRegexParserSingleLines_Lambda_146,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_26978(
    p1: *const TestRegexParserSingleLines_Lambda_153,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f56b4(
    p1: *const TestRegexParserSingleLines_Lambda_173,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_92777(
    p1: *const TestRegexParserSingleLines_Lambda_180,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_4e452(
    p1: *const TestRegexParserSingleLines_Lambda_187,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_67f93(
    p1: *const TestRegexParserSingleLines_Lambda_195,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_cabc2(
    p1: *const TestRegexParserSingleLines_Lambda_203,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_dee5c(
    p1: *const TestRegexParserSingleLines_Lambda_211,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_b26c0(
    p1: *const TestRegexParserSingleLines_Lambda_219,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_5bc8f(
    p1: *const TestRegexParserSingleLines_Lambda_229,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_67840(
    p1: *const TestRegexParserSingleLines_Lambda_236,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_8a3ce(
    p1: *const TestRegexParserSingleLines_Lambda_244,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_95d8f(
    p1: *const TestRegexParserMultiLines_Lambda_261,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_636f3(
    p1: *const TestRegexParserMultiLines_Lambda_272,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_72b59(
    p1: *const TestRegexParserMultiLines_Lambda_285,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_64e92(
    p1: *const FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_f6e3b(
    p1: *const FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
) -> bool {
    false
}

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_497c6(p1: *const TestTestRunLazyTwice_Lambda) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_51e6b(p1: *const Lambda_72) -> bool { false }

pub unsafe fn __function___is_null_Lambda_Lambda_ref_100_8536b(p1: *const Lambda_99) -> bool { false }

pub unsafe fn __is_null_fn(__ptr: Option<unsafe fn() -> MaybeLocal_Value>) -> bool { !__ptr.is_some() }

// True if _Fun can safely be held in __policy_storage.__small.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_f7e6d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_be167 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_49c5e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_3ca3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_79bb5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_bcea2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_d2ec2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_0266e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_82493 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_2f454 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_2d387 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_24b05 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_4c90a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_8f3d6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_3e636 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_e8fd7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_4e1e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_bec1a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_f40d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c8b41 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_33c7d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_25532 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_ff8cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_b721d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_e95fd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_9c9e4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_18f40 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_7ca70 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_b089e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_edf06 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_722c2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_bac1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_52e80 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_59cf1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_a0e56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_41f5c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_b3048 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_da541 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_775cd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_7211a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_8a2bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_bbd85 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_f72c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_f09c8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_376bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_23572 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_05f5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_a63ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_03d3e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_50061 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_e7574 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_9160e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c5838 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_aa0e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c27e7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_a4ea0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_87b82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_c8722 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_353c5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_fe1c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_32e44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_ce912 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_4045b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_0eae8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_cedca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_cef44 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_33818 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_a3bc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_0fcc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_8d85e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __use_small_storage_fn {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_795ab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___use_small_storage_Lambda_dded4 {
    pub _empty: u8,
}

impl __policy {
    // Returns a pointer to a static policy object suitable for the functor
    // type.
    #[inline]
    pub unsafe fn __function___create_Lambda_367_fad51() -> *const Self {
        __function___policy___create_Lambda___policy_369_22a63.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_518e5() -> *const Self {
        __function___policy___create_Lambda___policy_369_6d5e0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_363eb() -> *const Self {
        __function___policy___create_Lambda___policy_369_e2c17.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_44b32() -> *const Self {
        __function___policy___create_Lambda___policy_369_72ea9.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_1aaac() -> *const Self {
        __function___policy___create_Lambda___policy_369_a2fbd.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_00a43() -> *const Self {
        __function___policy___create_Lambda___policy_369_16e7a.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_9bf64() -> *const Self {
        __function___policy___create_Lambda___policy_369_60bda.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7e691() -> *const Self {
        __function___policy___create_Lambda___policy_369_70666.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_ec414() -> *const Self {
        __function___policy___create_Lambda___policy_369_c904c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_4feb8() -> *const Self {
        __function___policy___create_Lambda___policy_369_4d26d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_06795() -> *const Self {
        __function___policy___create_Lambda___policy_369_418b0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d5c16() -> *const Self {
        __function___policy___create_Lambda___policy_369_b6c25.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0d38a() -> *const Self {
        __function___policy___create_Lambda___policy_369_9c1de.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_99d41() -> *const Self {
        __function___policy___create_Lambda___policy_369_65918.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_979a7() -> *const Self {
        __function___policy___create_Lambda___policy_369_c4186.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6df82() -> *const Self {
        __function___policy___create_Lambda___policy_369_efc1f.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_38204() -> *const Self {
        __function___policy___create_Lambda___policy_369_e3076.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_bfc97() -> *const Self {
        __function___policy___create_Lambda___policy_369_862cc.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_60da3() -> *const Self {
        __function___policy___create_Lambda___policy_369_fccdd.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3b57b() -> *const Self {
        __function___policy___create_Lambda___policy_369_07222.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_bd2fc() -> *const Self {
        __function___policy___create_Lambda___policy_369_2f392.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b886f() -> *const Self {
        __function___policy___create_Lambda___policy_369_732a1.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f4a3b() -> *const Self {
        __function___policy___create_Lambda___policy_369_9d7b6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_49c25() -> *const Self {
        __function___policy___create_Lambda___policy_369_92cf6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_30d95() -> *const Self {
        __function___policy___create_Lambda___policy_369_4889e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f9b66() -> *const Self {
        __function___policy___create_Lambda___policy_369_783fb.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d8bfedbc46ce0be0() -> *const Self {
        __function___policy___create_Lambda___policy_369_84488.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_c7ccc() -> *const Self {
        __function___policy___create_Lambda___policy_369_de8e3.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_40548() -> *const Self {
        __function___policy___create_Lambda___policy_369_29f70.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_00dab() -> *const Self {
        __function___policy___create_Lambda___policy_369_2c871.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_713f9() -> *const Self {
        __function___policy___create_Lambda___policy_369_2c393.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d2813() -> *const Self {
        __function___policy___create_Lambda___policy_369_61312.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_1464f() -> *const Self {
        __function___policy___create_Lambda___policy_369_2227d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_2939e() -> *const Self {
        __function___policy___create_Lambda___policy_369_c339e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_eb583() -> *const Self {
        __function___policy___create_Lambda___policy_369_54e1e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_5e84b() -> *const Self {
        __function___policy___create_Lambda___policy_369_6c614.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_dc178() -> *const Self {
        __function___policy___create_Lambda___policy_369_0b6f0.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_19e6d() -> *const Self {
        __function___policy___create_Lambda___policy_369_9c788.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_26c57() -> *const Self {
        __function___policy___create_Lambda___policy_369_fd951.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_03991() -> *const Self {
        __function___policy___create_Lambda___policy_369_fc2bd.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b9ded() -> *const Self {
        __function___policy___create_Lambda___policy_369_63051.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_bafe5() -> *const Self {
        __function___policy___create_Lambda___policy_369_8824d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f8954() -> *const Self {
        __function___policy___create_Lambda___policy_369_ea0c6.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_26ed5() -> *const Self {
        __function___policy___create_Lambda___policy_369_e1570.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_48244() -> *const Self {
        __function___policy___create_Lambda___policy_369_ec0af.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_895a6() -> *const Self {
        __function___policy___create_Lambda___policy_369_3f33f.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_115d6() -> *const Self {
        __function___policy___create_Lambda___policy_369_cb733.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f67d3() -> *const Self {
        __function___policy___create_Lambda___policy_369_7b061.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_e85b3() -> *const Self {
        __function___policy___create_Lambda___policy_369_9bd9e.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_1c43e() -> *const Self {
        __function___policy___create_Lambda___policy_369_91152.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_dd65f() -> *const Self { __policy___create_Lambda___policy_381.p() }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b5286() -> *const Self {
        __function___policy___create_Lambda___policy_369_cc627.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7200a() -> *const Self {
        __function___policy___create_Lambda___policy_369_0e02d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_7f841() -> *const Self {
        __function___policy___create_Lambda___policy_369_1c74f.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_f50f9() -> *const Self {
        __function___policy___create_Lambda___policy_369_a9a9c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_2d6d3() -> *const Self {
        __function___policy___create_Lambda___policy_369_2c5fa.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_210e2() -> *const Self {
        __function___policy___create_Lambda___policy_369_e7e2c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_3001e() -> *const Self {
        __function___policy___create_Lambda___policy_369_b376d.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_131c8() -> *const Self {
        __function___policy___create_Lambda___policy_369_80006.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_b92b6() -> *const Self {
        __function___policy___create_Lambda___policy_369_36bf5.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d50f1() -> *const Self {
        __function___policy___create_Lambda___policy_369_36281.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_997b9() -> *const Self {
        __function___policy___create_Lambda___policy_369_d1d53.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6cc6c() -> *const Self {
        __function___policy___create_Lambda___policy_369_5bf91.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_d20bf() -> *const Self {
        __function___policy___create_Lambda___policy_369_812b2.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_0cc0f() -> *const Self {
        __function___policy___create_Lambda___policy_369_177b8.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_6a41b() -> *const Self {
        __function___policy___create_Lambda___policy_369_24d92.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_33e7d() -> *const Self {
        __function___policy___create_Lambda___policy_369_f227c.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_17a13() -> *const Self {
        __function___policy___create_Lambda___policy_369_36095.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_980db() -> *const Self {
        __function___policy___create_Lambda___policy_369_5c9f8.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_750ec() -> *const Self {
        __function___policy___create_Lambda___policy_369_13f52.p()
    }

    #[inline]
    pub unsafe fn __function___create_fn_367_dd3d0() -> *const Self { __policy___create_fn___policy.p() }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_a2b67() -> *const Self {
        __function___policy___create_Lambda___policy_369_da221.p()
    }

    #[inline]
    pub unsafe fn __function___create_Lambda_367_85ac3() -> *const Self {
        __function___policy___create_Lambda___policy_369_20ed4.p()
    }
}

pub static __function___policy___create_Lambda___policy_369_07222: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_d1d53: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_36281: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_e1570: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_80006: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_c4186: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_c339e: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_6c614: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_e7e2c: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_9c788: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_cb733: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_fc2bd: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_8824d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_16e7a: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_418b0: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_b376d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_2f392: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_a9a9c: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_9bd9e: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_177b8: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_60bda: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_c904c: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_13f52: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_de8e3: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_e3076: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_2c871: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_24d92: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_1c74f: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_e2c17: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_61312: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_2227d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_a2fbd: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __policy___create_fn___policy: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_cc627: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_9d7b6: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_84488: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_72ea9: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_0e02d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_fccdd: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_6d5e0: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_54e1e: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_732a1: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_7b061: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_b6c25: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_5c9f8: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_862cc: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_4d26d: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_f227c: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_22a63: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_91152: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_4889e: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_36095: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_36bf5: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_da221: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_812b2: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_9c1de: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_3f33f: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_2c5fa: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_20ed4: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_fd951: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_29f70: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_efc1f: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_ea0c6: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_2c393: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_5bf91: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_0b6f0: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_63051: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_70666: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_783fb: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_ec0af: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_92cf6: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __function___policy___create_Lambda___policy_369_65918: rt::Const<__policy> = rt::Const::new(rt::zeroed());

pub static __policy___create_Lambda___policy_381: rt::Const<__policy> = rt::Const::new(__policy {
    __clone: Some(__policy::__function___large_clone_Lambda_c_void_ptr_411_9ee2c),
    __destroy: Some(__policy::__function___large_destroy_Lambda_c_void_ptr_417_8d48f),
    __is_null: false,
    __type_info: std::ptr::null::<type_info>(),
});

impl __policy {
    #[inline]
    pub unsafe fn __function___large_clone_Lambda_void_ptr_411_41819(__s: *const rt::c_void) -> *mut rt::c_void {
        let f = __s as *const CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda;
        rt::new_at(
            rt::operator_new(size_of::<CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda>())
                as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
            *f,
        ) as *mut rt::c_void
    }

    pub unsafe extern "C" fn __function___large_clone_Lambda_c_void_ptr_411_9ee2c(
        p0: *const rt::c_void,
    ) -> *mut rt::c_void {
        Self::__function___large_clone_Lambda_void_ptr_411_41819(p0)
    }

    #[inline]
    pub unsafe fn __function___large_destroy_Lambda_void_ptr_417_003c7(__s: *mut rt::c_void) {
        if !(__s as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda).is_null() {
            rt::operator_delete(__s);
        }
    }

    pub unsafe extern "C" fn __function___large_destroy_Lambda_c_void_ptr_417_8d48f(p0: *mut rt::c_void) {
        Self::__function___large_destroy_Lambda_void_ptr_417_003c7(p0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_ce7be {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage) -> f64>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_20734 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage) -> f32>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_b9a34 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage) -> i32>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_77e7a {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage) -> isize>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_33615 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage) -> u32>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_2b223 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_NameDictionary>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_f7572 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_OrderedHashMap>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_acb45 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_OrderedHashSet>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_47b81 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Isolate, i32) -> Handle_OrderedNameDictionary>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_55a87 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_:
        Option<unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode_IntPtrT) -> TNode_NameDictionary>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_9eace {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_:
        Option<unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode_IntPtrT) -> TNode_OrderedHashMap>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_eaecd {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_:
        Option<unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode_IntPtrT) -> TNode_OrderedHashSet>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_4005b {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<
        unsafe fn(*const __policy_storage, *mut CodeStubAssembler, *mut TNode_IntPtrT) -> TNode_OrderedNameDictionary,
    >,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_801d3 {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *const RegexParser)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_2857b {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage, *mut Local_Context, *mut Local_Message)>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __function___policy_func_fn_76ccb {
    // Inline storage for small objects.
    pub __buf_: __policy_storage,
    pub __func_: Option<unsafe fn(*const __policy_storage) -> *mut rt::c_void>,
    // The policy that describes how to move / copy / destroy __buf_. Never
    // null, even if the function is empty.
    pub __policy_: *const __policy,
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_2dcea(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30936;
        __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_8ea9e(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ccfe5(__buf: *const __policy_storage) -> bool {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30937;
        __Cr___invoke_r_bool_Lambda_ref_Lambda_ref_355_d709a(func)
    }
}

impl __function___policy_func_fn_ce7be {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d4ce7(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30962;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_208bf(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f4d38(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30964;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2a310(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_c8d22(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30966;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_2dc62(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_973c4(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30968;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_29e00(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_07564(__buf: *const __policy_storage) -> f64 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30970;
        __Cr___invoke_r_f64_Lambda_ref_Lambda_ref_355_f49ea(func)
    }
}

impl __function___policy_func_fn_20734 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_5f9b0(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30952;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_67d6f(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f1e2b(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30954;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_81d2b(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_1ef05(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30956;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_2f686(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_fe422(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30958;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_d2134(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_3b2f6(__buf: *const __policy_storage) -> f32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30960;
        __Cr___invoke_r_f32_Lambda_ref_Lambda_ref_355_f1b9a(func)
    }
}

impl __function___policy_func_fn_b9a34 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_0304c(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30939;
        __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_68cab(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_5c23b(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30941;
        __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_1ef03(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_f7d94(__buf: *const __policy_storage) -> i32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30943;
        __Cr___invoke_r_i32_Lambda_ref_Lambda_ref_355_79f72(func)
    }
}

impl __function___policy_func_fn_77e7a {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_ca6f8(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30975;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_558e3(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_af97f(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30979;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_c9e56(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_018b7(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30983;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_0e4b7(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_b1a44(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30989;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_33047(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_fa90a(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30993;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_fe3ec(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_c8ba9(
        __buf: *const __policy_storage,
    ) -> isize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30997;
        __Cr___invoke_r_isize_Lambda_ref_Lambda_ref_355_3315a(func)
    }
}

impl __function___policy_func_fn_33615 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_cb780(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30945;
        __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_c6508(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d979e(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30947;
        __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_6b310(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_91ea9(__buf: *const __policy_storage) -> u32 {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30949;
        __Cr___invoke_r_u32_Lambda_ref_Lambda_ref_355_bf044(func)
    }
}

impl __function___policy_func_fn_54a6b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_d813a(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31002;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_0d69b(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_a86ca(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31006;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_295c9(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_6c3be(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31010;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_b7381(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_86370(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31016;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_7c1db(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_39c4b(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31020;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_a0907(func)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_420dd(
        __buf: *const __policy_storage,
    ) -> usize {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_31024;
        __Cr___invoke_r_usize_Lambda_ref_Lambda_ref_355_17c38(func)
    }
}

impl __function___policy_func_fn_e53eb {
    #[inline]
    pub unsafe fn __call_func_fn(__buf: *const __policy_storage) -> MaybeLocal_Value {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut Option<unsafe fn() -> MaybeLocal_Value>;
        __invoke_r_MaybeLocal_Value_fn_ref(*func)
    }
}

impl __function___policy_func_fn_2b223 {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle_NameDictionary {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateNameDictionary_Lambda_2162;
        __invoke_r_d885(func, __args, __args_3)
    }
}

impl __function___policy_func_fn_f7572 {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle_OrderedHashMap {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashMap_Lambda_2195;
        __invoke_r_f098(func, __args, __args_3)
    }
}

impl __function___policy_func_fn_acb45 {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle_OrderedHashSet {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashSet_Lambda_2183;
        __invoke_r_0285(func, __args, __args_3)
    }
}

impl __function___policy_func_fn_47b81 {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut Isolate,
        __args_3: i32,
    ) -> Handle_OrderedNameDictionary {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedNameDictionary_Lambda_2172;
        __invoke_r_c4da(func, __args, __args_3)
    }
}

impl __function___policy_func_fn_55a87 {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_NameDictionary {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateNameDictionary_Lambda_2159;
        __invoke_r_b50f(func, __args, __args_3)
    }

    pub unsafe fn __call_func_Lambda_plain(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode_IntPtrT,
    ) -> TNode_NameDictionary {
        Self::__call_func_Lambda(p0, p1, *p2)
    }
}

impl __function___policy_func_fn_9eace {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_OrderedHashMap {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashMap_Lambda_2192;
        __invoke_r_2652(func, __args, __args_3)
    }

    pub unsafe fn __call_func_Lambda_plain(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode_IntPtrT,
    ) -> TNode_OrderedHashMap {
        Self::__call_func_Lambda(p0, p1, *p2)
    }
}

impl __function___policy_func_fn_eaecd {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_OrderedHashSet {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedHashSet_Lambda_2180;
        __invoke_r_e579(func, __args, __args_3)
    }

    pub unsafe fn __call_func_Lambda_plain(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode_IntPtrT,
    ) -> TNode_OrderedHashSet {
        Self::__call_func_Lambda(p0, p1, *p2)
    }
}

impl __function___policy_func_fn_4005b {
    #[inline]
    pub unsafe fn __call_func_Lambda(
        __buf: *const __policy_storage,
        __args: *mut CodeStubAssembler,
        __args_3: TNode_IntPtrT,
    ) -> TNode_OrderedNameDictionary {
        let func =
            &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestAllocateOrderedNameDictionary_Lambda_2169;
        __invoke_r_64ff(func, __args, __args_3)
    }

    pub unsafe fn __call_func_Lambda_plain(
        p0: *const __policy_storage,
        p1: *mut CodeStubAssembler,
        p2: *mut TNode_IntPtrT,
    ) -> TNode_OrderedNameDictionary {
        Self::__call_func_Lambda(p0, p1, *p2)
    }
}

impl __function___policy_func_fn_d3f08 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_01d22(
        __buf: *const __policy_storage,
    ) -> TNode_Smi {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestTestRunLazyTwice_Lambda;
        __invoke_r_TNode_Smi_Lambda_ref(func)
    }
}

impl __function___policy_func_fn_09693 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_ObservableNodeSta_ed210(
        __buf: *const __policy_storage,
        __args: *const Node,
        __args_3: *const ObservableNodeState,
    ) -> NodeObserver_Observation {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650;
        __invoke_r_Observation_7445(func, __args, __args_3)
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_869fb(__buf: *const __policy_storage) {}

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_88a7d(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_02c9e(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_68ee8(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_cbcd0(func);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_450_07507(__buf: *const __policy_storage) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123;
        __Cr___invoke_r_void_Lambda_ref_Lambda_ref_355_4ba1f(func);
    }
}

impl __function___policy_func_fn_801d3 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1ab76(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_146;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_6fb30(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_2c6f6(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_153;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_7b365(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_a35b4(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_173;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e938a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_d99d5(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_180;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_92f5f(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_f95a6(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_187;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_2c1c1(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_80c90(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_195;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_459c9(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_6c388(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_203;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_a158f(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_e4222(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_211;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_cdc3e(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_42f46(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_219;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_03838(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_9cf00(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_229;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_e87cc(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_576f2(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_236;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_35f3a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_b4933(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserSingleLines_Lambda_244;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_f5f3c(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_68f3c(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLines_Lambda_261;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_75a9a(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1404a(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLines_Lambda_272;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_66bbd(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_92339(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestRegexParserMultiLines_Lambda_285;
        __Cr___invoke_r_void_Lambda_ref_RegexParser_ref_Lambda_ref_RegexParser_ref_355_c9767(func, __args);
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_aa15b(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_eb989(
        __buf: *const __policy_storage,
        __args: *const RegexParser,
    ) {
    }
}

impl __function___policy_func_fn_a21a3 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_94e8c(
        __buf: *const __policy_storage,
        __args: *const Node,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small
            as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647;
        __invoke_r_void_Lambda_ref_const_Node_ptr(func, __args);
    }
}

impl __function___policy_func_fn_2857b {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_8dfe7(
        __buf: *const __policy_storage,
        __args: Local_Context,
        __args_3: Local_Message,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetLineNumber_Lambda;
        __invoke_r_void_Lambda_ref_e522(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_cda83(
        p0: *const __policy_storage,
        p1: *mut Local_Context,
        p2: *mut Local_Message,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_8dfe7(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_049a7(
        __buf: *const __policy_storage,
        __args: Local_Context,
        __args_3: Local_Message,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetStartColumn_Lambda;
        __invoke_r_void_Lambda_ref_893b(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_05278(
        p0: *const __policy_storage,
        p1: *mut Local_Context,
        p2: *mut Local_Message,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_049a7(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_ea5bd(
        __buf: *const __policy_storage,
        __args: Local_Context,
        __args_3: Local_Message,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetEndColumn_Lambda;
        __invoke_r_void_Lambda_ref_7ecb(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_2be49(
        p0: *const __policy_storage,
        p1: *mut Local_Context,
        p2: *mut Local_Message,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_ea5bd(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_eec84(
        __buf: *const __policy_storage,
        __args: Local_Context,
        __args_3: Local_Message,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetStartPosition_Lambda;
        __invoke_r_void_Lambda_ref_aebf(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_85fbe(
        p0: *const __policy_storage,
        p1: *mut Local_Context,
        p2: *mut Local_Message,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_eec84(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_060d8(
        __buf: *const __policy_storage,
        __args: Local_Context,
        __args_3: Local_Message,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetEndPosition_Lambda;
        __invoke_r_void_Lambda_ref_cc3f(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_98da5(
        p0: *const __policy_storage,
        p1: *mut Local_Context,
        p2: *mut Local_Message,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_060d8(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_b4f6b(
        __buf: *const __policy_storage,
        __args: Local_Context,
        __args_3: Local_Message,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetSource_Lambda;
        __invoke_r_void_Lambda_ref_abc4(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_fc44d(
        p0: *const __policy_storage,
        p1: *mut Local_Context,
        p2: *mut Local_Message,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_b4f6b(p0, *p1, *p2)
    }

    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_18da3(
        __buf: *const __policy_storage,
        __args: Local_Context,
        __args_3: Local_Message,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestMessageGetSourceLine_Lambda;
        __invoke_r_void_Lambda_ref_aee8(func, __args, __args_3);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_20ef1(
        p0: *const __policy_storage,
        p1: *mut Local_Context,
        p2: *mut Local_Message,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_Local_Context_ref_Local_Me_18da3(p0, *p1, *p2)
    }
}

impl __function___policy_func_fn_be504 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_IntPtrT_ref_450_67122(
        __buf: *const __policy_storage,
        __args: TNode_IntPtrT,
    ) {
        let func = *(*__buf).__large() as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda;
        __invoke_r_void_Lambda_ref_TNode_IntPtrT(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_IntPtrT_ref_450_ca712(
        p0: *const __policy_storage,
        p1: *mut TNode_IntPtrT,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_IntPtrT_ref_450_67122(p0, *p1)
    }
}

impl __function___policy_func_fn_8f259 {
    #[inline]
    pub unsafe fn __function___call_func_Lambda___policy_storage_ptr_TNode_JSAny_ref_450_7b7ad(
        __buf: *const __policy_storage,
        __args: TNode_JSAny,
    ) {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestArgumentsForEach_Lambda;
        __invoke_r_void_Lambda_ref_TNode_JSAny(func, __args);
    }

    pub unsafe fn __function___call_func_Lambda_plain___policy_storage_ptr_TNode_JSAny_ref_450_3c0e7(
        p0: *const __policy_storage,
        p1: *mut TNode_JSAny,
    ) {
        Self::__function___call_func_Lambda___policy_storage_ptr_TNode_JSAny_ref_450_7b7ad(p0, *p1)
    }
}

impl __function___policy_func_fn_76ccb {
    #[inline]
    pub unsafe fn __call_func_Lambda(__buf: *const __policy_storage) -> *mut rt::c_void {
        let func = &raw mut (*(__buf as *mut __policy_storage)).__small as *mut TestFastApiCallsString_Lambda_30934;
        __invoke_r_void_ptr_Lambda_ref(func)
    }
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_bf9e6(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30936,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_2d82d(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_2dcea);
        (*this).__policy_ = __policy::__function___create_Lambda_367_363eb();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_49c5e)
            as *mut __function___use_small_storage_Lambda_49c5e as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30936;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30936>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_01a06(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30937,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_b7e07(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ccfe5);
        (*this).__policy_ = __policy::__function___create_Lambda_367_44b32();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_3ca3e)
            as *mut __function___use_small_storage_Lambda_3ca3e as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30937;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30937>());
        }
    }
}

impl __function___policy_func_fn_ce7be {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_692e2(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30962,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_c138a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d4ce7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6df82();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_e8fd7)
            as *mut __function___use_small_storage_Lambda_e8fd7 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30962;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30962>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_20b53(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30964,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_54209(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f4d38);
        (*this).__policy_ = __policy::__function___create_Lambda_367_38204();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_4e1e4)
            as *mut __function___use_small_storage_Lambda_4e1e4 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30964;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30964>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8a881(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30966,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_3c1e0(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_c8d22);
        (*this).__policy_ = __policy::__function___create_Lambda_367_bfc97();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_bec1a)
            as *mut __function___use_small_storage_Lambda_bec1a as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30966;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30966>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2ca4d(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30968,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_301bb(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_973c4);
        (*this).__policy_ = __policy::__function___create_Lambda_367_60da3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_f40d2)
            as *mut __function___use_small_storage_Lambda_f40d2 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30968;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30968>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_858b9(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30970,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_d30e2(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_07564);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3b57b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c8b41)
            as *mut __function___use_small_storage_Lambda_c8b41 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30970;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30970>());
        }
    }
}

impl __function___policy_func_fn_20734 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_982c8(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30952,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_65cd0(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_5f9b0);
        (*this).__policy_ = __policy::__function___create_Lambda_367_06795();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_2d387)
            as *mut __function___use_small_storage_Lambda_2d387 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30952;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30952>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_eedfb(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30954,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_b2c2b(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f1e2b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d5c16();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_24b05)
            as *mut __function___use_small_storage_Lambda_24b05 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30954;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30954>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5d4a3(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30956,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_d4602(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_1ef05);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0d38a();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_4c90a)
            as *mut __function___use_small_storage_Lambda_4c90a as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30956;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30956>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_6c339(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30958,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_4350e(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_fe422);
        (*this).__policy_ = __policy::__function___create_Lambda_367_99d41();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_8f3d6)
            as *mut __function___use_small_storage_Lambda_8f3d6 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30958;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30958>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5ab63(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30960,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_63ee2(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_3b2f6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_979a7();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_3e636)
            as *mut __function___use_small_storage_Lambda_3e636 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30960;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30960>());
        }
    }
}

impl __function___policy_func_fn_b9a34 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_40f2a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30939,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_2aded(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_0304c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_1aaac();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_79bb5)
            as *mut __function___use_small_storage_Lambda_79bb5 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30939;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30939>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2fd1a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30941,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_1560b(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_5c23b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_00a43();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_bcea2)
            as *mut __function___use_small_storage_Lambda_bcea2 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30941;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30941>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e6643(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30943,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_0767e(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_f7d94);
        (*this).__policy_ = __policy::__function___create_Lambda_367_9bf64();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_d2ec2)
            as *mut __function___use_small_storage_Lambda_d2ec2 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30943;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30943>());
        }
    }
}

impl __function___policy_func_fn_77e7a {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e7b69(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30975,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_5f2ee(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_ca6f8);
        (*this).__policy_ = __policy::__function___create_Lambda_367_bd2fc();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_33c7d)
            as *mut __function___use_small_storage_Lambda_33c7d as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30975;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30975>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_96c5a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30979,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_81dfc(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_af97f);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b886f();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_25532)
            as *mut __function___use_small_storage_Lambda_25532 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30979;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30979>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_8f9a1(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30983,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_e9760(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_018b7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f4a3b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_ff8cd)
            as *mut __function___use_small_storage_Lambda_ff8cd as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30983;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30983>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_23fd8(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30989,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_b536c(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_b1a44);
        (*this).__policy_ = __policy::__function___create_Lambda_367_49c25();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_b721d)
            as *mut __function___use_small_storage_Lambda_b721d as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30989;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30989>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_93e47(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30993,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_e4342(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_fa90a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_30d95();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_e95fd)
            as *mut __function___use_small_storage_Lambda_e95fd as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30993;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30993>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_20d72(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30997,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_8b0b8(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_c8ba9);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f9b66();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_9c9e4)
            as *mut __function___use_small_storage_Lambda_9c9e4 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30997;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30997>());
        }
    }
}

impl __function___policy_func_fn_33615 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_88b3f(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30945,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_083f7(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_cb780);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7e691();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_0266e)
            as *mut __function___use_small_storage_Lambda_0266e as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30945;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30945>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c49e7(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30947,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_dbe64(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d979e);
        (*this).__policy_ = __policy::__function___create_Lambda_367_ec414();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_82493)
            as *mut __function___use_small_storage_Lambda_82493 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30947;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30947>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_e1a98(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30949,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_f296b(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_91ea9);
        (*this).__policy_ = __policy::__function___create_Lambda_367_4feb8();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_2f454)
            as *mut __function___use_small_storage_Lambda_2f454 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30949;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30949>());
        }
    }
}

impl __function___policy_func_fn_54a6b {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f1b04(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31002,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_79b7a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_d813a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d8bfedbc46ce0be0();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_18f40)
            as *mut __function___use_small_storage_Lambda_18f40 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31002;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31002>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_faa6a(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31006,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_36852(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_a86ca);
        (*this).__policy_ = __policy::__function___create_Lambda_367_c7ccc();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_7ca70)
            as *mut __function___use_small_storage_Lambda_7ca70 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31006;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31006>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d097b(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31010,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_bfaca(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_6c3be);
        (*this).__policy_ = __policy::__function___create_Lambda_367_40548();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_b089e)
            as *mut __function___use_small_storage_Lambda_b089e as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31010;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31010>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_83508(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31016,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_f948b(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_86370);
        (*this).__policy_ = __policy::__function___create_Lambda_367_00dab();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_edf06)
            as *mut __function___use_small_storage_Lambda_edf06 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31016;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31016>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f18eb(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31020,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_fa36e(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_39c4b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_713f9();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_722c2)
            as *mut __function___use_small_storage_Lambda_722c2 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31020;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31020>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_108ec(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_31024,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_3b980(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_420dd);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d2813();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_bac1f)
            as *mut __function___use_small_storage_Lambda_bac1f as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_31024;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_31024>());
        }
    }
}

impl __function___policy_func_fn_e53eb {
    #[inline]
    pub unsafe fn ctor_fn_0(this: *mut Self, __f: Option<unsafe fn() -> MaybeLocal_Value>) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __is_null_fn(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_fn);
        (*this).__policy_ = __policy::__function___create_fn_367_dd3d0();
        if (*(&mut rt::zeroed!(__use_small_storage_fn) as *mut __use_small_storage_fn as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut Option<unsafe fn() -> MaybeLocal_Value>, __f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<Option<unsafe fn() -> MaybeLocal_Value>>())
                    as *mut Option<unsafe fn() -> MaybeLocal_Value>,
                __f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_2b223 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateNameDictionary_Lambda_2162) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_227d1(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_26ed5();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_f09c8)
            as *mut __function___use_small_storage_Lambda_f09c8 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateNameDictionary_Lambda_2162;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateNameDictionary_Lambda_2162>());
        }
    }
}

impl __function___policy_func_fn_f7572 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateOrderedHashMap_Lambda_2195) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_56c9a(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_1c43e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_50061)
            as *mut __function___use_small_storage_Lambda_50061 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashMap_Lambda_2195;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashMap_Lambda_2195>());
        }
    }
}

impl __function___policy_func_fn_acb45 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateOrderedHashSet_Lambda_2183) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_7b1df(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f67d3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_a63ed)
            as *mut __function___use_small_storage_Lambda_a63ed as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashSet_Lambda_2183;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashSet_Lambda_2183>());
        }
    }
}

impl __function___policy_func_fn_47b81 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateOrderedNameDictionary_Lambda_2172) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_337c5(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_895a6();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_23572)
            as *mut __function___use_small_storage_Lambda_23572 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedNameDictionary_Lambda_2172;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedNameDictionary_Lambda_2172>());
        }
    }
}

impl __function___policy_func_fn_55a87 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateNameDictionary_Lambda_2159) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_dfe73(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f8954();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_f72c5)
            as *mut __function___use_small_storage_Lambda_f72c5 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateNameDictionary_Lambda_2159;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateNameDictionary_Lambda_2159>());
        }
    }
}

impl __function___policy_func_fn_9eace {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateOrderedHashMap_Lambda_2192) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_6cf0d(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain);
        (*this).__policy_ = __policy::__function___create_Lambda_367_e85b3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_03d3e)
            as *mut __function___use_small_storage_Lambda_03d3e as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashMap_Lambda_2192;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashMap_Lambda_2192>());
        }
    }
}

impl __function___policy_func_fn_eaecd {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateOrderedHashSet_Lambda_2180) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_159c5(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain);
        (*this).__policy_ = __policy::__function___create_Lambda_367_115d6();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_05f5d)
            as *mut __function___use_small_storage_Lambda_05f5d as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedHashSet_Lambda_2180;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedHashSet_Lambda_2180>());
        }
    }
}

impl __function___policy_func_fn_4005b {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestAllocateOrderedNameDictionary_Lambda_2169) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_b9549(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda_plain);
        (*this).__policy_ = __policy::__function___create_Lambda_367_48244();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_376bd)
            as *mut __function___use_small_storage_Lambda_376bd as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestAllocateOrderedNameDictionary_Lambda_2169;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestAllocateOrderedNameDictionary_Lambda_2169>());
        }
    }
}

impl __function___policy_func_fn_d3f08 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_c4539(
        this: *mut Self,
        __f: *mut TestTestRunLazyTwice_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_497c6(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_01d22);
        (*this).__policy_ = __policy::__function___create_Lambda_367_750ec();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_8d85e)
            as *mut __function___use_small_storage_Lambda_8d85e as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut TestTestRunLazyTwice_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TestTestRunLazyTwice_Lambda>()) as *mut TestTestRunLazyTwice_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_09693 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_be632(
        this: *mut Self,
        __f: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_f6e3b(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_ObservableNodeSta_ed210);
        (*this).__policy_ = __policy::__function___create_Lambda_367_980db();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_0fcc9)
            as *mut __function___use_small_storage_Lambda_0fcc9 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small
                    as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650>())
                    as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_0d5fa {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_9be58(
        this: *mut Self,
        __f: *mut TestFastApiCallsString_Lambda_30931,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_fbffa(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_869fb);
        (*this).__policy_ = __policy::__function___create_Lambda_367_fad51();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_f7e6d)
            as *mut __function___use_small_storage_Lambda_f7e6d as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30931;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30931>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_15517(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_4b5fe(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_88a7d);
        (*this).__policy_ = __policy::__function___create_Lambda_367_1464f();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_52e80)
            as *mut __function___use_small_storage_Lambda_52e80 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_11bf1(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_3ce46(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_68ee8);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2939e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_59cf1)
            as *mut __function___use_small_storage_Lambda_59cf1 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_27043(
        this: *mut Self,
        __f: *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_70ae5(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_450_07507);
        (*this).__policy_ = __policy::__function___create_Lambda_367_eb583();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_a0e56)
            as *mut __function___use_small_storage_Lambda_a0e56 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123>());
        }
    }
}

impl __function___policy_func_fn_801d3 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_be7d0(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_146,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_de951(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1ab76);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7200a();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c5838)
            as *mut __function___use_small_storage_Lambda_c5838 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_146;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_146>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ebf08(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_153,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_26978(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_2c6f6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_7f841();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_aa0e8)
            as *mut __function___use_small_storage_Lambda_aa0e8 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_153;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_153>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a4166(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_173,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_f56b4(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_a35b4);
        (*this).__policy_ = __policy::__function___create_Lambda_367_f50f9();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c27e7)
            as *mut __function___use_small_storage_Lambda_c27e7 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_173;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_173>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_badb3(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_180,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_92777(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_d99d5);
        (*this).__policy_ = __policy::__function___create_Lambda_367_2d6d3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_a4ea0)
            as *mut __function___use_small_storage_Lambda_a4ea0 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_180;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_180>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f3148(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_187,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_4e452(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_f95a6);
        (*this).__policy_ = __policy::__function___create_Lambda_367_210e2();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_87b82)
            as *mut __function___use_small_storage_Lambda_87b82 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_187;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_187>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_1a442(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_195,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_67f93(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_80c90);
        (*this).__policy_ = __policy::__function___create_Lambda_367_3001e();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_c8722)
            as *mut __function___use_small_storage_Lambda_c8722 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_195;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_195>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_27a33(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_203,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_cabc2(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_6c388);
        (*this).__policy_ = __policy::__function___create_Lambda_367_131c8();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_353c5)
            as *mut __function___use_small_storage_Lambda_353c5 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_203;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_203>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a908b(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_211,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_dee5c(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_e4222);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b92b6();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_fe1c7)
            as *mut __function___use_small_storage_Lambda_fe1c7 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_211;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_211>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_a4124(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_219,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_b26c0(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_42f46);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d50f1();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_32e44)
            as *mut __function___use_small_storage_Lambda_32e44 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_219;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_219>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_ea15c(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_229,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_5bc8f(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_9cf00);
        (*this).__policy_ = __policy::__function___create_Lambda_367_997b9();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_ce912)
            as *mut __function___use_small_storage_Lambda_ce912 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_229;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_229>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f4838(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_236,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_67840(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_576f2);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6cc6c();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_4045b)
            as *mut __function___use_small_storage_Lambda_4045b as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_236;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_236>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_914ba(
        this: *mut Self,
        __f: *mut TestRegexParserSingleLines_Lambda_244,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_8a3ce(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_b4933);
        (*this).__policy_ = __policy::__function___create_Lambda_367_d20bf();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_0eae8)
            as *mut __function___use_small_storage_Lambda_0eae8 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserSingleLines_Lambda_244;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserSingleLines_Lambda_244>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5773d(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLines_Lambda_261,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_95d8f(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_68f3c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_0cc0f();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_cedca)
            as *mut __function___use_small_storage_Lambda_cedca as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserMultiLines_Lambda_261;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserMultiLines_Lambda_261>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_01434(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLines_Lambda_272,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_636f3(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_1404a);
        (*this).__policy_ = __policy::__function___create_Lambda_367_6a41b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_cef44)
            as *mut __function___use_small_storage_Lambda_cef44 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserMultiLines_Lambda_272;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserMultiLines_Lambda_272>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_5fc6c(
        this: *mut Self,
        __f: *mut TestRegexParserMultiLines_Lambda_285,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_72b59(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_92339);
        (*this).__policy_ = __policy::__function___create_Lambda_367_33e7d();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_33818)
            as *mut __function___use_small_storage_Lambda_33818 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestRegexParserMultiLines_Lambda_285;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestRegexParserMultiLines_Lambda_285>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_861ef(this: *mut Self, __f: *mut Lambda_72) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_51e6b(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_aa15b);
        (*this).__policy_ = __policy::__function___create_Lambda_367_a2b67();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_795ab)
            as *mut __function___use_small_storage_Lambda_795ab as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut Lambda_72;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Lambda_72>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_33616(this: *mut Self, __f: *mut Lambda_99) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_8536b(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_RegexParser_ref_450_eb989);
        (*this).__policy_ = __policy::__function___create_Lambda_367_85ac3();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_dded4)
            as *mut __function___use_small_storage_Lambda_dded4 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut Lambda_99;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<Lambda_99>());
        }
    }
}

impl __function___policy_func_fn_a21a3 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cc335(
        this: *mut Self,
        __f: *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_64e92(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__function___call_func_Lambda___policy_storage_ptr_Node_ptr_450_94e8c);
        (*this).__policy_ = __policy::__function___create_Lambda_367_17a13();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_a3bc9)
            as *mut __function___use_small_storage_Lambda_a3bc9 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small
                as *mut FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647;
        } else {
            *(*this).__buf_.__large() =
                rt::operator_new(size_of::<FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647>());
        }
    }
}

impl __function___policy_func_fn_2857b {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_f6ebe(
        this: *mut Self,
        __f: *mut TestMessageGetLineNumber_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_ec89b(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_cda83);
        (*this).__policy_ = __policy::__function___create_Lambda_367_5e84b();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_41f5c)
            as *mut __function___use_small_storage_Lambda_41f5c as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetLineNumber_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetLineNumber_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_178ff(
        this: *mut Self,
        __f: *mut TestMessageGetStartColumn_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_12d17(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_05278);
        (*this).__policy_ = __policy::__function___create_Lambda_367_dc178();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_b3048)
            as *mut __function___use_small_storage_Lambda_b3048 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetStartColumn_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetStartColumn_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_b1008(
        this: *mut Self,
        __f: *mut TestMessageGetEndColumn_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_90667(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_2be49);
        (*this).__policy_ = __policy::__function___create_Lambda_367_19e6d();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_da541)
            as *mut __function___use_small_storage_Lambda_da541 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetEndColumn_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetEndColumn_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_76f6e(
        this: *mut Self,
        __f: *mut TestMessageGetStartPosition_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_e0a21(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_85fbe);
        (*this).__policy_ = __policy::__function___create_Lambda_367_26c57();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_775cd)
            as *mut __function___use_small_storage_Lambda_775cd as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetStartPosition_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetStartPosition_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_2554d(
        this: *mut Self,
        __f: *mut TestMessageGetEndPosition_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_472bb(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_98da5);
        (*this).__policy_ = __policy::__function___create_Lambda_367_03991();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_7211a)
            as *mut __function___use_small_storage_Lambda_7211a as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetEndPosition_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetEndPosition_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0a0c5(
        this: *mut Self,
        __f: *mut TestMessageGetSource_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_2a863(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_fc44d);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b9ded();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_8a2bf)
            as *mut __function___use_small_storage_Lambda_8a2bf as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetSource_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetSource_Lambda>());
        }
    }

    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_cbd8d(
        this: *mut Self,
        __f: *mut TestMessageGetSourceLine_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_ff5d1(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_Local_Context_ref_Local_Me_20ef1);
        (*this).__policy_ = __policy::__function___create_Lambda_367_bafe5();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_bbd85)
            as *mut __function___use_small_storage_Lambda_bbd85 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestMessageGetSourceLine_Lambda;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestMessageGetSourceLine_Lambda>());
        }
    }
}

impl __function___policy_func_fn_be504 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_d5cfe(
        this: *mut Self,
        __f: *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_9f4b2(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_IntPtrT_ref_450_ca712);
        (*this).__policy_ = __policy::__function___create_Lambda_367_dd65f();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_e7574)
            as *mut __function___use_small_storage_Lambda_e7574 as *const false_type))
            .__Cr_to_bool_const_97821()
        {
            rt::new_at(
                &raw mut (*this).__buf_.__small as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
                *__f,
            );
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda>())
                    as *mut CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_8f259 {
    #[inline]
    pub unsafe fn __function_ctor_Lambda_0_Lambda_ref_460_0a88b(
        this: *mut Self,
        __f: *mut TestArgumentsForEach_Lambda,
    ) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_8acb5(__f) {
            return;
        }
        (*this).__func_ =
            Some(Self::__function___call_func_Lambda_plain___policy_storage_ptr_TNode_JSAny_ref_450_3c0e7);
        (*this).__policy_ = __policy::__function___create_Lambda_367_b5286();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_9160e)
            as *mut __function___use_small_storage_Lambda_9160e as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            rt::new_at(&raw mut (*this).__buf_.__small as *mut TestArgumentsForEach_Lambda, *__f);
        } else {
            *(*this).__buf_.__large() = rt::new_at(
                rt::operator_new(size_of::<TestArgumentsForEach_Lambda>()) as *mut TestArgumentsForEach_Lambda,
                *__f,
            ) as *mut rt::c_void;
        }
    }
}

impl __function___policy_func_fn_76ccb {
    #[inline]
    pub unsafe fn ctor_Lambda_0(this: *mut Self, __f: *mut TestFastApiCallsString_Lambda_30934) {
        (*this).__policy_ = __policy::__function___create_empty_0c0a7();
        if __function___is_null_Lambda_Lambda_ref_100_4ae78(__f) {
            return;
        }
        (*this).__func_ = Some(Self::__call_func_Lambda);
        (*this).__policy_ = __policy::__function___create_Lambda_367_518e5();
        if (*(&mut rt::zeroed!(__function___use_small_storage_Lambda_be167)
            as *mut __function___use_small_storage_Lambda_be167 as *const true_type))
            .__Cr_to_bool_const_2a3e1()
        {
            &raw mut (*this).__buf_.__small as *mut TestFastApiCallsString_Lambda_30934;
        } else {
            *(*this).__buf_.__large() = rt::operator_new(size_of::<TestFastApiCallsString_Lambda_30934>());
        }
    }
}

impl __function___policy_func_fn_21674 {
    #[inline]
    pub unsafe fn new___policy_func_fn_ref(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_ce7be {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_20734 {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_b9a34 {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_77e7a {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_33615 {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_76ccb {
    #[inline]
    pub unsafe fn new(__f: *const Self) -> Self {
        let mut this = Self { __buf_: (*__f).__buf_, __func_: (*__f).__func_, __policy_: (*__f).__policy_ };
        if (*this.__policy_).__clone.is_some() {
            *this.__buf_.__large() = rt::known((*this.__policy_).__clone)(*(*__f).__buf_.__large());
        }
        this
    }
}

impl __function___policy_func_fn_ce7be {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_20734 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_b9a34 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_77e7a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_33615 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_2b223 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_f7572 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_acb45 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_47b81 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_55a87 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_9eace {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_eaecd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_4005b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_801d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_2857b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_76ccb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*(*this).__policy_).__destroy.is_some() {
            rt::known((*(*this).__policy_).__destroy)(*(*this).__buf_.__large());
        }
    }
}

impl __function___policy_func_fn_ce7be {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f64 { rt::known((*this).__func_)(&raw const (*this).__buf_) }
}

impl __function___policy_func_fn_20734 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f32 { rt::known((*this).__func_)(&raw const (*this).__buf_) }
}

impl __function___policy_func_fn_b9a34 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 { rt::known((*this).__func_)(&raw const (*this).__buf_) }
}

impl __function___policy_func_fn_77e7a {
    #[inline]
    pub unsafe fn call(this: *const Self) -> isize { rt::known((*this).__func_)(&raw const (*this).__buf_) }
}

impl __function___policy_func_fn_33615 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 { rt::known((*this).__func_)(&raw const (*this).__buf_) }
}

impl __function___policy_func_fn_2b223 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_NameDictionary {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_f7572 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_OrderedHashMap {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_acb45 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_OrderedHashSet {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_47b81 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_OrderedNameDictionary {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_55a87 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        __args_2: *mut TNode_IntPtrT,
    ) -> TNode_NameDictionary {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_9eace {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        __args_2: *mut TNode_IntPtrT,
    ) -> TNode_OrderedHashMap {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_eaecd {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        __args_2: *mut TNode_IntPtrT,
    ) -> TNode_OrderedHashSet {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_4005b {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        __args_2: *mut TNode_IntPtrT,
    ) -> TNode_OrderedNameDictionary {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2)
    }
}

impl __function___policy_func_fn_801d3 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const RegexParser) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args);
    }
}

impl __function___policy_func_fn_2857b {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Local_Context, __args_2: *mut Local_Message) {
        rt::known((*this).__func_)(&raw const (*this).__buf_, __args, __args_2);
    }
}

impl __function___policy_func_fn_76ccb {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void { rt::known((*this).__func_)(&raw const (*this).__buf_) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_a4a0b {
    pub __f_: __function___policy_func_fn_ce7be,
}

impl rt::Destroy for __Cr_function_fn_a4a0b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_a4a0b) { __Cr_function_fn_a4a0b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_47e44 {
    pub __f_: __function___policy_func_fn_20734,
}

impl rt::Destroy for __Cr_function_fn_47e44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_47e44) { __Cr_function_fn_47e44::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_a6173 {
    pub __f_: __function___policy_func_fn_b9a34,
}

impl rt::Destroy for __Cr_function_fn_a6173 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_a6173) { __Cr_function_fn_a6173::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_27e4c {
    pub __f_: __function___policy_func_fn_77e7a,
}

impl rt::Destroy for __Cr_function_fn_27e4c {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_27e4c) { __Cr_function_fn_27e4c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_6a01b {
    pub __f_: __function___policy_func_fn_33615,
}

impl rt::Destroy for __Cr_function_fn_6a01b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_6a01b) { __Cr_function_fn_6a01b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_01326 {
    pub __f_: __function___policy_func_fn_2b223,
}

impl rt::Destroy for __Cr_function_fn_01326 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_01326) { __Cr_function_fn_01326::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_42d1d {
    pub __f_: __function___policy_func_fn_f7572,
}

impl rt::Destroy for __Cr_function_fn_42d1d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_42d1d) { __Cr_function_fn_42d1d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_66bd4 {
    pub __f_: __function___policy_func_fn_acb45,
}

impl rt::Destroy for __Cr_function_fn_66bd4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_66bd4) { __Cr_function_fn_66bd4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_9d78a {
    pub __f_: __function___policy_func_fn_47b81,
}

impl rt::Destroy for __Cr_function_fn_9d78a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_9d78a) { __Cr_function_fn_9d78a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_f97b0 {
    pub __f_: __function___policy_func_fn_55a87,
}

impl rt::Destroy for __Cr_function_fn_f97b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_f97b0) { __Cr_function_fn_f97b0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_54b69 {
    pub __f_: __function___policy_func_fn_9eace,
}

impl rt::Destroy for __Cr_function_fn_54b69 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_54b69) { __Cr_function_fn_54b69::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_9cf59 {
    pub __f_: __function___policy_func_fn_eaecd,
}

impl rt::Destroy for __Cr_function_fn_9cf59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_9cf59) { __Cr_function_fn_9cf59::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_f4560 {
    pub __f_: __function___policy_func_fn_4005b,
}

impl rt::Destroy for __Cr_function_fn_f4560 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_f4560) { __Cr_function_fn_f4560::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_3a4ab {
    pub __f_: __function___policy_func_fn_801d3,
}

impl rt::Destroy for __Cr_function_fn_3a4ab {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_3a4ab) { __Cr_function_fn_3a4ab::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_7fdfb {
    pub __f_: __function___policy_func_fn_2857b,
}

impl rt::Destroy for __Cr_function_fn_7fdfb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_7fdfb) { __Cr_function_fn_7fdfb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_function_fn_fc2de {
    pub __f_: __function___policy_func_fn_76ccb,
}

impl rt::Destroy for __Cr_function_fn_fc2de {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_function_fn_fc2de) { __Cr_function_fn_fc2de::dtor(this) }
}

impl __Cr_function_fn_d717d {
    #[inline]
    pub unsafe fn new_function_fn_ref(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_21674::new___policy_func_fn_ref(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_a4a0b {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_ce7be::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_47e44 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_20734::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_a6173 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_b9a34::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_27e4c {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_77e7a::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_6a01b {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_33615::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_fc2de {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self { __f_: __function___policy_func_fn_76ccb::new(&raw const (*p1).__f_) }
    }
}

impl __Cr_function_fn_d717d {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_665e0(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30936,
    ) {
        __function___policy_func_fn_21674::__function_ctor_Lambda_0_Lambda_ref_460_bf9e6(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d8c72(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30937,
    ) {
        __function___policy_func_fn_21674::__function_ctor_Lambda_0_Lambda_ref_460_01a06(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_a4a0b {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_87e2c(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30962,
    ) {
        __function___policy_func_fn_ce7be::__function_ctor_Lambda_0_Lambda_ref_460_692e2(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9dbdd(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30964,
    ) {
        __function___policy_func_fn_ce7be::__function_ctor_Lambda_0_Lambda_ref_460_20b53(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_b4a22(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30966,
    ) {
        __function___policy_func_fn_ce7be::__function_ctor_Lambda_0_Lambda_ref_460_8a881(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_32016(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30968,
    ) {
        __function___policy_func_fn_ce7be::__function_ctor_Lambda_0_Lambda_ref_460_2ca4d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e979c(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30970,
    ) {
        __function___policy_func_fn_ce7be::__function_ctor_Lambda_0_Lambda_ref_460_858b9(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_47e44 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_227da(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30952,
    ) {
        __function___policy_func_fn_20734::__function_ctor_Lambda_0_Lambda_ref_460_982c8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9603a(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30954,
    ) {
        __function___policy_func_fn_20734::__function_ctor_Lambda_0_Lambda_ref_460_eedfb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_62c8e(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30956,
    ) {
        __function___policy_func_fn_20734::__function_ctor_Lambda_0_Lambda_ref_460_5d4a3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1e181(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30958,
    ) {
        __function___policy_func_fn_20734::__function_ctor_Lambda_0_Lambda_ref_460_6c339(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8927b(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30960,
    ) {
        __function___policy_func_fn_20734::__function_ctor_Lambda_0_Lambda_ref_460_5ab63(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_a6173 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9c265(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30939,
    ) {
        __function___policy_func_fn_b9a34::__function_ctor_Lambda_0_Lambda_ref_460_40f2a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_06173(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30941,
    ) {
        __function___policy_func_fn_b9a34::__function_ctor_Lambda_0_Lambda_ref_460_2fd1a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fcc48(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30943,
    ) {
        __function___policy_func_fn_b9a34::__function_ctor_Lambda_0_Lambda_ref_460_e6643(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_27e4c {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c679e(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30975,
    ) {
        __function___policy_func_fn_77e7a::__function_ctor_Lambda_0_Lambda_ref_460_e7b69(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_33250(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30979,
    ) {
        __function___policy_func_fn_77e7a::__function_ctor_Lambda_0_Lambda_ref_460_96c5a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4c081(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30983,
    ) {
        __function___policy_func_fn_77e7a::__function_ctor_Lambda_0_Lambda_ref_460_8f9a1(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_d060d(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30989,
    ) {
        __function___policy_func_fn_77e7a::__function_ctor_Lambda_0_Lambda_ref_460_23fd8(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_02b25(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30993,
    ) {
        __function___policy_func_fn_77e7a::__function_ctor_Lambda_0_Lambda_ref_460_93e47(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4e441(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30997,
    ) {
        __function___policy_func_fn_77e7a::__function_ctor_Lambda_0_Lambda_ref_460_20d72(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_6a01b {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_09938(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30945,
    ) {
        __function___policy_func_fn_33615::__function_ctor_Lambda_0_Lambda_ref_460_88b3f(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_dc056(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30947,
    ) {
        __function___policy_func_fn_33615::__function_ctor_Lambda_0_Lambda_ref_460_c49e7(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_fcf29(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30949,
    ) {
        __function___policy_func_fn_33615::__function_ctor_Lambda_0_Lambda_ref_460_e1a98(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_44e11 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_48ee2(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31002,
    ) {
        __function___policy_func_fn_54a6b::__function_ctor_Lambda_0_Lambda_ref_460_f1b04(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_7d7dc(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31006,
    ) {
        __function___policy_func_fn_54a6b::__function_ctor_Lambda_0_Lambda_ref_460_faa6a(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c51be(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31010,
    ) {
        __function___policy_func_fn_54a6b::__function_ctor_Lambda_0_Lambda_ref_460_d097b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4ddd8(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31016,
    ) {
        __function___policy_func_fn_54a6b::__function_ctor_Lambda_0_Lambda_ref_460_83508(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_037fc(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31020,
    ) {
        __function___policy_func_fn_54a6b::__function_ctor_Lambda_0_Lambda_ref_460_f18eb(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_8c1c9(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_31024,
    ) {
        __function___policy_func_fn_54a6b::__function_ctor_Lambda_0_Lambda_ref_460_108ec(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_3bd7d {
    #[inline]
    pub unsafe fn ctor_fn_void(this: *mut Self, __f: Option<unsafe fn() -> MaybeLocal_Value>) {
        __function___policy_func_fn_e53eb::ctor_fn_0(&raw mut (*this).__f_, __f);
    }
}

impl __Cr_function_fn_01326 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateNameDictionary_Lambda_2162) {
        __function___policy_func_fn_2b223::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_42d1d {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateOrderedHashMap_Lambda_2195) {
        __function___policy_func_fn_f7572::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_66bd4 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateOrderedHashSet_Lambda_2183) {
        __function___policy_func_fn_acb45::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_9d78a {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateOrderedNameDictionary_Lambda_2172) {
        __function___policy_func_fn_47b81::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_f97b0 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateNameDictionary_Lambda_2159) {
        __function___policy_func_fn_55a87::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_54b69 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateOrderedHashMap_Lambda_2192) {
        __function___policy_func_fn_9eace::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_9cf59 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateOrderedHashSet_Lambda_2180) {
        __function___policy_func_fn_eaecd::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_f4560 {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestAllocateOrderedNameDictionary_Lambda_2169) {
        __function___policy_func_fn_4005b::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_2a477 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f1be2(this: *mut Self, mut __f: TestTestRunLazyTwice_Lambda) {
        __function___policy_func_fn_d3f08::__function_ctor_Lambda_0_Lambda_ref_460_c4539(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_83bf0 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_73247(
        this: *mut Self,
        mut __f: FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_650,
    ) {
        __function___policy_func_fn_09693::__function_ctor_Lambda_0_Lambda_ref_460_be632(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_d0930 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4313a(
        this: *mut Self,
        mut __f: TestFastApiCallsString_Lambda_30931,
    ) {
        __function___policy_func_fn_0d5fa::__function_ctor_Lambda_0_Lambda_ref_460_9be58(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e994b(
        this: *mut Self,
        mut __f: TestDeepFreezesJSApiObjectWithDelegate_Lambda_32102,
    ) {
        __function___policy_func_fn_0d5fa::__function_ctor_Lambda_0_Lambda_ref_460_15517(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a7e42(
        this: *mut Self,
        mut __f: TestDeepFreezesJSApiObjectWithDelegate_Lambda_32113,
    ) {
        __function___policy_func_fn_0d5fa::__function_ctor_Lambda_0_Lambda_ref_460_11bf1(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_838f7(
        this: *mut Self,
        mut __f: TestDeepFreezesJSApiObjectWithDelegate_Lambda_32123,
    ) {
        __function___policy_func_fn_0d5fa::__function_ctor_Lambda_0_Lambda_ref_460_27043(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_3a4ab {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_cc568(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_146,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_be7d0(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_74410(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_153,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_ebf08(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2abee(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_173,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_a4166(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_aa656(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_180,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_badb3(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2784f(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_187,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_f3148(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c2f67(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_195,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_1a442(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_906bb(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_203,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_27a33(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_e6f6f(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_211,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_a908b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_301d2(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_219,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_a4124(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_3b201(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_229,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_ea15c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a8471(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_236,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_f4838(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_16367(
        this: *mut Self,
        mut __f: TestRegexParserSingleLines_Lambda_244,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_914ba(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c5b8b(
        this: *mut Self,
        mut __f: TestRegexParserMultiLines_Lambda_261,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_5773d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_cf093(
        this: *mut Self,
        mut __f: TestRegexParserMultiLines_Lambda_272,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_01434(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4ea5a(
        this: *mut Self,
        mut __f: TestRegexParserMultiLines_Lambda_285,
    ) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_5fc6c(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_a36d1(this: *mut Self, mut __f: Lambda_72) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_861ef(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_40097(this: *mut Self, mut __f: Lambda_99) {
        __function___policy_func_fn_801d3::__function_ctor_Lambda_0_Lambda_ref_460_33616(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_addf3 {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_f6fc9(
        this: *mut Self,
        mut __f: FastJSWasmCallTester_CompileRunWithJSWasmCallNodeObserver_Lambda_647,
    ) {
        __function___policy_func_fn_a21a3::__function_ctor_Lambda_0_Lambda_ref_460_cc335(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_7fdfb {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_1bbf6(this: *mut Self, mut __f: TestMessageGetLineNumber_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_f6ebe(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_c202f(this: *mut Self, mut __f: TestMessageGetStartColumn_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_178ff(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2c14e(this: *mut Self, mut __f: TestMessageGetEndColumn_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_b1008(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_9f2f4(this: *mut Self, mut __f: TestMessageGetStartPosition_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_76f6e(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_78fdf(this: *mut Self, mut __f: TestMessageGetEndPosition_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_2554d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_2ee97(this: *mut Self, mut __f: TestMessageGetSource_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_0a0c5(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_5096b(this: *mut Self, mut __f: TestMessageGetSourceLine_Lambda) {
        __function___policy_func_fn_2857b::__function_ctor_Lambda_0_Lambda_ref_460_cbd8d(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_dc6de {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_81114(
        this: *mut Self,
        mut __f: CallFunctionWithStackPointerChecks_Handle_Smi_490e_Lambda,
    ) {
        __function___policy_func_fn_be504::__function_ctor_Lambda_0_Lambda_ref_460_d5cfe(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_12ddf {
    #[inline]
    pub unsafe fn __Cr_ctor_Lambda_void_Lambda_647_4fcd0(this: *mut Self, mut __f: TestArgumentsForEach_Lambda) {
        __function___policy_func_fn_8f259::__function_ctor_Lambda_0_Lambda_ref_460_0a88b(
            &raw mut (*this).__f_,
            &raw mut __f,
        );
    }
}

impl __Cr_function_fn_fc2de {
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, mut __f: TestFastApiCallsString_Lambda_30934) {
        __function___policy_func_fn_76ccb::ctor_Lambda_0(&raw mut (*this).__f_, &raw mut __f);
    }
}

impl __Cr_function_fn_a4a0b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_ce7be::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_47e44 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_20734::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_a6173 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_b9a34::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_27e4c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_77e7a::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_6a01b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_33615::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_01326 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_2b223::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_42d1d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_f7572::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_66bd4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_acb45::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_9d78a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_47b81::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_f97b0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_55a87::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_54b69 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_9eace::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_9cf59 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_eaecd::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_f4560 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_4005b::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_3a4ab {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_801d3::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_7fdfb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_2857b::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_fc2de {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __function___policy_func_fn_76ccb::dtor(&raw mut (*this).__f_); }
}

impl __Cr_function_fn_a4a0b {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f64 { __function___policy_func_fn_ce7be::call(&raw const (*this).__f_) }
}

impl __Cr_function_fn_47e44 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> f32 { __function___policy_func_fn_20734::call(&raw const (*this).__f_) }
}

impl __Cr_function_fn_a6173 {
    #[inline]
    pub unsafe fn call(this: *const Self) -> i32 { __function___policy_func_fn_b9a34::call(&raw const (*this).__f_) }
}

impl __Cr_function_fn_27e4c {
    #[inline]
    pub unsafe fn call(this: *const Self) -> isize { __function___policy_func_fn_77e7a::call(&raw const (*this).__f_) }
}

impl __Cr_function_fn_6a01b {
    #[inline]
    pub unsafe fn call(this: *const Self) -> u32 { __function___policy_func_fn_33615::call(&raw const (*this).__f_) }
}

impl __Cr_function_fn_01326 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_NameDictionary {
        __function___policy_func_fn_2b223::call(&raw const (*this).__f_, __args, __args_2)
    }
}

impl __Cr_function_fn_42d1d {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_OrderedHashMap {
        __function___policy_func_fn_f7572::call(&raw const (*this).__f_, __args, __args_2)
    }
}

impl __Cr_function_fn_66bd4 {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_OrderedHashSet {
        __function___policy_func_fn_acb45::call(&raw const (*this).__f_, __args, __args_2)
    }
}

impl __Cr_function_fn_9d78a {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *mut Isolate, __args_2: i32) -> Handle_OrderedNameDictionary {
        __function___policy_func_fn_47b81::call(&raw const (*this).__f_, __args, __args_2)
    }
}

impl __Cr_function_fn_f97b0 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        mut __args_2: TNode_IntPtrT,
    ) -> TNode_NameDictionary {
        __function___policy_func_fn_55a87::call(&raw const (*this).__f_, __args, &raw mut __args_2)
    }
}

impl __Cr_function_fn_54b69 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        mut __args_2: TNode_IntPtrT,
    ) -> TNode_OrderedHashMap {
        __function___policy_func_fn_9eace::call(&raw const (*this).__f_, __args, &raw mut __args_2)
    }
}

impl __Cr_function_fn_9cf59 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        mut __args_2: TNode_IntPtrT,
    ) -> TNode_OrderedHashSet {
        __function___policy_func_fn_eaecd::call(&raw const (*this).__f_, __args, &raw mut __args_2)
    }
}

impl __Cr_function_fn_f4560 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        __args: *mut CodeStubAssembler,
        mut __args_2: TNode_IntPtrT,
    ) -> TNode_OrderedNameDictionary {
        __function___policy_func_fn_4005b::call(&raw const (*this).__f_, __args, &raw mut __args_2)
    }
}

impl __Cr_function_fn_3a4ab {
    #[inline]
    pub unsafe fn call(this: *const Self, __args: *const RegexParser) {
        __function___policy_func_fn_801d3::call(&raw const (*this).__f_, __args);
    }
}

impl __Cr_function_fn_7fdfb {
    #[inline]
    pub unsafe fn call(this: *const Self, mut __args: Local_Context, mut __args_2: Local_Message) {
        __function___policy_func_fn_2857b::call(&raw const (*this).__f_, &raw mut __args, &raw mut __args_2);
    }
}

impl __Cr_function_fn_fc2de {
    #[inline]
    pub unsafe fn call(this: *const Self) -> *mut rt::c_void {
        __function___policy_func_fn_76ccb::call(&raw const (*this).__f_)
    }
}
