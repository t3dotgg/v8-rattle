// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/torque/test-torque.cc

use crate::builtin_definitions::builtin;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_isolate::{Isolate, Isolate_UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::__functional::function::__Cr_function_7c2b3;
use crate::lib::__memory::allocator::allocator;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{BoolT, Int32T, TNode, Uint16T, Uint32T, Uint8T, UintPtrT, Word32T};
use crate::src::common::globals::JSParameterCount;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::Cast_Smi_Object_Tagged;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Boolean, Undefined};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::ReadOnly;
use crate::src::objects::union::{Union_Smi_Object_aab6, internal_Union_e13b5};
use crate::test_::cctest::cctest::{CcTest, LocalContext};
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    __Cr_source_location___impl_value_1963a, __Cr_source_location___impl_value_3e515,
    __Cr_source_location___impl_value_47895, __Cr_source_location___impl_value_540f4,
    __Cr_source_location___impl_value_5ee54, __Cr_source_location___impl_value_6afa9,
    __Cr_source_location___impl_value_7a098, __Cr_source_location___impl_value_7e2be,
    __Cr_source_location___impl_value_8293b, __Cr_source_location___impl_value_b3f52,
    __Cr_source_location___impl_value_baa3e, __Cr_source_location___impl_value_c02fb,
    __Cr_source_location___impl_value_ca8d1, __Cr_source_location___impl_value_d5818,
    __Cr_source_location___impl_value_d7589, __Cr_source_location___impl_value_e253f,
    __Cr_source_location___impl_value_e3a3e,
};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTorqueAssembler {
    pub base: CodeStubAssembler,
}

impl rt::Destroy for TestTorqueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestTorqueAssembler) { TestTorqueAssembler::dtor(this) }
}

impl TestTorqueAssembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeStubAssembler::dtor(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::ctor(this as *mut CodeStubAssembler, state);
    }
}

pub unsafe fn TestTestConstexpr1() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestConstexpr1(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestConstexpr1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestConstexpr1() {
    CcTest::ctor(
        register_test_TestConstexpr1.p(),
        Some(TestTestConstexpr1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestConstexpr1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestConstexpr1.p());
}

pub unsafe fn TestTestConstexprIf() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestConstexprIf(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestConstexprIf: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestConstexprIf() {
    CcTest::ctor(
        register_test_TestConstexprIf.p(),
        Some(TestTestConstexprIf),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestConstexprIf".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestConstexprIf.p());
}

pub unsafe fn TestTestConstexprReturn() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestConstexprReturn(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestConstexprReturn: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestConstexprReturn() {
    CcTest::ctor(
        register_test_TestConstexprReturn.p(),
        Some(TestTestConstexprReturn),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestConstexprReturn".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestConstexprReturn.p());
}

pub unsafe fn TestTestGotoLabel() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(TorqueGeneratedExportedMacrosAssembler::TestGotoLabel(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::CheckCall(ft, DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(ft)));
}

pub static register_test_TestGotoLabel: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestGotoLabel() {
    CcTest::ctor(
        register_test_TestGotoLabel.p(),
        Some(TestTestGotoLabel),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGotoLabel".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestGotoLabel.p());
}

pub unsafe fn TestTestGotoLabelWithOneParameter() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(TorqueGeneratedExportedMacrosAssembler::TestGotoLabelWithOneParameter(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::CheckCall(ft, DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(ft)));
}

pub static register_test_TestGotoLabelWithOneParameter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestGotoLabelWithOneParameter() {
    CcTest::ctor(
        register_test_TestGotoLabelWithOneParameter.p(),
        Some(TestTestGotoLabelWithOneParameter),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGotoLabelWithOneParameter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestGotoLabelWithOneParameter.p());
}

pub unsafe fn TestTestGotoLabelWithTwoParameters() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(TorqueGeneratedExportedMacrosAssembler::TestGotoLabelWithTwoParameters(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::CheckCall(ft, DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(ft)));
}

pub static register_test_TestGotoLabelWithTwoParameters: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestGotoLabelWithTwoParameters() {
    CcTest::ctor(
        register_test_TestGotoLabelWithTwoParameters.p(),
        Some(TestTestGotoLabelWithTwoParameters),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGotoLabelWithTwoParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestGotoLabelWithTwoParameters.p());
}

pub unsafe fn TestTestPartiallyUnusedLabel() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(TorqueGeneratedExportedMacrosAssembler::TestPartiallyUnusedLabel(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::CheckCall(ft, DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(ft)));
}

pub static register_test_TestPartiallyUnusedLabel: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestPartiallyUnusedLabel() {
    CcTest::ctor(
        register_test_TestPartiallyUnusedLabel.p(),
        Some(TestTestPartiallyUnusedLabel),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestPartiallyUnusedLabel".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestPartiallyUnusedLabel.p());
}

pub unsafe fn TestTestBuiltinSpecialization() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestBuiltinSpecialization(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestBuiltinSpecialization: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestBuiltinSpecialization() {
    CcTest::ctor(
        register_test_TestBuiltinSpecialization.p(),
        Some(TestTestBuiltinSpecialization),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBuiltinSpecialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestBuiltinSpecialization.p());
}

pub unsafe fn TestTestMacroSpecialization() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestMacroSpecialization(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestMacroSpecialization: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestMacroSpecialization() {
    CcTest::ctor(
        register_test_TestMacroSpecialization.p(),
        Some(TestTestMacroSpecialization),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestMacroSpecialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestMacroSpecialization.p());
}

pub unsafe fn TestTestFunctionPointers() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(TorqueGeneratedExportedMacrosAssembler::TestFunctionPointers(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
            context,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::CheckCall(ft, DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(ft)));
}

pub static register_test_TestFunctionPointers: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFunctionPointers() {
    CcTest::ctor(
        register_test_TestFunctionPointers.p(),
        Some(TestTestFunctionPointers),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestFunctionPointers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFunctionPointers.p());
}

pub unsafe fn TestTestTernaryOperator() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let arg = CodeAssembler::Parameter_Smi(
        &raw mut (*m).base.base_CodeAssembler,
        1,
        SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_8293b.p() }),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(TorqueGeneratedExportedMacrosAssembler::TestTernaryOperator(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
            arg,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result1 = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Smi>(ft, Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(-5), isolate))
            .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -15,
        Cast_Smi_Object_Tagged(result1.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"-15 == Cast<Smi>(*result1).value()");
    let result2 = DirectHandle::<Object>::internal_new_T_674_f08ef(
        FunctionTester::Call_T_37::<Smi>(ft, Handle::<Smi>::new_Tagged_Smi_Isolate_ptr(Smi::FromInt(3), isolate))
            .ToHandleChecked(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        103,
        Cast_Smi_Object_Tagged(result2.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"103 == Cast<Smi>(*result2).value()");
}

pub static register_test_TestTernaryOperator: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestTernaryOperator() {
    CcTest::ctor(
        register_test_TestTernaryOperator.p(),
        Some(TestTestTernaryOperator),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestTernaryOperator".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestTernaryOperator.p());
}

pub unsafe fn TestTestFunctionPointerToGeneric() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestFunctionPointerToGeneric(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestFunctionPointerToGeneric: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFunctionPointerToGeneric() {
    CcTest::ctor(
        register_test_TestFunctionPointerToGeneric.p(),
        Some(TestTestFunctionPointerToGeneric),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestFunctionPointerToGeneric".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFunctionPointerToGeneric.p());
}

pub unsafe fn TestTestUnsafeCast() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let temp = TNode::<Object>::new_T::<Smi>(CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, 0));
    let n = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, 10);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Boolean>(TorqueGeneratedExportedMacrosAssembler::TestUnsafeCast(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler::UncheckedCast::<Object, Context>(&raw mut (*m).base.base_CodeAssembler, temp),
            CodeAssembler::UncheckedCast::<Smi, internal_Union_e13b5<Smi, HeapNumber>>(
                &raw mut (*m).base.base_CodeAssembler,
                n,
            ),
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::CheckCall(ft, DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::true_value(ft)));
}

pub static register_test_TestUnsafeCast: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestUnsafeCast() {
    CcTest::ctor(
        register_test_TestUnsafeCast.p(),
        Some(TestTestUnsafeCast),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestUnsafeCast".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestUnsafeCast.p());
}

pub unsafe fn TestTestHexLiteral() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestHexLiteral(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestHexLiteral: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestHexLiteral() {
    CcTest::ctor(
        register_test_TestHexLiteral.p(),
        Some(TestTestHexLiteral),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestHexLiteral".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestHexLiteral.p());
}

pub unsafe fn TestTestModuleConstBindings() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestModuleConstBindings(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestModuleConstBindings: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestModuleConstBindings() {
    CcTest::ctor(
        register_test_TestModuleConstBindings.p(),
        Some(TestTestModuleConstBindings),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestModuleConstBindings".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestModuleConstBindings.p());
}

pub unsafe fn TestTestLocalConstBindings() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestLocalConstBindings(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestLocalConstBindings: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestLocalConstBindings() {
    CcTest::ctor(
        register_test_TestLocalConstBindings.p(),
        Some(TestTestLocalConstBindings),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestLocalConstBindings".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestLocalConstBindings.p());
}

pub unsafe fn TestTestForLoop() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestForLoop(&raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestForLoop: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestForLoop() {
    CcTest::ctor(
        register_test_TestForLoop.p(),
        Some(TestTestForLoop),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestForLoop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestForLoop.p());
}

pub unsafe fn TestTestTypeswitch() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestTypeswitch(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestTypeswitch: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestTypeswitch() {
    CcTest::ctor(
        register_test_TestTypeswitch.p(),
        Some(TestTestTypeswitch),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestTypeswitch".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestTypeswitch.p());
}

pub unsafe fn TestTestGenericOverload() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestGenericOverload(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestGenericOverload: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestGenericOverload() {
    CcTest::ctor(
        register_test_TestGenericOverload.p(),
        Some(TestTestGenericOverload),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGenericOverload".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestGenericOverload.p());
}

pub unsafe fn TestTestEquality() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestEquality(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestEquality: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestEquality() {
    CcTest::ctor(
        register_test_TestEquality.p(),
        Some(TestTestEquality),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestEquality".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestEquality.p());
}

pub unsafe fn TestTestLogicalOperators() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestLogicalOperators(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestLogicalOperators: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestLogicalOperators() {
    CcTest::ctor(
        register_test_TestLogicalOperators.p(),
        Some(TestTestLogicalOperators),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestLogicalOperators".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestLogicalOperators.p());
}

pub unsafe fn TestTestOtherwiseAndLabels() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestOtherwiseWithCode1(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    TorqueGeneratedExportedMacrosAssembler::TestOtherwiseWithCode2(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    TorqueGeneratedExportedMacrosAssembler::TestOtherwiseWithCode3(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    TorqueGeneratedExportedMacrosAssembler::TestForwardLabel(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestOtherwiseAndLabels: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestOtherwiseAndLabels() {
    CcTest::ctor(
        register_test_TestOtherwiseAndLabels.p(),
        Some(TestTestOtherwiseAndLabels),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestOtherwiseAndLabels".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestOtherwiseAndLabels.p());
}

pub unsafe fn TestTestCatch1() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestCatch1(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestCatch1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCatch1() {
    CcTest::ctor(
        register_test_TestCatch1.p(),
        Some(TestTestCatch1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCatch1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestCatch1.p());
}

pub unsafe fn TestTestCatch2() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestCatch2(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestCatch2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCatch2() {
    CcTest::ctor(
        register_test_TestCatch2.p(),
        Some(TestTestCatch2),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCatch2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestCatch2.p());
}

pub unsafe fn TestTestCatch3() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestCatch3(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestCatch3: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCatch3() {
    CcTest::ctor(
        register_test_TestCatch3.p(),
        Some(TestTestCatch3),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCatch3".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestCatch3.p());
}

pub unsafe fn TestTestLookup() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestQualifiedAccess(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestLookup: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestLookup() {
    CcTest::ctor(
        register_test_TestLookup.p(),
        Some(TestTestLookup),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestLookup.p());
}

pub unsafe fn TestTestFrame1() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestFrame1(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestFrame1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestFrame1() {
    CcTest::ctor(
        register_test_TestFrame1.p(),
        Some(TestTestFrame1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestFrame1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestFrame1.p());
}

pub unsafe fn TestTestNew() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestNew(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestNew: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestNew() {
    CcTest::ctor(
        register_test_TestNew.p(),
        Some(TestTestNew),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestNew".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestNew.p());
}

pub unsafe fn TestTestStructConstructor() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestStructConstructor(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestStructConstructor: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestStructConstructor() {
    CcTest::ctor(
        register_test_TestStructConstructor.p(),
        Some(TestTestStructConstructor),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestStructConstructor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestStructConstructor.p());
}

pub unsafe fn TestTestNewFixedArrayFromSpread() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestNewFixedArrayFromSpread(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestNewFixedArrayFromSpread: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestNewFixedArrayFromSpread() {
    CcTest::ctor(
        register_test_TestNewFixedArrayFromSpread.p(),
        Some(TestTestNewFixedArrayFromSpread),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestNewFixedArrayFromSpread".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestNewFixedArrayFromSpread.p());
}

pub unsafe fn TestTestSlices() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestSlices(&raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestSlices: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestSlices() {
    CcTest::ctor(
        register_test_TestSlices.p(),
        Some(TestTestSlices),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestSlices".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestSlices.p());
}

pub unsafe fn TestTestSliceEnumeration() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestSliceEnumeration(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestSliceEnumeration: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestSliceEnumeration() {
    CcTest::ctor(
        register_test_TestSliceEnumeration.p(),
        Some(TestTestSliceEnumeration),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestSliceEnumeration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestSliceEnumeration.p());
}

pub unsafe fn TestTestStaticAssert() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestStaticAssert(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestStaticAssert: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestStaticAssert() {
    CcTest::ctor(
        register_test_TestStaticAssert.p(),
        Some(TestTestStaticAssert),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestStaticAssert".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestStaticAssert.p());
}

pub unsafe fn TestTestRedundantArrayElementCheck() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(TorqueGeneratedExportedMacrosAssembler::TestRedundantArrayElementCheck(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler::UncheckedCast::<Context, Context>(
                &raw mut (*m).base.base_CodeAssembler,
                CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
            ),
        )),
    );
    CodeAssemblerTester::GenerateCode(asm_tester);
}

pub static register_test_TestRedundantArrayElementCheck: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestRedundantArrayElementCheck() {
    CcTest::ctor(
        register_test_TestRedundantArrayElementCheck.p(),
        Some(TestTestRedundantArrayElementCheck),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestRedundantArrayElementCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestRedundantArrayElementCheck.p());
}

pub unsafe fn TestTestRedundantSmiCheck() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(TorqueGeneratedExportedMacrosAssembler::TestRedundantSmiCheck(
            &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
            CodeAssembler::UncheckedCast::<Context, Context>(
                &raw mut (*m).base.base_CodeAssembler,
                CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
            ),
        )),
    );
    CodeAssemblerTester::GenerateCode(asm_tester);
}

pub static register_test_TestRedundantSmiCheck: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestRedundantSmiCheck() {
    CcTest::ctor(
        register_test_TestRedundantSmiCheck.p(),
        Some(TestTestRedundantSmiCheck),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestRedundantSmiCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestRedundantSmiCheck.p());
}

pub unsafe fn TestTestGenericStruct1() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestGenericStruct1(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestGenericStruct1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestGenericStruct1() {
    CcTest::ctor(
        register_test_TestGenericStruct1.p(),
        Some(TestTestGenericStruct1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGenericStruct1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestGenericStruct1.p());
}

pub unsafe fn TestTestGenericStruct2() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor(asm_tester, isolate, c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<Smi>(
            TorqueGeneratedExportedMacrosAssembler::TestGenericStruct2(
                &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
            )
            .snd
            .fst,
        ),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        0,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestGenericStruct2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestGenericStruct2() {
    CcTest::ctor(
        register_test_TestGenericStruct2.p(),
        Some(TestTestGenericStruct2),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGenericStruct2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestGenericStruct2.p());
}

pub unsafe fn TestTestBitFieldLoad() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 5;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    // Untag all of the parameters to get plain integer values.
    let val = CodeAssembler::UncheckedCast::<Uint32T, Uint8T>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e253f.p() }),
                ),
            )),
        ),
    );
    let expected_a = CodeAssembler::UncheckedCast::<Uint32T, BoolT>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_1963a.p() }),
                ),
            )),
        ),
    );
    let expected_b = CodeAssembler::UncheckedCast::<Uint32T, Uint16T>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    3,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ca8d1.p() }),
                ),
            )),
        ),
    );
    let expected_c = CodeAssembler::UncheckedCast::<Uint32T, Uint32T>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    4,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_c02fb.p() }),
                ),
            )),
        ),
    );
    let expected_d = CodeAssembler::UncheckedCast::<Uint32T, BoolT>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    5,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7e2be.p() }),
                ),
            )),
        ),
    );
    // Call the Torque-defined macro, which verifies that reading each bitfield
    // out of val yields the correct result.
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldLoad(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        val,
        expected_a,
        expected_b,
        expected_c,
        expected_d,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // Test every possible bit combination for this 8-bit value.
    let mut a: i32 = 0;
    while a <= 1 {
        let mut b: i32 = 0;
        while b <= 7 {
            let mut c: i32 = 0;
            while c <= 7 {
                let mut d: i32 = 0;
                while d <= 1 {
                    let val = a | ((b & 7) << 1) | (c << 4) | (d << 7);
                    FunctionTester::Call_Handle_Object_b904(
                        ft,
                        FunctionTester::Val(ft, val as f64),
                        FunctionTester::Val(ft, a as f64),
                        FunctionTester::Val(ft, b as f64),
                        FunctionTester::Val(ft, c as f64),
                        FunctionTester::Val(ft, d as f64),
                    );
                    d = d.wrapping_add(1);
                }
                c = c.wrapping_add(1);
            }
            b = b.wrapping_add(1);
        }
        a = a.wrapping_add(1);
    }
}

pub static register_test_TestBitFieldLoad: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestBitFieldLoad() {
    CcTest::ctor(
        register_test_TestBitFieldLoad.p(),
        Some(TestTestBitFieldLoad),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldLoad".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestBitFieldLoad.p());
}

pub unsafe fn TestTestBitFieldStore() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    // Untag the parameters to get a plain integer value.
    let val = CodeAssembler::UncheckedCast::<Uint32T, Uint8T>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_7a098.p() }),
                ),
            )),
        ),
    );
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldStore(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        val,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // Test every possible bit combination for this 8-bit value.
    for i in 0..256i32 {
        FunctionTester::Call_Handle_Object(ft, FunctionTester::Val(ft, i as f64));
    }
}

pub static register_test_TestBitFieldStore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestBitFieldStore() {
    CcTest::ctor(
        register_test_TestBitFieldStore.p(),
        Some(TestTestBitFieldStore),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestBitFieldStore.p());
}

pub unsafe fn TestTestBitFieldInit() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 4;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    // Untag all of the parameters to get plain integer values.
    let mut a = CodeAssembler::UncheckedCast::<Uint32T, BoolT>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_b3f52.p() }),
                ),
            )),
        ),
    );
    let mut b = CodeAssembler::UncheckedCast::<Uint32T, Uint16T>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d7589.p() }),
                ),
            )),
        ),
    );
    let mut c = CodeAssembler::UncheckedCast::<Uint32T, Uint32T>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    3,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_540f4.p() }),
                ),
            )),
        ),
    );
    let mut d = CodeAssembler::UncheckedCast::<Uint32T, BoolT>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    4,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_d5818.p() }),
                ),
            )),
        ),
    );
    // Call the Torque-defined macro, which verifies that reading each bitfield
    // out of val yields the correct result.
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldInit(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        a,
        b,
        c,
        d,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // Test every possible bit combination for this 8-bit value.
    let mut a: i32 = 0;
    while a <= 1 {
        let mut b: i32 = 0;
        while b <= 7 {
            let mut c: i32 = 0;
            while c <= 7 {
                let mut d: i32 = 0;
                while d <= 1 {
                    FunctionTester::Call_Handle_Object_22b1(
                        ft,
                        FunctionTester::Val(ft, a as f64),
                        FunctionTester::Val(ft, b as f64),
                        FunctionTester::Val(ft, c as f64),
                        FunctionTester::Val(ft, d as f64),
                    );
                    d = d.wrapping_add(1);
                }
                c = c.wrapping_add(1);
            }
            b = b.wrapping_add(1);
        }
        a = a.wrapping_add(1);
    }
}

pub static register_test_TestBitFieldInit: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestBitFieldInit() {
    CcTest::ctor(
        register_test_TestBitFieldInit.p(),
        Some(TestTestBitFieldInit),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldInit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestBitFieldInit.p());
}

pub unsafe fn TestTestBitFieldUintptrOps() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 2;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    // Untag the parameters to get a plain integer value.
    let val2 = CodeAssembler::UncheckedCast::<Uint32T, Uint32T>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    1,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_47895.p() }),
                ),
            )),
        ),
    );
    let val3 = CodeAssembler::UncheckedCast::<UintPtrT, UintPtrT>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::ChangeUint32ToWord(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Uint32T>(CodeAssembler::Unsigned_TNode_Word32T(
                &raw mut (*m).base.base_CodeAssembler,
                TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                    m as *mut CodeStubAssembler,
                    CodeAssembler::Parameter_Smi(
                        &raw mut (*m).base.base_CodeAssembler,
                        2,
                        SourceLocation::Current(source_location {
                            __ptr_: __Cr_source_location___impl_value_baa3e.p(),
                        }),
                    ),
                )),
            )),
        ),
    );
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldUintptrOps(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        val2,
        val3,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // Construct the expected test values.
    let val2: i32 = 3 | (61 << 5);
    let val3: i32 = 1 | (500 << 1) | (0x1cc << 10);
    FunctionTester::Call_Handle_Object_Handle_Object(
        ft,
        FunctionTester::Val(ft, val2 as f64),
        FunctionTester::Val(ft, val3 as f64),
    );
}

pub static register_test_TestBitFieldUintptrOps: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestBitFieldUintptrOps() {
    CcTest::ctor(
        register_test_TestBitFieldUintptrOps.p(),
        Some(TestTestBitFieldUintptrOps),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldUintptrOps".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestBitFieldUintptrOps.p());
}

pub unsafe fn TestTestBitFieldMultipleFlags() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let a = CodeAssembler::UncheckedCast::<Uint32T, BoolT>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    0,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_6afa9.p() }),
                ),
            )),
        ),
    );
    let b = CodeStubAssembler::SmiToInt32(
        m as *mut CodeStubAssembler,
        CodeAssembler::Parameter_Smi(
            &raw mut (*m).base.base_CodeAssembler,
            1,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_5ee54.p() }),
        ),
    );
    let c = CodeAssembler::UncheckedCast::<Uint32T, BoolT>(
        &raw mut (*m).base.base_CodeAssembler,
        CodeAssembler::Unsigned_TNode_Word32T(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Word32T>::new_T::<Int32T>(CodeStubAssembler::SmiToInt32(
                m as *mut CodeStubAssembler,
                CodeAssembler::Parameter_Smi(
                    &raw mut (*m).base.base_CodeAssembler,
                    2,
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e3a3e.p() }),
                ),
            )),
        ),
    );
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldMultipleFlags(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        a,
        b,
        c,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    // No need to call it; we just checked StaticAsserts during compilation.
}

pub static register_test_TestBitFieldMultipleFlags: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestBitFieldMultipleFlags() {
    CcTest::ctor(
        register_test_TestBitFieldMultipleFlags.p(),
        Some(TestTestBitFieldMultipleFlags),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldMultipleFlags".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestBitFieldMultipleFlags.p());
}

pub unsafe fn TestTestTestParentFrameArguments() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestParentFrameArguments(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    CodeAssemblerTester::GenerateCode(asm_tester);
}

pub static register_test_TestTestParentFrameArguments: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestTestParentFrameArguments() {
    CcTest::ctor(
        register_test_TestTestParentFrameArguments.p(),
        Some(TestTestTestParentFrameArguments),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestTestParentFrameArguments".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestTestParentFrameArguments.p());
}

pub unsafe fn TestTestWord8Phi() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestWord8Phi(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestWord8Phi: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestWord8Phi() {
    CcTest::ctor(
        register_test_TestWord8Phi.p(),
        Some(TestTestWord8Phi),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestWord8Phi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestWord8Phi.p());
}

pub unsafe fn TestTestOffHeapSlice() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    rt::local!(data, basic_string<i8>);
    <basic_string<i8>>::ctor_0(data, c"Hello World!".as_ptr(), rt::zeroed!(allocator<i8>));
    let _data = rt::guard(data);
    TorqueGeneratedExportedMacrosAssembler::TestOffHeapSlice(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::PointerConstant(
            &raw mut (*m).base.base_CodeAssembler,
            <basic_string<i8>>::__Cr_data_2ff9e(data) as *mut rt::c_void,
        ),
        CodeAssembler::IntPtrConstant(
            &raw mut (*m).base.base_CodeAssembler,
            <basic_string<i8>>::__Cr_size_const_a6eef(data) as isize,
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestOffHeapSlice: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestOffHeapSlice() {
    CcTest::ctor(
        register_test_TestOffHeapSlice.p(),
        Some(TestTestOffHeapSlice),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestOffHeapSlice".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestOffHeapSlice.p());
}

pub unsafe fn TestTestCallMultiReturnBuiltin() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 1;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = Handle::<Context>::new_T_172::<NativeContext>(Utils::OpenHandle_Context_ptr(
        Local::<crate::include::v8_context::Context>::op_deref(&Isolate::GetCurrentContext(Isolate::GetCurrent())),
        false,
    ));
    TorqueGeneratedExportedMacrosAssembler::TestCallMultiReturnBuiltin(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
        CodeAssembler::UncheckedCast::<Context, Context>(
            &raw mut (*m).base.base_CodeAssembler,
            CodeAssembler::HeapConstantNoHole::<Context>(&raw mut (*m).base.base_CodeAssembler, context),
        ),
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestCallMultiReturnBuiltin: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCallMultiReturnBuiltin() {
    CcTest::ctor(
        register_test_TestCallMultiReturnBuiltin.p(),
        Some(TestTestCallMultiReturnBuiltin),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCallMultiReturnBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestCallMultiReturnBuiltin.p());
}

pub unsafe fn TestTestRunLazyTwice() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 0;
    let mut lazyNumber: i32 = 3;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        rt::local!(lazy, __Cr_function_7c2b3<TNode<Smi>>);
        __Cr_function_7c2b3::<TNode<Smi>>::__Cr_ctor_Lambda_void_Lambda_647_f1be2(
            lazy,
            TestTestRunLazyTwice_Lambda { m, lazyNumber: &raw mut lazyNumber },
        );
        let _lazy = rt::guard(lazy);
        CodeAssembler::Return_TNode_Object(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Object>::new_T::<Smi>(TorqueGeneratedExportedMacrosAssembler::TestRunLazyTwice(
                &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
                &mut rt::scoped(__Cr_function_7c2b3::<TNode<Smi>>::__Cr_new_function_fn_ref_80dc4(lazy)).0,
            )),
        );
    }
    let _cmp = base_CmpEQImpl_T_T_424_52daf(lazyNumber, 5);
    rt::check!(_cmp, V8_Fatal, c"lazyNumber == 5");
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        7,
        Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"7 == Cast<Smi>(*result).value()");
}

pub static register_test_TestRunLazyTwice: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestRunLazyTwice() {
    CcTest::ctor(
        register_test_TestRunLazyTwice.p(),
        Some(TestTestRunLazyTwice),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestRunLazyTwice".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestRunLazyTwice.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTestRunLazyTwice_Lambda {
    pub m: *mut TestTorqueAssembler,
    pub lazyNumber: *mut i32,
}

impl TestTestRunLazyTwice_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeAssembler::SmiConstant(&raw mut (*(*this).m).base.base_CodeAssembler, {
            let v_1 = *(*this).lazyNumber;
            *(*this).lazyNumber = v_1.wrapping_add(1);
            v_1
        })
    }
}

pub unsafe fn TestTestCreateLazyNodeFromTorque() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    TorqueGeneratedExportedMacrosAssembler::TestCreateLazyNodeFromTorque(
        &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
    );
    CodeAssembler::Return_TNode_Object(
        &raw mut (*m).base.base_CodeAssembler,
        TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestCreateLazyNodeFromTorque: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestCreateLazyNodeFromTorque() {
    CcTest::ctor(
        register_test_TestCreateLazyNodeFromTorque.p(),
        Some(TestTestCreateLazyNodeFromTorque),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCreateLazyNodeFromTorque".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestCreateLazyNodeFromTorque.p());
}

pub unsafe fn TestTestReturnNever_NotCalled() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let arg = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, 42);
    let result = CodeAssembler::CallBuiltin::<Smi>(
        &raw mut (*m).base.base_CodeAssembler,
        builtin::TestCallNever,
        TNode::<Object>::new_T::<Context>(context),
        arg,
    );
    CodeAssembler::Return_TNode_Object(&raw mut (*m).base.base_CodeAssembler, result);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = DirectHandle::<Object>::internal_new_T_674_f08ef(FunctionTester::Call(ft).ToHandleChecked());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        42,
        Cast_Smi_Object_Tagged(result.internal_op_deref_const_1a7e3(), SourceLocation::CurrentIfDebug()).value(),
    );
    rt::check!(_cmp, V8_Fatal, c"42 == Cast<Smi>(*result).value()");
}

pub static register_test_TestReturnNever_NotCalled: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestReturnNever_NotCalled() {
    CcTest::ctor(
        register_test_TestReturnNever_NotCalled.p(),
        Some(TestTestReturnNever_NotCalled),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestReturnNever_NotCalled".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestReturnNever_NotCalled.p());
}

/// Test calling a builtin that calls a runtime fct with return type {never}.
pub unsafe fn TestTestReturnNever_Runtime_Called() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let arg = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, 1);
    let result = CodeAssembler::CallBuiltin::<Smi>(
        &raw mut (*m).base.base_CodeAssembler,
        builtin::TestCallNever,
        TNode::<Object>::new_T::<Context>(context),
        arg,
    );
    CodeAssembler::Return_TNode_Object(&raw mut (*m).base.base_CodeAssembler, result);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
    rt::check!(result.is_null(), V8_Fatal, c"result.is_null()");
    rt::check!(crate::src::execution::isolate::Isolate::has_exception(isolate), V8_Fatal, c"isolate->has_exception()");
}

pub static register_test_TestReturnNever_Runtime_Called: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestReturnNever_Runtime_Called() {
    CcTest::ctor(
        register_test_TestReturnNever_Runtime_Called.p(),
        Some(TestTestReturnNever_Runtime_Called),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestReturnNever_Runtime_Called".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestReturnNever_Runtime_Called.p());
}

/// Test calling a builtin that calls another builtin with return type {never}.
pub unsafe fn TestTestReturnNever_Builtin_Called() {
    CcTest::InitializeVM();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let arg = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, -1);
    let result = CodeAssembler::CallBuiltin::<Smi>(
        &raw mut (*m).base.base_CodeAssembler,
        builtin::TestCallNever,
        TNode::<Object>::new_T::<Context>(context),
        arg,
    );
    CodeAssembler::Return_TNode_Object(&raw mut (*m).base.base_CodeAssembler, result);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let result = MaybeDirectHandle::<Object>::internal_new_T_271_1b3f5(FunctionTester::Call(ft));
    rt::check!(result.is_null(), V8_Fatal, c"result.is_null()");
    rt::check!(crate::src::execution::isolate::Isolate::has_exception(isolate), V8_Fatal, c"isolate->has_exception()");
}

pub static register_test_TestReturnNever_Builtin_Called: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestReturnNever_Builtin_Called() {
    CcTest::ctor(
        register_test_TestReturnNever_Builtin_Called.p(),
        Some(TestTestReturnNever_Builtin_Called),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestReturnNever_Builtin_Called".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestReturnNever_Builtin_Called.p());
}

pub static global_use_counts: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn MockUseCounterCallback(isolate: *mut Isolate, feature: Isolate_UseCounterFeature) {
    let p_1 = (*global_use_counts.p()).offset(feature as isize);
    *p_1 = (*p_1).wrapping_add(1);
}

/// Test @incrementUseCounter
pub unsafe fn TestTestIncrementUseCounterInBuiltin() {
    CcTest::InitializeVM();
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new(isolate));
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let mut use_counts: [i32; Isolate::kUseCounterFeatureCount as usize] =
        [0; Isolate::kUseCounterFeatureCount as usize];
    *global_use_counts.p() = &raw mut use_counts as *mut i32;
    Isolate::SetUseCounterCallback(CcTest::isolate(), Some(MockUseCounterCallback));
    let i_isolate = CcTest::i_isolate();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, i_isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
    let result = CodeAssembler::CallBuiltin_Object(
        &raw mut (*m).base.base_CodeAssembler,
        builtin::TestIncrementArraySpeciesModified,
        TNode::<Object>::new_T::<Context>(context),
    );
    CodeAssembler::Return_TNode_Object(&raw mut (*m).base.base_CodeAssembler, result);
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, use_counts[25]);
    rt::check!(_cmp, V8_Fatal, c"0 == use_counts[v8::Isolate::kArraySpeciesModified]");
    FunctionTester::Call(ft);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, use_counts[25]);
    rt::check!(_cmp, V8_Fatal, c"1 == use_counts[v8::Isolate::kArraySpeciesModified]");
    *global_use_counts.p() = std::ptr::null_mut::<i32>();
}

pub static register_test_TestIncrementUseCounterInBuiltin: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestIncrementUseCounterInBuiltin() {
    CcTest::ctor(
        register_test_TestIncrementUseCounterInBuiltin.p(),
        Some(TestTestIncrementUseCounterInBuiltin),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestIncrementUseCounterInBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestIncrementUseCounterInBuiltin.p());
}

pub unsafe fn TestTestNodePower() {
    let isolate = CcTest::InitIsolateOnce();
    let kNumParams: i32 = 0;
    rt::local!(asm_tester, CodeAssemblerTester);
    CodeAssemblerTester::ctor_i32(asm_tester, isolate, JSParameterCount(kNumParams), c"test".as_ptr());
    let _asm_tester = rt::guard(asm_tester);
    rt::local!(m, TestTorqueAssembler);
    TestTorqueAssembler::ctor(m, CodeAssemblerTester::state(asm_tester));
    let _m = rt::guard(m);
    {
        let context = CodeAssembler::GetJSContextParameter(&raw mut (*m).base.base_CodeAssembler);
        // Fixed test cases
        let mut cases: [TestTestNodePower_TestCase; 17] = [
            TestTestNodePower_TestCase { s1: 0, n1: 2, n2: 2, n: 8 },
            TestTestNodePower_TestCase { s1: 0, n1: 1, n2: 1, n: 4 },
            TestTestNodePower_TestCase { s1: 2, n1: 1, n2: 1, n: 4 },
            TestTestNodePower_TestCase { s1: 0, n1: 3, n2: 3, n: 8 },
            TestTestNodePower_TestCase { s1: 0, n1: 1, n2: 1, n: 2 },
            TestTestNodePower_TestCase { s1: 0, n1: 2, n2: 2, n: 4 },
            TestTestNodePower_TestCase { s1: 0, n1: 4, n2: 4, n: 8 },
            TestTestNodePower_TestCase { s1: 0, n1: 1, n2: 3, n: 4 },
            TestTestNodePower_TestCase { s1: 0, n1: 3, n2: 1, n: 4 },
            TestTestNodePower_TestCase { s1: 1, n1: 1, n2: 1, n: 3 },
            TestTestNodePower_TestCase { s1: 1, n1: 1, n2: 2, n: 4 },
            TestTestNodePower_TestCase { s1: 0, n1: 8, n2: 8, n: 16 },
            TestTestNodePower_TestCase { s1: 0, n1: 16, n2: 16, n: 32 },
            TestTestNodePower_TestCase { s1: 0, n1: 32, n2: 32, n: 64 },
            TestTestNodePower_TestCase { s1: 0, n1: 10, n2: 20, n: 64 },
            TestTestNodePower_TestCase { s1: 10, n1: 10, n2: 10, n: 64 },
            TestTestNodePower_TestCase { s1: 0, n1: 31, n2: 32, n: 64 },
        ];
        for c in rt::each_in(&raw mut cases) {
            let s1 = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, (*c).s1);
            let n1 = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, (*c).n1);
            let n2 = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, (*c).n2);
            let n = CodeAssembler::SmiConstant(&raw mut (*m).base.base_CodeAssembler, (*c).n);
            let p32 = TorqueGeneratedExportedMacrosAssembler::NodePower32(
                &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                s1,
                n1,
                n2,
                n,
            );
            let p = TorqueGeneratedExportedMacrosAssembler::NodePower(
                &raw mut (*m).base.base_TorqueGeneratedExportedMacrosAssembler,
                context,
                s1,
                n1,
                n2,
                n,
            );
            CodeStubAssembler::FastCheck(
                m as *mut CodeStubAssembler,
                CodeStubAssembler::TaggedEqual(
                    m as *mut CodeStubAssembler,
                    TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(p32),
                    TNode::<Union_Smi_Object_aab6>::new_T::<Smi>(p),
                    SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_3e515.p() }),
                ),
            );
        }
        CodeAssembler::Return_TNode_Object(
            &raw mut (*m).base.base_CodeAssembler,
            TNode::<Object>::new_T::<ReadOnly<Undefined>>(CodeStubAssembler::UndefinedConstant(
                m as *mut CodeStubAssembler,
            )),
        );
    }
    rt::local!(ft, FunctionTester);
    FunctionTester::ctor_DirectHandle_Code(
        ft,
        DirectHandle::<Code>::internal_new_T_674_f08ef(CodeAssemblerTester::GenerateCode(asm_tester)),
        kNumParams,
    );
    let _ft = rt::guard(ft);
    FunctionTester::Call(ft);
}

pub static register_test_TestNodePower: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_TestNodePower() {
    CcTest::ctor(
        register_test_TestNodePower.p(),
        Some(TestTestNodePower),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestNodePower".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_TestNodePower.p());
}

/// Fixed test cases
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTestNodePower_TestCase {
    pub s1: i32,
    pub n1: i32,
    pub n2: i32,
    pub n: i32,
}
