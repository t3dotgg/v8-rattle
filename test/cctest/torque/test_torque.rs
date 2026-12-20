// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/torque/test-torque.cc

use crate::builtin_definitions::builtin;
use crate::experimental::redline::commands::selftest_selection::Call;
use crate::gen_::torque_generated::exported_macros_assembler::TorqueGeneratedExportedMacrosAssembler;
use crate::include::{v8_context, v8_local_handle};
use crate::include::v8_context::ExtensionConfiguration;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_value::Value;
use crate::lib::functional::function_2;
use crate::lib::memory::allocator;
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{BoolT, TNode, Uint16T, Uint32T, Uint8T, UintPtrT, Word32T};
use crate::src::common::globals::js_parameter_count;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::execution::isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi};
use crate::src::objects::union::{Union, UnionObject};
use crate::test_::cctest::cctest::{CcTest, LocalContext};
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_110_VALUE, SOURCE_LOCATION_IMPL_114_VALUE, SOURCE_LOCATION_IMPL_12_VALUE,
    SOURCE_LOCATION_IMPL_134_VALUE, SOURCE_LOCATION_IMPL_147_VALUE, SOURCE_LOCATION_IMPL_152_VALUE,
    SOURCE_LOCATION_IMPL_153_VALUE, SOURCE_LOCATION_IMPL_24_VALUE, SOURCE_LOCATION_IMPL_31_VALUE,
    SOURCE_LOCATION_IMPL_33_VALUE, SOURCE_LOCATION_IMPL_37_VALUE, SOURCE_LOCATION_IMPL_55_VALUE,
    SOURCE_LOCATION_IMPL_57_VALUE, SOURCE_LOCATION_IMPL_65_VALUE, SOURCE_LOCATION_IMPL_77_VALUE,
    SOURCE_LOCATION_IMPL_92_VALUE, SOURCE_LOCATION_IMPL_94_VALUE,
};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTorqueAssembler {
    pub base: CodeStubAssembler,
}

impl TestTorqueAssembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeStubAssembler::destroy(this as *mut CodeStubAssembler); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, state: *mut CodeAssemblerState) {
        CodeStubAssembler::construct(this as *mut CodeStubAssembler, state);
    }
}

impl rt::Destroy for TestTorqueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestTorqueAssembler) { TestTorqueAssembler::destroy(this) }
}

pub unsafe fn test_test_constexpr1() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestConstexpr1(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CONSTEXPR1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_constexpr1() {
    CcTest::construct(
        REGISTER_TEST_TEST_CONSTEXPR1.p(),
        Some(test_test_constexpr1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestConstexpr1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CONSTEXPR1.p());
}

pub unsafe fn test_test_constexpr_if() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestConstexprIf(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CONSTEXPR_IF: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_constexpr_if() {
    CcTest::construct(
        REGISTER_TEST_TEST_CONSTEXPR_IF.p(),
        Some(test_test_constexpr_if),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestConstexprIf".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CONSTEXPR_IF.p());
}

pub unsafe fn test_test_constexpr_return() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestConstexprReturn(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CONSTEXPR_RETURN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_constexpr_return() {
    CcTest::construct(
        REGISTER_TEST_TEST_CONSTEXPR_RETURN.p(),
        Some(test_test_constexpr_return),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestConstexprReturn".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CONSTEXPR_RETURN.p());
}

pub unsafe fn test_test_goto_label() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_boolean(TorqueGeneratedExportedMacrosAssembler::TestGotoLabel(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::check_call(ft, DirectHandle::<Object>::from_handle(FunctionTester::true_value(ft)));
}

pub static REGISTER_TEST_TEST_GOTO_LABEL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_goto_label() {
    CcTest::construct(
        REGISTER_TEST_TEST_GOTO_LABEL.p(),
        Some(test_test_goto_label),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGotoLabel".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GOTO_LABEL.p());
}

pub unsafe fn test_test_goto_label_with_one_parameter() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_boolean(TorqueGeneratedExportedMacrosAssembler::TestGotoLabelWithOneParameter(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::check_call(ft, DirectHandle::<Object>::from_handle(FunctionTester::true_value(ft)));
}

pub static REGISTER_TEST_TEST_GOTO_LABEL_WITH_ONE_PARAMETER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_goto_label_with_one_parameter() {
    CcTest::construct(
        REGISTER_TEST_TEST_GOTO_LABEL_WITH_ONE_PARAMETER.p(),
        Some(test_test_goto_label_with_one_parameter),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGotoLabelWithOneParameter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GOTO_LABEL_WITH_ONE_PARAMETER.p());
}

pub unsafe fn test_test_goto_label_with_two_parameters() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_boolean(TorqueGeneratedExportedMacrosAssembler::TestGotoLabelWithTwoParameters(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::check_call(ft, DirectHandle::<Object>::from_handle(FunctionTester::true_value(ft)));
}

pub static REGISTER_TEST_TEST_GOTO_LABEL_WITH_TWO_PARAMETERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_goto_label_with_two_parameters() {
    CcTest::construct(
        REGISTER_TEST_TEST_GOTO_LABEL_WITH_TWO_PARAMETERS.p(),
        Some(test_test_goto_label_with_two_parameters),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGotoLabelWithTwoParameters".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GOTO_LABEL_WITH_TWO_PARAMETERS.p());
}

pub unsafe fn test_test_partially_unused_label() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_boolean(TorqueGeneratedExportedMacrosAssembler::TestPartiallyUnusedLabel(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::check_call(ft, DirectHandle::<Object>::from_handle(FunctionTester::true_value(ft)));
}

pub static REGISTER_TEST_TEST_PARTIALLY_UNUSED_LABEL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_partially_unused_label() {
    CcTest::construct(
        REGISTER_TEST_TEST_PARTIALLY_UNUSED_LABEL.p(),
        Some(test_test_partially_unused_label),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestPartiallyUnusedLabel".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_PARTIALLY_UNUSED_LABEL.p());
}

pub unsafe fn test_test_builtin_specialization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestBuiltinSpecialization(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_BUILTIN_SPECIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_builtin_specialization() {
    CcTest::construct(
        REGISTER_TEST_TEST_BUILTIN_SPECIALIZATION.p(),
        Some(test_test_builtin_specialization),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBuiltinSpecialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BUILTIN_SPECIALIZATION.p());
}

pub unsafe fn test_test_macro_specialization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestMacroSpecialization(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_MACRO_SPECIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_macro_specialization() {
    CcTest::construct(
        REGISTER_TEST_TEST_MACRO_SPECIALIZATION.p(),
        Some(test_test_macro_specialization),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestMacroSpecialization".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_MACRO_SPECIALIZATION.p());
}

pub unsafe fn test_test_function_pointers() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_boolean(TorqueGeneratedExportedMacrosAssembler::TestFunctionPointers(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
            context,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::check_call(ft, DirectHandle::<Object>::from_handle(FunctionTester::true_value(ft)));
}

pub static REGISTER_TEST_TEST_FUNCTION_POINTERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_function_pointers() {
    CcTest::construct(
        REGISTER_TEST_TEST_FUNCTION_POINTERS.p(),
        Some(test_test_function_pointers),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestFunctionPointers".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FUNCTION_POINTERS.p());
}

pub unsafe fn test_test_ternary_operator() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let arg = CodeAssembler::parameter::<Smi>(
        &raw mut (*m).base.base_code_assembler,
        1,
        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_114_VALUE.p() }),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(TorqueGeneratedExportedMacrosAssembler::TestTernaryOperator(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
            arg,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result1 = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi(ft, Handle::<Smi>::with_object_smi(Smi::from_int(-5), isolate))
            .to_handle_checked(),
    );
    check_eq!(
        -15,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result1.deref_object()).value(),
        c"-15 == Cast<Smi>(*result1).value()"
    );
    let result2 = DirectHandle::<Object>::from_handle(
        FunctionTester::call_with_arg1_smi(ft, Handle::<Smi>::with_object_smi(Smi::from_int(3), isolate))
            .to_handle_checked(),
    );
    check_eq!(
        103,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result2.deref_object()).value(),
        c"103 == Cast<Smi>(*result2).value()"
    );
}

pub static REGISTER_TEST_TEST_TERNARY_OPERATOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_ternary_operator() {
    CcTest::construct(
        REGISTER_TEST_TEST_TERNARY_OPERATOR.p(),
        Some(test_test_ternary_operator),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestTernaryOperator".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TERNARY_OPERATOR.p());
}

pub unsafe fn test_test_function_pointer_to_generic() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestFunctionPointerToGeneric(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_FUNCTION_POINTER_TO_GENERIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_function_pointer_to_generic() {
    CcTest::construct(
        REGISTER_TEST_TEST_FUNCTION_POINTER_TO_GENERIC.p(),
        Some(test_test_function_pointer_to_generic),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestFunctionPointerToGeneric".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FUNCTION_POINTER_TO_GENERIC.p());
}

pub unsafe fn test_test_unsafe_cast() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let temp =
        TNode::<Object>::from_t_node_smi(CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, 0));
    let n = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, 10);
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_boolean(TorqueGeneratedExportedMacrosAssembler::TestUnsafeCast(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
            CodeAssembler::unchecked_cast_t_node::<Object, Context>(&raw mut (*m).base.base_code_assembler, temp),
            CodeAssembler::unchecked_cast_t_node::<Smi, Union<Smi, HeapNumber>>(
                &raw mut (*m).base.base_code_assembler,
                n,
            ),
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::check_call(ft, DirectHandle::<Object>::from_handle(FunctionTester::true_value(ft)));
}

pub static REGISTER_TEST_TEST_UNSAFE_CAST: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_unsafe_cast() {
    CcTest::construct(
        REGISTER_TEST_TEST_UNSAFE_CAST.p(),
        Some(test_test_unsafe_cast),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestUnsafeCast".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_UNSAFE_CAST.p());
}

pub unsafe fn test_test_hex_literal() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestHexLiteral(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_HEX_LITERAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_hex_literal() {
    CcTest::construct(
        REGISTER_TEST_TEST_HEX_LITERAL.p(),
        Some(test_test_hex_literal),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestHexLiteral".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_HEX_LITERAL.p());
}

pub unsafe fn test_test_module_const_bindings() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestModuleConstBindings(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_MODULE_CONST_BINDINGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_module_const_bindings() {
    CcTest::construct(
        REGISTER_TEST_TEST_MODULE_CONST_BINDINGS.p(),
        Some(test_test_module_const_bindings),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestModuleConstBindings".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_MODULE_CONST_BINDINGS.p());
}

pub unsafe fn test_test_local_const_bindings() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestLocalConstBindings(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_LOCAL_CONST_BINDINGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_local_const_bindings() {
    CcTest::construct(
        REGISTER_TEST_TEST_LOCAL_CONST_BINDINGS.p(),
        Some(test_test_local_const_bindings),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestLocalConstBindings".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_LOCAL_CONST_BINDINGS.p());
}

pub unsafe fn test_test_for_loop() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestForLoop(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_FOR_LOOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_for_loop() {
    CcTest::construct(
        REGISTER_TEST_TEST_FOR_LOOP.p(),
        Some(test_test_for_loop),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestForLoop".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FOR_LOOP.p());
}

pub unsafe fn test_test_typeswitch() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestTypeswitch(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_TYPESWITCH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_typeswitch() {
    CcTest::construct(
        REGISTER_TEST_TEST_TYPESWITCH.p(),
        Some(test_test_typeswitch),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestTypeswitch".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TYPESWITCH.p());
}

pub unsafe fn test_test_generic_overload() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestGenericOverload(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_GENERIC_OVERLOAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_generic_overload() {
    CcTest::construct(
        REGISTER_TEST_TEST_GENERIC_OVERLOAD.p(),
        Some(test_test_generic_overload),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGenericOverload".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GENERIC_OVERLOAD.p());
}

pub unsafe fn test_test_equality() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestEquality(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_EQUALITY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_equality() {
    CcTest::construct(
        REGISTER_TEST_TEST_EQUALITY.p(),
        Some(test_test_equality),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestEquality".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_EQUALITY.p());
}

pub unsafe fn test_test_logical_operators() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestLogicalOperators(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_LOGICAL_OPERATORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_logical_operators() {
    CcTest::construct(
        REGISTER_TEST_TEST_LOGICAL_OPERATORS.p(),
        Some(test_test_logical_operators),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestLogicalOperators".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_LOGICAL_OPERATORS.p());
}

pub unsafe fn test_test_otherwise_and_labels() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestOtherwiseWithCode1(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    TorqueGeneratedExportedMacrosAssembler::TestOtherwiseWithCode2(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    TorqueGeneratedExportedMacrosAssembler::TestOtherwiseWithCode3(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    TorqueGeneratedExportedMacrosAssembler::TestForwardLabel(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_OTHERWISE_AND_LABELS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_otherwise_and_labels() {
    CcTest::construct(
        REGISTER_TEST_TEST_OTHERWISE_AND_LABELS.p(),
        Some(test_test_otherwise_and_labels),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestOtherwiseAndLabels".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_OTHERWISE_AND_LABELS.p());
}

pub unsafe fn test_test_catch1() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestCatch1(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CATCH1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_catch1() {
    CcTest::construct(
        REGISTER_TEST_TEST_CATCH1.p(),
        Some(test_test_catch1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCatch1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CATCH1.p());
}

pub unsafe fn test_test_catch2() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestCatch2(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CATCH2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_catch2() {
    CcTest::construct(
        REGISTER_TEST_TEST_CATCH2.p(),
        Some(test_test_catch2),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCatch2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CATCH2.p());
}

pub unsafe fn test_test_catch3() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestCatch3(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CATCH3: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_catch3() {
    CcTest::construct(
        REGISTER_TEST_TEST_CATCH3.p(),
        Some(test_test_catch3),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCatch3".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CATCH3.p());
}

pub unsafe fn test_test_lookup() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestQualifiedAccess(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_lookup() {
    CcTest::construct(
        REGISTER_TEST_TEST_LOOKUP.p(),
        Some(test_test_lookup),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestLookup".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_LOOKUP.p());
}

pub unsafe fn test_test_frame1() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestFrame1(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_FRAME1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_frame1() {
    CcTest::construct(
        REGISTER_TEST_TEST_FRAME1.p(),
        Some(test_test_frame1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestFrame1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FRAME1.p());
}

pub unsafe fn test_test_new() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestNew(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_NEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_new() {
    CcTest::construct(
        REGISTER_TEST_TEST_NEW.p(),
        Some(test_test_new),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestNew".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_NEW.p());
}

pub unsafe fn test_test_struct_constructor() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestStructConstructor(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_STRUCT_CONSTRUCTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_struct_constructor() {
    CcTest::construct(
        REGISTER_TEST_TEST_STRUCT_CONSTRUCTOR.p(),
        Some(test_test_struct_constructor),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestStructConstructor".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_STRUCT_CONSTRUCTOR.p());
}

pub unsafe fn test_test_new_fixed_array_from_spread() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestNewFixedArrayFromSpread(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_NEW_FIXED_ARRAY_FROM_SPREAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_new_fixed_array_from_spread() {
    CcTest::construct(
        REGISTER_TEST_TEST_NEW_FIXED_ARRAY_FROM_SPREAD.p(),
        Some(test_test_new_fixed_array_from_spread),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestNewFixedArrayFromSpread".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_NEW_FIXED_ARRAY_FROM_SPREAD.p());
}

pub unsafe fn test_test_slices() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestSlices(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_SLICES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_slices() {
    CcTest::construct(
        REGISTER_TEST_TEST_SLICES.p(),
        Some(test_test_slices),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestSlices".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_SLICES.p());
}

pub unsafe fn test_test_slice_enumeration() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestSliceEnumeration(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_SLICE_ENUMERATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_slice_enumeration() {
    CcTest::construct(
        REGISTER_TEST_TEST_SLICE_ENUMERATION.p(),
        Some(test_test_slice_enumeration),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestSliceEnumeration".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_SLICE_ENUMERATION.p());
}

pub unsafe fn test_test_static_assert() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestStaticAssert(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_STATIC_ASSERT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_static_assert() {
    CcTest::construct(
        REGISTER_TEST_TEST_STATIC_ASSERT.p(),
        Some(test_test_static_assert),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestStaticAssert".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_STATIC_ASSERT.p());
}

pub unsafe fn test_test_redundant_array_element_check() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(TorqueGeneratedExportedMacrosAssembler::TestRedundantArrayElementCheck(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
            CodeAssembler::unchecked_cast_t_node::<Context, Context>(
                &raw mut (*m).base.base_code_assembler,
                CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
            ),
        )),
    );
    CodeAssemblerTester::generate_code(asm_tester);
}

pub static REGISTER_TEST_TEST_REDUNDANT_ARRAY_ELEMENT_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_redundant_array_element_check() {
    CcTest::construct(
        REGISTER_TEST_TEST_REDUNDANT_ARRAY_ELEMENT_CHECK.p(),
        Some(test_test_redundant_array_element_check),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestRedundantArrayElementCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_REDUNDANT_ARRAY_ELEMENT_CHECK.p());
}

pub unsafe fn test_test_redundant_smi_check() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(TorqueGeneratedExportedMacrosAssembler::TestRedundantSmiCheck(
            &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
            CodeAssembler::unchecked_cast_t_node::<Context, Context>(
                &raw mut (*m).base.base_code_assembler,
                CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
            ),
        )),
    );
    CodeAssemblerTester::generate_code(asm_tester);
}

pub static REGISTER_TEST_TEST_REDUNDANT_SMI_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_redundant_smi_check() {
    CcTest::construct(
        REGISTER_TEST_TEST_REDUNDANT_SMI_CHECK.p(),
        Some(test_test_redundant_smi_check),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestRedundantSmiCheck".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_REDUNDANT_SMI_CHECK.p());
}

pub unsafe fn test_test_generic_struct1() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestGenericStruct1(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_GENERIC_STRUCT1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_generic_struct1() {
    CcTest::construct(
        REGISTER_TEST_TEST_GENERIC_STRUCT1.p(),
        Some(test_test_generic_struct1),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGenericStruct1".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GENERIC_STRUCT1.p());
}

pub unsafe fn test_test_generic_struct2() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".as_ptr()));
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_smi(
            TorqueGeneratedExportedMacrosAssembler::TestGenericStruct2(
                &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
            )
            .snd
            .fst,
        ),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            0
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_GENERIC_STRUCT2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_generic_struct2() {
    CcTest::construct(
        REGISTER_TEST_TEST_GENERIC_STRUCT2.p(),
        Some(test_test_generic_struct2),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestGenericStruct2".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GENERIC_STRUCT2.p());
}

pub unsafe fn test_test_bit_field_load() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 5;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    // Untag all of the parameters to get plain integer values.
    let val = CodeAssembler::unchecked_cast_t_node::<Uint32T, Uint8T>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_33_VALUE.p() }),
                ),
            )),
        ),
    );
    let expected_a = CodeAssembler::unchecked_cast_t_node::<Uint32T, BoolT>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_12_VALUE.p() }),
                ),
            )),
        ),
    );
    let expected_b = CodeAssembler::unchecked_cast_t_node::<Uint32T, Uint16T>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    3,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_65_VALUE.p() }),
                ),
            )),
        ),
    );
    let expected_c = CodeAssembler::unchecked_cast_t_node::<Uint32T, Uint32T>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    4,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_24_VALUE.p() }),
                ),
            )),
        ),
    );
    let expected_d = CodeAssembler::unchecked_cast_t_node::<Uint32T, BoolT>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    5,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_94_VALUE.p() }),
                ),
            )),
        ),
    );
    // Call the Torque-defined macro, which verifies that reading each bitfield
    // out of val yields the correct result.
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldLoad(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        val,
        expected_a,
        expected_b,
        expected_c,
        expected_d,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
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
                    FunctionTester::call_with_arg1_object_object_object(
                        ft,
                        FunctionTester::val_f64(ft, val as f64),
                        FunctionTester::val_f64(ft, a as f64),
                        FunctionTester::val_f64(ft, b as f64),
                        FunctionTester::val_f64(ft, c as f64),
                        FunctionTester::val_f64(ft, d as f64),
                    );
                    d += 1;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
}

pub static REGISTER_TEST_TEST_BIT_FIELD_LOAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_load() {
    CcTest::construct(
        REGISTER_TEST_TEST_BIT_FIELD_LOAD.p(),
        Some(test_test_bit_field_load),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldLoad".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BIT_FIELD_LOAD.p());
}

pub unsafe fn test_test_bit_field_store() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    // Untag the parameters to get a plain integer value.
    let val = CodeAssembler::unchecked_cast_t_node::<Uint32T, Uint8T>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_152_VALUE.p() }),
                ),
            )),
        ),
    );
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldStore(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        val,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    // Test every possible bit combination for this 8-bit value.
    for i in 0..256i32 {
        FunctionTester::call_with_arg1_object(ft, FunctionTester::val_f64(ft, i as f64));
    }
}

pub static REGISTER_TEST_TEST_BIT_FIELD_STORE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_store() {
    CcTest::construct(
        REGISTER_TEST_TEST_BIT_FIELD_STORE.p(),
        Some(test_test_bit_field_store),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BIT_FIELD_STORE.p());
}

pub unsafe fn test_test_bit_field_init() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 4;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    // Untag all of the parameters to get plain integer values.
    let mut a = CodeAssembler::unchecked_cast_t_node::<Uint32T, BoolT>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_37_VALUE.p() }),
                ),
            )),
        ),
    );
    let mut b = CodeAssembler::unchecked_cast_t_node::<Uint32T, Uint16T>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_77_VALUE.p() }),
                ),
            )),
        ),
    );
    let mut c = CodeAssembler::unchecked_cast_t_node::<Uint32T, Uint32T>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    3,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_110_VALUE.p() }),
                ),
            )),
        ),
    );
    let mut d = CodeAssembler::unchecked_cast_t_node::<Uint32T, BoolT>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    4,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_92_VALUE.p() }),
                ),
            )),
        ),
    );
    // Call the Torque-defined macro, which verifies that reading each bitfield
    // out of val yields the correct result.
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldInit(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        a,
        b,
        c,
        d,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    // Test every possible bit combination for this 8-bit value.
    let mut a: i32 = 0;
    while a <= 1 {
        let mut b: i32 = 0;
        while b <= 7 {
            let mut c: i32 = 0;
            while c <= 7 {
                let mut d: i32 = 0;
                while d <= 1 {
                    FunctionTester::call_with_arg1_object_object_object_2(
                        ft,
                        FunctionTester::val_f64(ft, a as f64),
                        FunctionTester::val_f64(ft, b as f64),
                        FunctionTester::val_f64(ft, c as f64),
                        FunctionTester::val_f64(ft, d as f64),
                    );
                    d += 1;
                }
                c += 1;
            }
            b += 1;
        }
        a += 1;
    }
}

pub static REGISTER_TEST_TEST_BIT_FIELD_INIT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_init() {
    CcTest::construct(
        REGISTER_TEST_TEST_BIT_FIELD_INIT.p(),
        Some(test_test_bit_field_init),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldInit".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BIT_FIELD_INIT.p());
}

pub unsafe fn test_test_bit_field_uintptr_ops() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 2;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    // Untag the parameters to get a plain integer value.
    let val2 = CodeAssembler::unchecked_cast_t_node::<Uint32T, Uint32T>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    1,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_31_VALUE.p() }),
                ),
            )),
        ),
    );
    let val3 = CodeAssembler::unchecked_cast_t_node::<UintPtrT, UintPtrT>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::change_uint32_to_word(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_uint32_t(CodeAssembler::unsigned(
                &raw mut (*m).base.base_code_assembler,
                TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                    m as *mut CodeStubAssembler,
                    CodeAssembler::parameter::<Smi>(
                        &raw mut (*m).base.base_code_assembler,
                        2,
                        SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_134_VALUE.p() }),
                    ),
                )),
            )),
        ),
    );
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldUintptrOps(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        val2,
        val3,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    // Construct the expected test values.
    let val2: i32 = 3 | (61 << 5);
    let val3: i32 = 1 | (500 << 1) | (0x1cc << 10);
    FunctionTester::call_with_arg1_object_object(
        ft,
        FunctionTester::val_f64(ft, val2 as f64),
        FunctionTester::val_f64(ft, val3 as f64),
    );
}

pub static REGISTER_TEST_TEST_BIT_FIELD_UINTPTR_OPS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_uintptr_ops() {
    CcTest::construct(
        REGISTER_TEST_TEST_BIT_FIELD_UINTPTR_OPS.p(),
        Some(test_test_bit_field_uintptr_ops),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldUintptrOps".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BIT_FIELD_UINTPTR_OPS.p());
}

pub unsafe fn test_test_bit_field_multiple_flags() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let a = CodeAssembler::unchecked_cast_t_node::<Uint32T, BoolT>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    0,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_57_VALUE.p() }),
                ),
            )),
        ),
    );
    let b = CodeStubAssembler::smi_to_int32(
        m as *mut CodeStubAssembler,
        CodeAssembler::parameter::<Smi>(
            &raw mut (*m).base.base_code_assembler,
            1,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_55_VALUE.p() }),
        ),
    );
    let c = CodeAssembler::unchecked_cast_t_node::<Uint32T, BoolT>(
        &raw mut (*m).base.base_code_assembler,
        CodeAssembler::unsigned(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Word32T>::from_t_node_int32_t(CodeStubAssembler::smi_to_int32(
                m as *mut CodeStubAssembler,
                CodeAssembler::parameter::<Smi>(
                    &raw mut (*m).base.base_code_assembler,
                    2,
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_147_VALUE.p() }),
                ),
            )),
        ),
    );
    TorqueGeneratedExportedMacrosAssembler::TestBitFieldMultipleFlags(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        a,
        b,
        c,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    // No need to call it; we just checked StaticAsserts during compilation.
}

pub static REGISTER_TEST_TEST_BIT_FIELD_MULTIPLE_FLAGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_multiple_flags() {
    CcTest::construct(
        REGISTER_TEST_TEST_BIT_FIELD_MULTIPLE_FLAGS.p(),
        Some(test_test_bit_field_multiple_flags),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestBitFieldMultipleFlags".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BIT_FIELD_MULTIPLE_FLAGS.p());
}

pub unsafe fn test_test_test_parent_frame_arguments() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestParentFrameArguments(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    CodeAssemblerTester::generate_code(asm_tester);
}

pub static REGISTER_TEST_TEST_TEST_PARENT_FRAME_ARGUMENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_test_parent_frame_arguments() {
    CcTest::construct(
        REGISTER_TEST_TEST_TEST_PARENT_FRAME_ARGUMENTS.p(),
        Some(test_test_test_parent_frame_arguments),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestTestParentFrameArguments".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TEST_PARENT_FRAME_ARGUMENTS.p());
}

pub unsafe fn test_test_word8_phi() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestWord8Phi(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_WORD8_PHI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_word8_phi() {
    CcTest::construct(
        REGISTER_TEST_TEST_WORD8_PHI.p(),
        Some(test_test_word8_phi),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestWord8Phi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_WORD8_PHI.p());
}

pub unsafe fn test_test_off_heap_slice() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    rt::object!(
        basic_string<i8>,
        data = <basic_string<i8>>::construct_with_s(c"Hello World!".as_ptr(), rt::zeroed!(allocator<i8>))
    );
    TorqueGeneratedExportedMacrosAssembler::TestOffHeapSlice(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::pointer_constant(
            &raw mut (*m).base.base_code_assembler,
            <basic_string<i8>>::data_mut(data) as *mut rt::c_void,
        ),
        CodeAssembler::int_ptr_constant(
            &raw mut (*m).base.base_code_assembler,
            <basic_string<i8>>::size(data) as isize,
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_OFF_HEAP_SLICE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_off_heap_slice() {
    CcTest::construct(
        REGISTER_TEST_TEST_OFF_HEAP_SLICE.p(),
        Some(test_test_off_heap_slice),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestOffHeapSlice".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_OFF_HEAP_SLICE.p());
}

pub unsafe fn test_test_call_multi_return_builtin() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 1;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context =
        Handle::<Context>::from_handle::<NativeContext>(Utils::open_handle_context(
            Local::<v8_context::Context>::deref(&Isolate::get_current_context(Isolate::get_current())),
        ));
    TorqueGeneratedExportedMacrosAssembler::TestCallMultiReturnBuiltin(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
        CodeAssembler::unchecked_cast_t_node::<Context, Context>(
            &raw mut (*m).base.base_code_assembler,
            CodeAssembler::heap_constant_no_hole::<Context>(&raw mut (*m).base.base_code_assembler, context),
        ),
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CALL_MULTI_RETURN_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_call_multi_return_builtin() {
    CcTest::construct(
        REGISTER_TEST_TEST_CALL_MULTI_RETURN_BUILTIN.p(),
        Some(test_test_call_multi_return_builtin),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCallMultiReturnBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CALL_MULTI_RETURN_BUILTIN.p());
}

pub unsafe fn test_test_run_lazy_twice() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    let mut lazy_number: i32 = 3;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        rt::object!(
            function_2<TNode<Smi>>,
            lazy = function_2::<TNode<Smi>>::construct::<TestTestRunLazyTwiceClosure>(TestTestRunLazyTwiceClosure {
                m,
                lazy_number: &raw mut lazy_number
            })
        );
        CodeAssembler::return_(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Object>::from_t_node_smi(TorqueGeneratedExportedMacrosAssembler::TestRunLazyTwice(
                &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
                &mut rt::scoped(function_2::<TNode<Smi>>::new_copy(lazy)).0,
            )),
        );
    }
    check_eq!(lazy_number, 5, c"lazyNumber == 5");
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
    check_eq!(
        7,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
        c"7 == Cast<Smi>(*result).value()"
    );
}

pub static REGISTER_TEST_TEST_RUN_LAZY_TWICE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_run_lazy_twice() {
    CcTest::construct(
        REGISTER_TEST_TEST_RUN_LAZY_TWICE.p(),
        Some(test_test_run_lazy_twice),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestRunLazyTwice".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_RUN_LAZY_TWICE.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTestRunLazyTwiceClosure {
    pub m: *mut TestTorqueAssembler,
    pub lazy_number: *mut i32,
}

impl TestTestRunLazyTwiceClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) -> TNode<Smi> {
        CodeAssembler::smi_constant_i32(&raw mut (*(*this).m).base.base_code_assembler, {
            let v = *(*this).lazy_number;
            *(*this).lazy_number = v.wrapping_add(1);
            v
        })
    }
}

impl Call<TNode<Smi>, 0> for TestTestRunLazyTwiceClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self) -> TNode<Smi> { TestTestRunLazyTwiceClosure::call(this) }
}

pub unsafe fn test_test_create_lazy_node_from_torque() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    TorqueGeneratedExportedMacrosAssembler::TestCreateLazyNodeFromTorque(
        &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
    );
    CodeAssembler::return_(
        &raw mut (*m).base.base_code_assembler,
        TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
            m as *mut CodeStubAssembler,
        )),
    );
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_CREATE_LAZY_NODE_FROM_TORQUE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_create_lazy_node_from_torque() {
    CcTest::construct(
        REGISTER_TEST_TEST_CREATE_LAZY_NODE_FROM_TORQUE.p(),
        Some(test_test_create_lazy_node_from_torque),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestCreateLazyNodeFromTorque".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CREATE_LAZY_NODE_FROM_TORQUE.p());
}

pub unsafe fn test_test_return_never_not_called() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let arg = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, 42);
    let result = CodeAssembler::call_builtin_object::<Smi>(
        &raw mut (*m).base.base_code_assembler,
        builtin::TestCallNever,
        TNode::<Object>::from_t_node_context(context),
        arg,
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, result);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = DirectHandle::<Object>::from_handle(FunctionTester::call(ft).to_handle_checked());
    check_eq!(
        42,
        cast::<TaggedObject, TaggedSmi, Smi, Object>(result.deref_object()).value(),
        c"42 == Cast<Smi>(*result).value()"
    );
}

pub static REGISTER_TEST_TEST_RETURN_NEVER_NOT_CALLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_return_never_not_called() {
    CcTest::construct(
        REGISTER_TEST_TEST_RETURN_NEVER_NOT_CALLED.p(),
        Some(test_test_return_never_not_called),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestReturnNever_NotCalled".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_RETURN_NEVER_NOT_CALLED.p());
}

/// Test calling a builtin that calls a runtime fct with return type {never}.
pub unsafe fn test_test_return_never_runtime_called() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let arg = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, 1);
    let result = CodeAssembler::call_builtin_object::<Smi>(
        &raw mut (*m).base.base_code_assembler,
        builtin::TestCallNever,
        TNode::<Object>::from_t_node_context(context),
        arg,
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, result);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
    check!(result.is_null(), c"result.is_null()");
    check!(isolate::Isolate::has_exception(isolate), c"isolate->has_exception()");
}

pub static REGISTER_TEST_TEST_RETURN_NEVER_RUNTIME_CALLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_return_never_runtime_called() {
    CcTest::construct(
        REGISTER_TEST_TEST_RETURN_NEVER_RUNTIME_CALLED.p(),
        Some(test_test_return_never_runtime_called),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestReturnNever_Runtime_Called".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_RETURN_NEVER_RUNTIME_CALLED.p());
}

/// Test calling a builtin that calls another builtin with return type {never}.
pub unsafe fn test_test_return_never_builtin_called() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let arg = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, -1);
    let result = CodeAssembler::call_builtin_object::<Smi>(
        &raw mut (*m).base.base_code_assembler,
        builtin::TestCallNever,
        TNode::<Object>::from_t_node_context(context),
        arg,
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, result);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    let result = MaybeDirectHandle::<Object>::from_maybe_handle(FunctionTester::call(ft));
    check!(result.is_null(), c"result.is_null()");
    check!(isolate::Isolate::has_exception(isolate), c"isolate->has_exception()");
}

pub static REGISTER_TEST_TEST_RETURN_NEVER_BUILTIN_CALLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_return_never_builtin_called() {
    CcTest::construct(
        REGISTER_TEST_TEST_RETURN_NEVER_BUILTIN_CALLED.p(),
        Some(test_test_return_never_builtin_called),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestReturnNever_Builtin_Called".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_RETURN_NEVER_BUILTIN_CALLED.p());
}

pub static GLOBAL_USE_COUNTS: rt::Global<*mut i32> = rt::Global::new(std::ptr::null_mut::<i32>());

pub unsafe fn mock_use_counter_callback(isolate: *mut Isolate, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut Isolate, p1: u32) {
    mock_use_counter_callback(p0, UseCounterFeature::use_counter_feature(p1))
}

/// Test @incrementUseCounter
pub unsafe fn test_test_increment_use_counter_in_builtin() {
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p() = &raw mut use_counts as *mut i32;
    Isolate::set_use_counter_callback(CcTest::isolate(), Some(mock_use_counter_callback_plain));
    let i_isolate = CcTest::i_isolate();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            i_isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
    let result = CodeAssembler::call_builtin_2(
        &raw mut (*m).base.base_code_assembler,
        builtin::TestIncrementArraySpeciesModified,
        TNode::<Object>::from_t_node_context(context),
    );
    CodeAssembler::return_(&raw mut (*m).base.base_code_assembler, result);
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    check_eq!(0, use_counts[25], c"0 == use_counts[v8::Isolate::kArraySpeciesModified]");
    FunctionTester::call(ft);
    check_eq!(1, use_counts[25], c"1 == use_counts[v8::Isolate::kArraySpeciesModified]");
    *GLOBAL_USE_COUNTS.p() = std::ptr::null_mut::<i32>();
}

pub static REGISTER_TEST_TEST_INCREMENT_USE_COUNTER_IN_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_increment_use_counter_in_builtin() {
    CcTest::construct(
        REGISTER_TEST_TEST_INCREMENT_USE_COUNTER_IN_BUILTIN.p(),
        Some(test_test_increment_use_counter_in_builtin),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestIncrementUseCounterInBuiltin".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_INCREMENT_USE_COUNTER_IN_BUILTIN.p());
}

pub unsafe fn test_test_node_power() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester = CodeAssemblerTester::construct_with_parameter_count(
            isolate,
            js_parameter_count(num_params),
            c"test".as_ptr()
        )
    );
    rt::object!(m = TestTorqueAssembler::construct(CodeAssemblerTester::state(asm_tester)));
    {
        let context = CodeAssembler::get_js_context_parameter(&raw mut (*m).base.base_code_assembler);
        // Fixed test cases
        let mut cases: [TestTestNodePowerTestCase; 17] = [
            TestTestNodePowerTestCase { s1: 0, n1: 2, n2: 2, n: 8 },
            TestTestNodePowerTestCase { s1: 0, n1: 1, n2: 1, n: 4 },
            TestTestNodePowerTestCase { s1: 2, n1: 1, n2: 1, n: 4 },
            TestTestNodePowerTestCase { s1: 0, n1: 3, n2: 3, n: 8 },
            TestTestNodePowerTestCase { s1: 0, n1: 1, n2: 1, n: 2 },
            TestTestNodePowerTestCase { s1: 0, n1: 2, n2: 2, n: 4 },
            TestTestNodePowerTestCase { s1: 0, n1: 4, n2: 4, n: 8 },
            TestTestNodePowerTestCase { s1: 0, n1: 1, n2: 3, n: 4 },
            TestTestNodePowerTestCase { s1: 0, n1: 3, n2: 1, n: 4 },
            TestTestNodePowerTestCase { s1: 1, n1: 1, n2: 1, n: 3 },
            TestTestNodePowerTestCase { s1: 1, n1: 1, n2: 2, n: 4 },
            TestTestNodePowerTestCase { s1: 0, n1: 8, n2: 8, n: 16 },
            TestTestNodePowerTestCase { s1: 0, n1: 16, n2: 16, n: 32 },
            TestTestNodePowerTestCase { s1: 0, n1: 32, n2: 32, n: 64 },
            TestTestNodePowerTestCase { s1: 0, n1: 10, n2: 20, n: 64 },
            TestTestNodePowerTestCase { s1: 10, n1: 10, n2: 10, n: 64 },
            TestTestNodePowerTestCase { s1: 0, n1: 31, n2: 32, n: 64 },
        ];
        for c in rt::each_in(&raw mut cases) {
            let s1 = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, (*c).s1);
            let n1 = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, (*c).n1);
            let n2 = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, (*c).n2);
            let n = CodeAssembler::smi_constant_i32(&raw mut (*m).base.base_code_assembler, (*c).n);
            let p32 = TorqueGeneratedExportedMacrosAssembler::NodePower32(
                &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
                context,
                s1,
                n1,
                n2,
                n,
            );
            let p = TorqueGeneratedExportedMacrosAssembler::NodePower(
                &raw mut (*m).base.base_torque_generated_exported_macros_assembler,
                context,
                s1,
                n1,
                n2,
                n,
            );
            CodeStubAssembler::fast_check(
                m as *mut CodeStubAssembler,
                CodeStubAssembler::tagged_equal(
                    m as *mut CodeStubAssembler,
                    TNode::<UnionObject>::from_t_node_smi(p32),
                    TNode::<UnionObject>::from_t_node_smi(p),
                    SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_153_VALUE.p() }),
                ),
            );
        }
        CodeAssembler::return_(
            &raw mut (*m).base.base_code_assembler,
            TNode::<Object>::from_t_node_undefined_read_only(CodeStubAssembler::undefined_constant(
                m as *mut CodeStubAssembler,
            )),
        );
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(
            DirectHandle::<Code>::from_handle(CodeAssemblerTester::generate_code(asm_tester)),
            num_params
        )
    );
    FunctionTester::call(ft);
}

pub static REGISTER_TEST_TEST_NODE_POWER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_node_power() {
    CcTest::construct(
        REGISTER_TEST_TEST_NODE_POWER.p(),
        Some(test_test_node_power),
        c"../../test/cctest/torque/test-torque.cc".as_ptr(),
        c"TestNodePower".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_NODE_POWER.p());
}

/// Fixed test cases
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTestNodePowerTestCase {
    pub s1: i32,
    pub n1: i32,
    pub n2: i32,
    pub n: i32,
}
