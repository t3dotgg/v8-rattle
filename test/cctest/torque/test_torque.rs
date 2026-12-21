// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/torque/test-torque.cc

use crate::builtin_definitions::builtin;
use crate::include::v8_local_handle;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::functional::function_3;
use crate::lib::memory::allocator;
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::tnode::{BoolT, TNode, Uint16T, Uint32T, Uint8T, UintPtrT};
use crate::src::common::globals::js_parameter_count;
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope, Handle_2};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::objects::union::Number;
use crate::test_::cctest::cctest::{CcTest, LocalContext};
use crate::test_::cctest::compiler::function_tester::FunctionTester;
use crate::test_::cctest::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_131_VALUE, SOURCE_LOCATION_IMPL_133_VALUE, SOURCE_LOCATION_IMPL_135_VALUE,
    SOURCE_LOCATION_IMPL_153_VALUE, SOURCE_LOCATION_IMPL_154_VALUE, SOURCE_LOCATION_IMPL_156_VALUE,
    SOURCE_LOCATION_IMPL_22_VALUE, SOURCE_LOCATION_IMPL_23_VALUE, SOURCE_LOCATION_IMPL_2_VALUE,
    SOURCE_LOCATION_IMPL_34_VALUE, SOURCE_LOCATION_IMPL_39_VALUE, SOURCE_LOCATION_IMPL_46_VALUE,
    SOURCE_LOCATION_IMPL_4_VALUE, SOURCE_LOCATION_IMPL_53_VALUE, SOURCE_LOCATION_IMPL_5_VALUE,
    SOURCE_LOCATION_IMPL_7_VALUE, SOURCE_LOCATION_IMPL_86_VALUE,
};
use crate::test_::common::code_assembler_tester::CodeAssemblerTester;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestTorqueAssembler {
    pub base: CodeStubAssembler,
}

rt::derives!(TestTorqueAssembler, base: CodeStubAssembler);

impl TestTorqueAssembler {
    #[inline]
    pub unsafe fn destroy(&self) { CodeStubAssembler::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self, state: Ptr<CodeAssemblerState>) { CodeStubAssembler::construct(self, state); }
}

impl rt::Destroy for TestTorqueAssembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestTorqueAssembler) { TestTorqueAssembler::destroy(&*this) }
}

pub unsafe fn test_test_constexpr1() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestConstexpr1();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CONSTEXPR1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_constexpr1() {
    REGISTER_TEST_TEST_CONSTEXPR1.p().construct(
        Some(test_test_constexpr1),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestConstexpr1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CONSTEXPR1.p());
}

pub unsafe fn test_test_constexpr_if() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestConstexprIf();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CONSTEXPR_IF: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_constexpr_if() {
    REGISTER_TEST_TEST_CONSTEXPR_IF.p().construct(
        Some(test_test_constexpr_if),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestConstexprIf".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CONSTEXPR_IF.p());
}

pub unsafe fn test_test_constexpr_return() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestConstexprReturn();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CONSTEXPR_RETURN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_constexpr_return() {
    REGISTER_TEST_TEST_CONSTEXPR_RETURN.p().construct(
        Some(test_test_constexpr_return),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestConstexprReturn".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CONSTEXPR_RETURN.p());
}

pub unsafe fn test_test_goto_label() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_boolean(m.base_torque_generated_exported_macros_assembler.TestGotoLabel()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.check_call(DirectHandle::from_handle(ft.true_value()));
}

pub static REGISTER_TEST_TEST_GOTO_LABEL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_goto_label() {
    REGISTER_TEST_TEST_GOTO_LABEL.p().construct(
        Some(test_test_goto_label),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestGotoLabel".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GOTO_LABEL.p());
}

pub unsafe fn test_test_goto_label_with_one_parameter() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_boolean(
        m.base_torque_generated_exported_macros_assembler.TestGotoLabelWithOneParameter(),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.check_call(DirectHandle::from_handle(ft.true_value()));
}

pub static REGISTER_TEST_TEST_GOTO_LABEL_WITH_ONE_PARAMETER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_goto_label_with_one_parameter() {
    REGISTER_TEST_TEST_GOTO_LABEL_WITH_ONE_PARAMETER.p().construct(
        Some(test_test_goto_label_with_one_parameter),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestGotoLabelWithOneParameter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GOTO_LABEL_WITH_ONE_PARAMETER.p());
}

pub unsafe fn test_test_goto_label_with_two_parameters() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_boolean(
        m.base_torque_generated_exported_macros_assembler.TestGotoLabelWithTwoParameters(),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.check_call(DirectHandle::from_handle(ft.true_value()));
}

pub static REGISTER_TEST_TEST_GOTO_LABEL_WITH_TWO_PARAMETERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_goto_label_with_two_parameters() {
    REGISTER_TEST_TEST_GOTO_LABEL_WITH_TWO_PARAMETERS.p().construct(
        Some(test_test_goto_label_with_two_parameters),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestGotoLabelWithTwoParameters".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GOTO_LABEL_WITH_TWO_PARAMETERS.p());
}

pub unsafe fn test_test_partially_unused_label() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_boolean(m.base_torque_generated_exported_macros_assembler.TestPartiallyUnusedLabel()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.check_call(DirectHandle::from_handle(ft.true_value()));
}

pub static REGISTER_TEST_TEST_PARTIALLY_UNUSED_LABEL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_partially_unused_label() {
    REGISTER_TEST_TEST_PARTIALLY_UNUSED_LABEL.p().construct(
        Some(test_test_partially_unused_label),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestPartiallyUnusedLabel".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_PARTIALLY_UNUSED_LABEL.p());
}

pub unsafe fn test_test_builtin_specialization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestBuiltinSpecialization();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_BUILTIN_SPECIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_builtin_specialization() {
    REGISTER_TEST_TEST_BUILTIN_SPECIALIZATION.p().construct(
        Some(test_test_builtin_specialization),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestBuiltinSpecialization".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BUILTIN_SPECIALIZATION.p());
}

pub unsafe fn test_test_macro_specialization() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestMacroSpecialization();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_MACRO_SPECIALIZATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_macro_specialization() {
    REGISTER_TEST_TEST_MACRO_SPECIALIZATION.p().construct(
        Some(test_test_macro_specialization),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestMacroSpecialization".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_MACRO_SPECIALIZATION.p());
}

pub unsafe fn test_test_function_pointers() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    m.return_(TNode::from_t_node_boolean(
        m.base_torque_generated_exported_macros_assembler.TestFunctionPointers(context),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.check_call(DirectHandle::from_handle(ft.true_value()));
}

pub static REGISTER_TEST_TEST_FUNCTION_POINTERS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_function_pointers() {
    REGISTER_TEST_TEST_FUNCTION_POINTERS.p().construct(
        Some(test_test_function_pointers),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestFunctionPointers".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FUNCTION_POINTERS.p());
}

pub unsafe fn test_test_ternary_operator() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 1;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let arg =
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_39_VALUE.p() }));
    m.return_(TNode::from_t_node_smi(m.base_torque_generated_exported_macros_assembler.TestTernaryOperator(arg)));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result1 = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(Smi::from_int(-5), isolate)).to_handle_checked_2(),
    );
    check_eq!(
        -15,
        cast::<Smi, Object, _, TaggedSmi>(result1.deref_object()).value(),
        c"-15 == Cast<Smi>(*result1).value()"
    );
    let result2 = DirectHandle::<Object, Handle<Object>>::from_handle(
        ft.call_with_arg1_smi(Handle::<Smi>::with_object_smi(Smi::from_int(3), isolate)).to_handle_checked_2(),
    );
    check_eq!(
        103,
        cast::<Smi, Object, _, TaggedSmi>(result2.deref_object()).value(),
        c"103 == Cast<Smi>(*result2).value()"
    );
}

pub static REGISTER_TEST_TEST_TERNARY_OPERATOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_ternary_operator() {
    REGISTER_TEST_TEST_TERNARY_OPERATOR.p().construct(
        Some(test_test_ternary_operator),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestTernaryOperator".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TERNARY_OPERATOR.p());
}

pub unsafe fn test_test_function_pointer_to_generic() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestFunctionPointerToGeneric();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_FUNCTION_POINTER_TO_GENERIC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_function_pointer_to_generic() {
    REGISTER_TEST_TEST_FUNCTION_POINTER_TO_GENERIC.p().construct(
        Some(test_test_function_pointer_to_generic),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestFunctionPointerToGeneric".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FUNCTION_POINTER_TO_GENERIC.p());
}

pub unsafe fn test_test_unsafe_cast() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let temp = TNode::<Object>::from_t_node_smi(m.smi_constant_i32(0));
    let n = m.smi_constant_i32(10);
    m.return_(TNode::from_t_node_boolean(
        m.base_torque_generated_exported_macros_assembler.TestUnsafeCast(
            m.unchecked_cast_t_node::<Context, Object>(temp),
            m.unchecked_cast_t_node::<Number, Smi>(n),
        ),
    ));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.check_call(DirectHandle::from_handle(ft.true_value()));
}

pub static REGISTER_TEST_TEST_UNSAFE_CAST: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_unsafe_cast() {
    REGISTER_TEST_TEST_UNSAFE_CAST.p().construct(
        Some(test_test_unsafe_cast),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestUnsafeCast".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_UNSAFE_CAST.p());
}

pub unsafe fn test_test_hex_literal() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestHexLiteral();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_HEX_LITERAL: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_hex_literal() {
    REGISTER_TEST_TEST_HEX_LITERAL.p().construct(
        Some(test_test_hex_literal),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestHexLiteral".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_HEX_LITERAL.p());
}

pub unsafe fn test_test_module_const_bindings() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestModuleConstBindings();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_MODULE_CONST_BINDINGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_module_const_bindings() {
    REGISTER_TEST_TEST_MODULE_CONST_BINDINGS.p().construct(
        Some(test_test_module_const_bindings),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestModuleConstBindings".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_MODULE_CONST_BINDINGS.p());
}

pub unsafe fn test_test_local_const_bindings() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestLocalConstBindings();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_LOCAL_CONST_BINDINGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_local_const_bindings() {
    REGISTER_TEST_TEST_LOCAL_CONST_BINDINGS.p().construct(
        Some(test_test_local_const_bindings),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestLocalConstBindings".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_LOCAL_CONST_BINDINGS.p());
}

pub unsafe fn test_test_for_loop() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestForLoop();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_FOR_LOOP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_for_loop() {
    REGISTER_TEST_TEST_FOR_LOOP.p().construct(
        Some(test_test_for_loop),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestForLoop".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FOR_LOOP.p());
}

pub unsafe fn test_test_typeswitch() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestTypeswitch(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_TYPESWITCH: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_typeswitch() {
    REGISTER_TEST_TEST_TYPESWITCH.p().construct(
        Some(test_test_typeswitch),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestTypeswitch".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_TYPESWITCH.p());
}

pub unsafe fn test_test_generic_overload() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestGenericOverload(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_GENERIC_OVERLOAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_generic_overload() {
    REGISTER_TEST_TEST_GENERIC_OVERLOAD.p().construct(
        Some(test_test_generic_overload),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestGenericOverload".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GENERIC_OVERLOAD.p());
}

pub unsafe fn test_test_equality() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestEquality(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_EQUALITY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_equality() {
    REGISTER_TEST_TEST_EQUALITY.p().construct(
        Some(test_test_equality),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestEquality".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_EQUALITY.p());
}

pub unsafe fn test_test_logical_operators() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestLogicalOperators();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_LOGICAL_OPERATORS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_logical_operators() {
    REGISTER_TEST_TEST_LOGICAL_OPERATORS.p().construct(
        Some(test_test_logical_operators),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestLogicalOperators".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_LOGICAL_OPERATORS.p());
}

pub unsafe fn test_test_otherwise_and_labels() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestOtherwiseWithCode1();
    m.base_torque_generated_exported_macros_assembler.TestOtherwiseWithCode2();
    m.base_torque_generated_exported_macros_assembler.TestOtherwiseWithCode3();
    m.base_torque_generated_exported_macros_assembler.TestForwardLabel();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_OTHERWISE_AND_LABELS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_otherwise_and_labels() {
    REGISTER_TEST_TEST_OTHERWISE_AND_LABELS.p().construct(
        Some(test_test_otherwise_and_labels),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestOtherwiseAndLabels".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_OTHERWISE_AND_LABELS.p());
}

pub unsafe fn test_test_catch1() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestCatch1(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CATCH1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_catch1() {
    REGISTER_TEST_TEST_CATCH1.p().construct(
        Some(test_test_catch1),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestCatch1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CATCH1.p());
}

pub unsafe fn test_test_catch2() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestCatch2(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CATCH2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_catch2() {
    REGISTER_TEST_TEST_CATCH2.p().construct(
        Some(test_test_catch2),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestCatch2".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CATCH2.p());
}

pub unsafe fn test_test_catch3() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestCatch3(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CATCH3: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_catch3() {
    REGISTER_TEST_TEST_CATCH3.p().construct(
        Some(test_test_catch3),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestCatch3".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_CATCH3.p());
}

pub unsafe fn test_test_lookup() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestQualifiedAccess(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_LOOKUP: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_lookup() {
    REGISTER_TEST_TEST_LOOKUP.p().construct(
        Some(test_test_lookup),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestLookup".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_LOOKUP.p());
}

pub unsafe fn test_test_frame1() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestFrame1(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_FRAME1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_frame1() {
    REGISTER_TEST_TEST_FRAME1.p().construct(
        Some(test_test_frame1),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestFrame1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_FRAME1.p());
}

pub unsafe fn test_test_new() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestNew(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_NEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_new() {
    REGISTER_TEST_TEST_NEW.p().construct(
        Some(test_test_new),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestNew".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_NEW.p());
}

pub unsafe fn test_test_struct_constructor() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestStructConstructor(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_STRUCT_CONSTRUCTOR: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_struct_constructor() {
    REGISTER_TEST_TEST_STRUCT_CONSTRUCTOR.p().construct(
        Some(test_test_struct_constructor),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestStructConstructor".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_STRUCT_CONSTRUCTOR.p());
}

pub unsafe fn test_test_new_fixed_array_from_spread() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestNewFixedArrayFromSpread(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_NEW_FIXED_ARRAY_FROM_SPREAD: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_new_fixed_array_from_spread() {
    REGISTER_TEST_TEST_NEW_FIXED_ARRAY_FROM_SPREAD.p().construct(
        Some(test_test_new_fixed_array_from_spread),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestNewFixedArrayFromSpread".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_NEW_FIXED_ARRAY_FROM_SPREAD.p());
}

pub unsafe fn test_test_slices() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestSlices();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_SLICES: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_slices() {
    REGISTER_TEST_TEST_SLICES.p().construct(
        Some(test_test_slices),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestSlices".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_SLICES.p());
}

pub unsafe fn test_test_slice_enumeration() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestSliceEnumeration(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_SLICE_ENUMERATION: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_slice_enumeration() {
    REGISTER_TEST_TEST_SLICE_ENUMERATION.p().construct(
        Some(test_test_slice_enumeration),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestSliceEnumeration".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_SLICE_ENUMERATION.p());
}

pub unsafe fn test_test_static_assert() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestStaticAssert();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_STATIC_ASSERT: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_static_assert() {
    REGISTER_TEST_TEST_STATIC_ASSERT.p().construct(
        Some(test_test_static_assert),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestStaticAssert".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_STATIC_ASSERT.p());
}

pub unsafe fn test_test_redundant_array_element_check() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(
        m.base_torque_generated_exported_macros_assembler.TestRedundantArrayElementCheck(
            m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
        ),
    ));
    asm_tester.generate_code();
}

pub static REGISTER_TEST_TEST_REDUNDANT_ARRAY_ELEMENT_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_redundant_array_element_check() {
    REGISTER_TEST_TEST_REDUNDANT_ARRAY_ELEMENT_CHECK.p().construct(
        Some(test_test_redundant_array_element_check),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestRedundantArrayElementCheck".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_REDUNDANT_ARRAY_ELEMENT_CHECK.p());
}

pub unsafe fn test_test_redundant_smi_check() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(m.base_torque_generated_exported_macros_assembler.TestRedundantSmiCheck(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    )));
    asm_tester.generate_code();
}

pub static REGISTER_TEST_TEST_REDUNDANT_SMI_CHECK: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_redundant_smi_check() {
    REGISTER_TEST_TEST_REDUNDANT_SMI_CHECK.p().construct(
        Some(test_test_redundant_smi_check),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestRedundantSmiCheck".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_REDUNDANT_SMI_CHECK.p());
}

pub unsafe fn test_test_generic_struct1() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestGenericStruct1();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_GENERIC_STRUCT1: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_generic_struct1() {
    REGISTER_TEST_TEST_GENERIC_STRUCT1.p().construct(
        Some(test_test_generic_struct1),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestGenericStruct1".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_GENERIC_STRUCT1.p());
}

pub unsafe fn test_test_generic_struct2() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::object!(asm_tester = CodeAssemblerTester::construct(isolate, c"test".p()));
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.return_(TNode::from_t_node_smi(m.base_torque_generated_exported_macros_assembler.TestGenericStruct2().snd.fst));
    rt::object!(ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), 0));
    ft.call();
}

pub static REGISTER_TEST_TEST_GENERIC_STRUCT2: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_generic_struct2() {
    REGISTER_TEST_TEST_GENERIC_STRUCT2.p().construct(
        Some(test_test_generic_struct2),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestGenericStruct2".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    // Untag all of the parameters to get plain integer values.
    let val = m.unchecked_cast_t_node::<Uint8T, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_23_VALUE.p() })),
    ))));
    let expected_a = m.unchecked_cast_t_node::<BoolT, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_4_VALUE.p() })),
    ))));
    let expected_b = m.unchecked_cast_t_node::<Uint16T, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(
        m.smi_to_int32(m.parameter_2::<Smi>(
            3,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_7_VALUE.p() }),
        )),
    )));
    let expected_c = m.unchecked_cast_t_node::<Uint32T, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(
        m.smi_to_int32(m.parameter_2::<Smi>(
            4,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_131_VALUE.p() }),
        )),
    )));
    let expected_d = m.unchecked_cast_t_node::<BoolT, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(5, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_86_VALUE.p() })),
    ))));
    // Call the Torque-defined macro, which verifies that reading each bitfield
    // out of val yields the correct result.
    m.base_torque_generated_exported_macros_assembler
        .TestBitFieldLoad(val, expected_a, expected_b, expected_c, expected_d);
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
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
                    ft.call_with_arg1_with_4_args(
                        ft.val_f64(val as f64),
                        ft.val_f64(a as f64),
                        ft.val_f64(b as f64),
                        ft.val_f64(c as f64),
                        ft.val_f64(d as f64),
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
    REGISTER_TEST_TEST_BIT_FIELD_LOAD.p().construct(
        Some(test_test_bit_field_load),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestBitFieldLoad".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    // Untag the parameters to get a plain integer value.
    let val = m.unchecked_cast_t_node::<Uint8T, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_156_VALUE.p() })),
    ))));
    m.base_torque_generated_exported_macros_assembler.TestBitFieldStore(val);
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    // Test every possible bit combination for this 8-bit value.
    for i in 0..256i32 {
        ft.call_with_arg1_object(ft.val_f64(i as f64));
    }
}

pub static REGISTER_TEST_TEST_BIT_FIELD_STORE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_store() {
    REGISTER_TEST_TEST_BIT_FIELD_STORE.p().construct(
        Some(test_test_bit_field_store),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestBitFieldStore".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    // Untag all of the parameters to get plain integer values.
    let mut a = m.unchecked_cast_t_node::<BoolT, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_2_VALUE.p() })),
    ))));
    let mut b = m.unchecked_cast_t_node::<Uint16T, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_5_VALUE.p() })),
    ))));
    let mut c = m.unchecked_cast_t_node::<Uint32T, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(3, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_154_VALUE.p() })),
    ))));
    let mut d = m.unchecked_cast_t_node::<BoolT, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(4, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_133_VALUE.p() })),
    ))));
    // Call the Torque-defined macro, which verifies that reading each bitfield
    // out of val yields the correct result.
    m.base_torque_generated_exported_macros_assembler.TestBitFieldInit(a, b, c, d);
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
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
                    ft.call_with_arg1_with_3_args(
                        ft.val_f64(a as f64),
                        ft.val_f64(b as f64),
                        ft.val_f64(c as f64),
                        ft.val_f64(d as f64),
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
    REGISTER_TEST_TEST_BIT_FIELD_INIT.p().construct(
        Some(test_test_bit_field_init),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestBitFieldInit".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    // Untag the parameters to get a plain integer value.
    let val2 = m.unchecked_cast_t_node::<Uint32T, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_46_VALUE.p() })),
    ))));
    let val3 = m.unchecked_cast_t_node::<UintPtrT, UintPtrT>(m.change_uint32_to_word(TNode::from_t_node_uint32_t(
        m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(m.parameter_2::<Smi>(
            2,
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_53_VALUE.p() }),
        )))),
    )));
    m.base_torque_generated_exported_macros_assembler.TestBitFieldUintptrOps(val2, val3);
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    // Construct the expected test values.
    let val2: i32 = 3 | (61 << 5);
    let val3: i32 = 1 | (500 << 1) | (0x1cc << 10);
    ft.call_with_arg1_with_arg_object(ft.val_f64(val2 as f64), ft.val_f64(val3 as f64));
}

pub static REGISTER_TEST_TEST_BIT_FIELD_UINTPTR_OPS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_uintptr_ops() {
    REGISTER_TEST_TEST_BIT_FIELD_UINTPTR_OPS.p().construct(
        Some(test_test_bit_field_uintptr_ops),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestBitFieldUintptrOps".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let a = m.unchecked_cast_t_node::<BoolT, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(0, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_135_VALUE.p() })),
    ))));
    let b = m.smi_to_int32(
        m.parameter_2::<Smi>(1, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_22_VALUE.p() })),
    );
    let c = m.unchecked_cast_t_node::<BoolT, Uint32T>(m.unsigned(TNode::from_t_node_int32_t(m.smi_to_int32(
        m.parameter_2::<Smi>(2, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_153_VALUE.p() })),
    ))));
    m.base_torque_generated_exported_macros_assembler.TestBitFieldMultipleFlags(a, b, c);
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    // No need to call it; we just checked StaticAsserts during compilation.
}

pub static REGISTER_TEST_TEST_BIT_FIELD_MULTIPLE_FLAGS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_bit_field_multiple_flags() {
    REGISTER_TEST_TEST_BIT_FIELD_MULTIPLE_FLAGS.p().construct(
        Some(test_test_bit_field_multiple_flags),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestBitFieldMultipleFlags".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_BIT_FIELD_MULTIPLE_FLAGS.p());
}

pub unsafe fn test_test_test_parent_frame_arguments() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestParentFrameArguments(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    asm_tester.generate_code();
}

pub static REGISTER_TEST_TEST_TEST_PARENT_FRAME_ARGUMENTS: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_test_parent_frame_arguments() {
    REGISTER_TEST_TEST_TEST_PARENT_FRAME_ARGUMENTS.p().construct(
        Some(test_test_test_parent_frame_arguments),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestTestParentFrameArguments".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestWord8Phi();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_WORD8_PHI: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_word8_phi() {
    REGISTER_TEST_TEST_WORD8_PHI.p().construct(
        Some(test_test_word8_phi),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestWord8Phi".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    rt::scoped!(string, data = string::with_value(c"Hello World!".p(), rt::zeroed!(allocator<i8>)));
    m.base_torque_generated_exported_macros_assembler
        .TestOffHeapSlice(m.pointer_constant(data.data_mut().cast()), m.int_ptr_constant(data.size() as isize));
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_OFF_HEAP_SLICE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_off_heap_slice() {
    REGISTER_TEST_TEST_OFF_HEAP_SLICE.p().construct(
        Some(test_test_off_heap_slice),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestOffHeapSlice".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let context = Handle_2::<Context>::from_handle(Utils::open_handle_context(
        Isolate::get_current().get_current_context().deref(),
    ));
    m.base_torque_generated_exported_macros_assembler.TestCallMultiReturnBuiltin(
        m.unchecked_cast_t_node::<Context, Context>(m.heap_constant_no_hole::<Context, Handle_2<Context>>(context)),
    );
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CALL_MULTI_RETURN_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_call_multi_return_builtin() {
    REGISTER_TEST_TEST_CALL_MULTI_RETURN_BUILTIN.p().construct(
        Some(test_test_call_multi_return_builtin),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestCallMultiReturnBuiltin".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    {
        let lazy_number = lazy_number.p();
        rt::scoped!(
            function_3<TNode<Smi>>,
            lazy = rt::function!(move || m.smi_constant_i32({
                let v = *lazy_number;
                *lazy_number.m() = v.wrapping_add(1);
                v
            }))
        );
        m.return_(TNode::from_t_node_smi(
            m.base_torque_generated_exported_macros_assembler
                .TestRunLazyTwice(Ptr::to(&mut rt::scoped(function_3::new_copy(lazy.p())).0)),
        ));
    }
    check_eq!(lazy_number, 5, c"lazyNumber == 5");
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
    check_eq!(7, cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value(), c"7 == Cast<Smi>(*result).value()");
}

pub static REGISTER_TEST_TEST_RUN_LAZY_TWICE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_run_lazy_twice() {
    REGISTER_TEST_TEST_RUN_LAZY_TWICE.p().construct(
        Some(test_test_run_lazy_twice),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestRunLazyTwice".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_RUN_LAZY_TWICE.p());
}

pub unsafe fn test_test_create_lazy_node_from_torque() {
    CcTest::initialize_vm();
    let isolate = CcTest::i_isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    m.base_torque_generated_exported_macros_assembler.TestCreateLazyNodeFromTorque();
    m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_CREATE_LAZY_NODE_FROM_TORQUE: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_create_lazy_node_from_torque() {
    REGISTER_TEST_TEST_CREATE_LAZY_NODE_FROM_TORQUE.p().construct(
        Some(test_test_create_lazy_node_from_torque),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestCreateLazyNodeFromTorque".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let arg = m.smi_constant_i32(42);
    let result =
        m.call_builtin_with_arg::<Object, Smi>(builtin::TestCallNever, TNode::from_t_node_context(context), arg);
    m.return_(result);
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = DirectHandle::<Object, Handle<Object>>::from_handle(ft.call().to_handle_checked_2());
    check_eq!(
        42,
        cast::<Smi, Object, _, TaggedSmi>(result.deref_object()).value(),
        c"42 == Cast<Smi>(*result).value()"
    );
}

pub static REGISTER_TEST_TEST_RETURN_NEVER_NOT_CALLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_return_never_not_called() {
    REGISTER_TEST_TEST_RETURN_NEVER_NOT_CALLED.p().construct(
        Some(test_test_return_never_not_called),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestReturnNever_NotCalled".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let arg = m.smi_constant_i32(1);
    let result =
        m.call_builtin_with_arg::<Object, Smi>(builtin::TestCallNever, TNode::from_t_node_context(context), arg);
    m.return_(result);
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = MaybeDirectHandle::from_maybe_handle(ft.call());
    check!(result.is_null(), c"result.is_null()");
    check!(isolate.has_exception(), c"isolate->has_exception()");
}

pub static REGISTER_TEST_TEST_RETURN_NEVER_RUNTIME_CALLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_return_never_runtime_called() {
    REGISTER_TEST_TEST_RETURN_NEVER_RUNTIME_CALLED.p().construct(
        Some(test_test_return_never_runtime_called),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestReturnNever_Runtime_Called".p(),
        true,
        true,
        Ptr::null(),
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
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let arg = m.smi_constant_i32(-1);
    let result =
        m.call_builtin_with_arg::<Object, Smi>(builtin::TestCallNever, TNode::from_t_node_context(context), arg);
    m.return_(result);
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    let result = MaybeDirectHandle::from_maybe_handle(ft.call());
    check!(result.is_null(), c"result.is_null()");
    check!(isolate.has_exception(), c"isolate->has_exception()");
}

pub static REGISTER_TEST_TEST_RETURN_NEVER_BUILTIN_CALLED: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_return_never_builtin_called() {
    REGISTER_TEST_TEST_RETURN_NEVER_BUILTIN_CALLED.p().construct(
        Some(test_test_return_never_builtin_called),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestReturnNever_Builtin_Called".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_RETURN_NEVER_BUILTIN_CALLED.p());
}

pub static GLOBAL_USE_COUNTS: rt::Global<Ptr<i32>> = rt::Global::new(Ptr::null());

pub unsafe fn mock_use_counter_callback(isolate: Ptr<Isolate>, feature: UseCounterFeature) {
    let p = (*GLOBAL_USE_COUNTS.p()).offset(feature as isize);
    *p.m() = (*p).wrapping_add(1);
}

pub unsafe fn mock_use_counter_callback_plain(p0: *mut Isolate, p1: u32) {
    mock_use_counter_callback(Ptr::new(p0), UseCounterFeature::from_raw(p1))
}

/// Test @incrementUseCounter
pub unsafe fn test_test_increment_use_counter_in_builtin() {
    CcTest::initialize_vm();
    let isolate = CcTest::isolate();
    let _scope = rt::scoped(v8_local_handle::HandleScope::new(isolate));
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
        [0; UseCounterFeature::UseCounterFeatureCount as usize];
    *GLOBAL_USE_COUNTS.p().m() = use_counts.p().cast();
    CcTest::isolate().set_use_counter_callback(Some(mock_use_counter_callback_plain));
    let i_isolate = CcTest::i_isolate();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(i_isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    let context = m.get_js_context_parameter();
    let result =
        m.call_builtin_builtin(builtin::TestIncrementArraySpeciesModified, TNode::from_t_node_context(context));
    m.return_(result);
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    check_eq!(
        0,
        use_counts[UseCounterFeature::ArraySpeciesModified as usize],
        c"0 == use_counts[v8::Isolate::kArraySpeciesModified]"
    );
    ft.call();
    check_eq!(
        1,
        use_counts[UseCounterFeature::ArraySpeciesModified as usize],
        c"1 == use_counts[v8::Isolate::kArraySpeciesModified]"
    );
    *GLOBAL_USE_COUNTS.p().m() = Ptr::null();
}

pub static REGISTER_TEST_TEST_INCREMENT_USE_COUNTER_IN_BUILTIN: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_increment_use_counter_in_builtin() {
    REGISTER_TEST_TEST_INCREMENT_USE_COUNTER_IN_BUILTIN.p().construct(
        Some(test_test_increment_use_counter_in_builtin),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestIncrementUseCounterInBuiltin".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_TEST_INCREMENT_USE_COUNTER_IN_BUILTIN.p());
}

pub unsafe fn test_test_node_power() {
    let isolate = CcTest::init_isolate_once();
    let num_params: i32 = 0;
    rt::object!(
        asm_tester =
            CodeAssemblerTester::construct_with_parameter_count(isolate, js_parameter_count(num_params), c"test".p())
    );
    rt::object!(m = TestTorqueAssembler::construct(asm_tester.state()));
    {
        let context = m.get_js_context_parameter();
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
        for c in rt::each_in(cases.p()) {
            let s1 = m.smi_constant_i32(c.s1);
            let n1 = m.smi_constant_i32(c.n1);
            let n2 = m.smi_constant_i32(c.n2);
            let n = m.smi_constant_i32(c.n);
            let p32 = m.base_torque_generated_exported_macros_assembler.NodePower32(context, s1, n1, n2, n);
            let p = m.base_torque_generated_exported_macros_assembler.NodePower(context, s1, n1, n2, n);
            m.fast_check(m.tagged_equal(
                TNode::from_t_node_smi(p32),
                TNode::from_t_node_smi(p),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_34_VALUE.p() }),
            ));
        }
        m.return_(TNode::from_t_node_undefined_read_only(m.undefined_constant()));
    }
    rt::object!(
        ft = FunctionTester::construct_with_code(DirectHandle::from_handle(asm_tester.generate_code()), num_params)
    );
    ft.call();
}

pub static REGISTER_TEST_TEST_NODE_POWER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_test_node_power() {
    REGISTER_TEST_TEST_NODE_POWER.p().construct(
        Some(test_test_node_power),
        c"../../test/cctest/torque/test-torque.cc".p(),
        c"TestNodePower".p(),
        true,
        true,
        Ptr::null(),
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
