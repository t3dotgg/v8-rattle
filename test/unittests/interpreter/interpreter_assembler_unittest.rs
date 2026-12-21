// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-assembler-unittest.cc, test/unittests/interpreter/interpreter-assembler-unittest.h

use std::ptr;
use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::memory::{
    UniquePtrInterpreterAssemblerTestBytecodeOperandTest, UniquePtrInterpreterAssemblerTestCallRuntime2Test,
    UniquePtrInterpreterAssemblerTestCallRuntimeTest, UniquePtrInterpreterAssemblerTestGetContextTest,
    UniquePtrInterpreterAssemblerTestLoadObjectFieldTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize_2;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    InterpreterDispatchDescriptor, InterpreterDispatchDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{IntPtrT, TNode, Uint32T, Word32T};
use crate::src::common::globals::{BITS_PER_BYTE, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2};
use crate::src::compiler::code_assembler::CodeAssemblerState;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle_2;
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandSize, OperandType, operand_scale};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter_assembler::{InterpreterAssembler, RegListNodePair};
use crate::src::objects::code_kind::CodeKind;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::runtime::runtime::{FunctionId, RuntimeFunction};
use crate::test_::unittests::compiler::node_test_utils::{
    is_bitcast_word_to_tagged, is_call_with_value3_matcher_and_control_matcher,
    is_call_with_value3_matcher_and_effect_matcher, is_change_int32_to_int_ptr, is_change_uint32_to_word,
    is_external_constant, is_heap_constant, is_int32_constant, is_int32_mul, is_int64_constant, is_int_ptr_add,
    is_int_ptr_constant, is_load, is_load_from_object, is_load_parent_frame_pointer, is_parameter, is_store,
    is_word32_or, is_word32_shl, is_word32_xor, is_word64_xor, is_word_shl,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_interpreter_assembler_test;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, N__STATIC, PredicateFormatterFromMatcher, expect_that_3, expect_that_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{EqMatcher, Matcher, eq};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestState {
    pub base: CodeAssemblerState,
}

rt::derives!(InterpreterAssemblerTestState, base: CodeAssemblerState);

impl InterpreterAssemblerTestState {
    #[inline]
    pub unsafe fn destroy(&self) { CodeAssemblerState::destroy(self); }
}

impl rt::Destroy for InterpreterAssemblerTestState {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterAssemblerTestState) { InterpreterAssemblerTestState::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(InterpreterAssemblerTest, base: TestWithIsolateAndZone);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerForTest {
    pub base: InterpreterAssembler,
}

rt::derives!(InterpreterAssemblerForTest, base: InterpreterAssembler);

impl InterpreterAssemblerForTest {
    #[inline]
    pub unsafe fn construct(
        &self,
        state: Ptr<InterpreterAssemblerTestState>,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(self, state.cast(), bytecode, operand_scale);
    }
}

impl rt::Destroy for InterpreterAssemblerForTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterAssemblerForTest) { InterpreterAssemblerForTest::destroy(&*this) }
}

impl InterpreterAssemblerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INTERPRETER_ASSEMBLER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestVtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTest),
    pub delete: unsafe fn(*mut InterpreterAssemblerTest),
    pub set_up: unsafe fn(*mut InterpreterAssemblerTest),
    pub tear_down: unsafe fn(*mut InterpreterAssemblerTest),
    pub test_body: unsafe fn(*mut InterpreterAssemblerTest),
    pub setup: unsafe fn(*mut InterpreterAssemblerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_ASSEMBLER_TEST_VTABLE: rt::Const<(rt::VTable<InterpreterAssemblerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InterpreterAssemblerTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

impl InterpreterAssemblerTestState {
    pub unsafe fn construct(&self, test: Ptr<InterpreterAssemblerTest>, bytecode: Bytecode) {
        CodeAssemblerState::construct(
            self,
            InternalTestWithIsolate::isolate(&*test),
            test.zone(),
            Ptr::to(&mut InterpreterDispatchDescriptor::new().base.base),
            CodeKind::BYTECODE_HANDLER,
            Bytecodes::to_string(bytecode),
            builtin::NoBuiltinId,
        );
    }
}

pub static BYTECODES: rt::Const<[Bytecode; 217]> = rt::Const::new([
    Bytecode::Wide,
    Bytecode::ExtraWide,
    Bytecode::DebugBreakWide,
    Bytecode::DebugBreakExtraWide,
    Bytecode::DebugBreak0,
    Bytecode::DebugBreak1,
    Bytecode::DebugBreak2,
    Bytecode::DebugBreak3,
    Bytecode::DebugBreak4,
    Bytecode::DebugBreak5,
    Bytecode::DebugBreak6,
    Bytecode::Ldar,
    Bytecode::LdaZero,
    Bytecode::LdaSmi,
    Bytecode::LdaUndefined,
    Bytecode::LdaNull,
    Bytecode::LdaTheHole,
    Bytecode::LdaTdzHole,
    Bytecode::LdaTrue,
    Bytecode::LdaFalse,
    Bytecode::LdaConstant,
    Bytecode::LdaContextSlotNoCell,
    Bytecode::LdaContextSlot,
    Bytecode::LdaImmutableContextSlot,
    Bytecode::LdaCurrentContextSlotNoCell,
    Bytecode::LdaCurrentContextSlot,
    Bytecode::LdaImmutableCurrentContextSlot,
    Bytecode::Star,
    Bytecode::Mov,
    Bytecode::PushContext,
    Bytecode::PopContext,
    Bytecode::TestReferenceEqual,
    Bytecode::TestUndetectable,
    Bytecode::TestNull,
    Bytecode::TestUndefined,
    Bytecode::TestTypeOf,
    Bytecode::LdaGlobal,
    Bytecode::LdaGlobalInsideTypeof,
    Bytecode::StaGlobal,
    Bytecode::StaContextSlotNoCell,
    Bytecode::StaCurrentContextSlotNoCell,
    Bytecode::StaContextSlot,
    Bytecode::StaCurrentContextSlot,
    Bytecode::LdaLookupSlot,
    Bytecode::LdaLookupContextSlotNoCell,
    Bytecode::LdaLookupContextSlot,
    Bytecode::LdaLookupGlobalSlot,
    Bytecode::LdaLookupSlotInsideTypeof,
    Bytecode::LdaLookupContextSlotNoCellInsideTypeof,
    Bytecode::LdaLookupContextSlotInsideTypeof,
    Bytecode::LdaLookupGlobalSlotInsideTypeof,
    Bytecode::StaLookupSlot,
    Bytecode::GetNamedProperty,
    Bytecode::GetNamedPropertyFromSuper,
    Bytecode::GetKeyedProperty,
    Bytecode::GetEnumeratedKeyedProperty,
    Bytecode::GetPrivateField,
    Bytecode::LdaModuleVariable,
    Bytecode::StaModuleVariable,
    Bytecode::SetNamedProperty,
    Bytecode::DefineNamedOwnProperty,
    Bytecode::DefineNamedOwnPropertyInLiteral,
    Bytecode::SetKeyedProperty,
    Bytecode::DefineKeyedOwnProperty,
    Bytecode::StaInArrayLiteral,
    Bytecode::DefineKeyedOwnPropertyInLiteral,
    Bytecode::SetPrototypeProperties,
    Bytecode::SetPrivateField,
    Bytecode::Add,
    Bytecode::Sub,
    Bytecode::Mul,
    Bytecode::Div,
    Bytecode::Mod,
    Bytecode::Exp,
    Bytecode::BitwiseOr,
    Bytecode::BitwiseXor,
    Bytecode::BitwiseAnd,
    Bytecode::ShiftLeft,
    Bytecode::ShiftRight,
    Bytecode::ShiftRightLogical,
    Bytecode::Add_StringConstant_Internalize,
    Bytecode::AddSmi,
    Bytecode::SubSmi,
    Bytecode::MulSmi,
    Bytecode::DivSmi,
    Bytecode::ModSmi,
    Bytecode::ExpSmi,
    Bytecode::BitwiseOrSmi,
    Bytecode::BitwiseXorSmi,
    Bytecode::BitwiseAndSmi,
    Bytecode::ShiftLeftSmi,
    Bytecode::ShiftRightSmi,
    Bytecode::ShiftRightLogicalSmi,
    Bytecode::Inc,
    Bytecode::Dec,
    Bytecode::Negate,
    Bytecode::BitwiseNot,
    Bytecode::ToBooleanLogicalNot,
    Bytecode::LogicalNot,
    Bytecode::TypeOf,
    Bytecode::DeletePropertyStrict,
    Bytecode::DeletePropertySloppy,
    Bytecode::GetSuperConstructor,
    Bytecode::FindNonDefaultConstructorOrConstruct,
    Bytecode::CallAnyReceiver,
    Bytecode::CallProperty,
    Bytecode::CallProperty0,
    Bytecode::CallProperty1,
    Bytecode::CallProperty2,
    Bytecode::CallUndefinedReceiver,
    Bytecode::CallUndefinedReceiver0,
    Bytecode::CallUndefinedReceiver1,
    Bytecode::CallUndefinedReceiver2,
    Bytecode::CallWithSpread,
    Bytecode::CallRuntime,
    Bytecode::CallRuntimeForPair,
    Bytecode::CallJSRuntime,
    Bytecode::InvokeIntrinsic,
    Bytecode::Construct,
    Bytecode::ConstructWithSpread,
    Bytecode::ConstructForwardAllArgs,
    Bytecode::TestEqual,
    Bytecode::TestEqualStrict,
    Bytecode::TestLessThan,
    Bytecode::TestGreaterThan,
    Bytecode::TestLessThanOrEqual,
    Bytecode::TestGreaterThanOrEqual,
    Bytecode::TestInstanceOf,
    Bytecode::TestIn,
    Bytecode::ToName,
    Bytecode::ToNumber,
    Bytecode::ToNumeric,
    Bytecode::ToObject,
    Bytecode::ToString,
    Bytecode::ToBoolean,
    Bytecode::CreateRegExpLiteral,
    Bytecode::CreateArrayLiteral,
    Bytecode::CreateArrayFromIterable,
    Bytecode::CreateEmptyArrayLiteral,
    Bytecode::CreateObjectLiteral,
    Bytecode::CreateEmptyObjectLiteral,
    Bytecode::CloneObject,
    Bytecode::GetTemplateObject,
    Bytecode::CreateClosure,
    Bytecode::CreateBlockContext,
    Bytecode::CreateCatchContext,
    Bytecode::CreateFunctionContext,
    Bytecode::CreateFunctionContextWithCells,
    Bytecode::CreateEvalContext,
    Bytecode::CreateWithContext,
    Bytecode::CreateMappedArguments,
    Bytecode::CreateUnmappedArguments,
    Bytecode::CreateRestParameter,
    Bytecode::JumpLoop,
    Bytecode::Jump,
    Bytecode::JumpConstant,
    Bytecode::JumpIfNullConstant,
    Bytecode::JumpIfNotNullConstant,
    Bytecode::JumpIfUndefinedConstant,
    Bytecode::JumpIfNotUndefinedConstant,
    Bytecode::JumpIfUndefinedOrNullConstant,
    Bytecode::JumpIfTrueConstant,
    Bytecode::JumpIfFalseConstant,
    Bytecode::JumpIfJSReceiverConstant,
    Bytecode::JumpIfForInDoneConstant,
    Bytecode::JumpIfToBooleanTrueConstant,
    Bytecode::JumpIfToBooleanFalseConstant,
    Bytecode::JumpIfToBooleanTrue,
    Bytecode::JumpIfToBooleanFalse,
    Bytecode::JumpIfTrue,
    Bytecode::JumpIfFalse,
    Bytecode::JumpIfNull,
    Bytecode::JumpIfNotNull,
    Bytecode::JumpIfUndefined,
    Bytecode::JumpIfNotUndefined,
    Bytecode::JumpIfUndefinedOrNull,
    Bytecode::JumpIfJSReceiver,
    Bytecode::JumpIfForInDone,
    Bytecode::SwitchOnSmiNoFeedback,
    Bytecode::ForInEnumerate,
    Bytecode::ForInPrepare,
    Bytecode::ForInNext,
    Bytecode::ForInStep,
    Bytecode::ForOfNext,
    Bytecode::SetPendingMessage,
    Bytecode::Throw,
    Bytecode::ReThrow,
    Bytecode::Return,
    Bytecode::ThrowReferenceErrorIfTdzHole,
    Bytecode::ThrowSuperNotCalledIfTdzHole,
    Bytecode::ThrowSuperAlreadyCalledIfNotTdzHole,
    Bytecode::ThrowIfNotSuperConstructor,
    Bytecode::SwitchOnGeneratorState,
    Bytecode::SuspendGenerator,
    Bytecode::ResumeGenerator,
    Bytecode::GetIterator,
    Bytecode::ArrayDestructure,
    Bytecode::Debugger,
    Bytecode::IncBlockCounter,
    Bytecode::Abort,
    Bytecode::Star15,
    Bytecode::Star14,
    Bytecode::Star13,
    Bytecode::Star12,
    Bytecode::Star11,
    Bytecode::Star10,
    Bytecode::Star9,
    Bytecode::Star8,
    Bytecode::Star7,
    Bytecode::Star6,
    Bytecode::Star5,
    Bytecode::Star4,
    Bytecode::Star3,
    Bytecode::Star2,
    Bytecode::Star1,
    Bytecode::Star0,
    Bytecode::Illegal,
]);

impl InterpreterAssemblerForTest {
    pub unsafe fn destroy(&self) {
        // Tests don't necessarily read and write accumulator but
        // InterpreterAssembler checks accumulator uses.
        if Bytecodes::reads_accumulator(self.bytecode()) {
            self.get_accumulator();
        }
        if Bytecodes::writes_accumulator(self.bytecode()) {
            self.set_accumulator(TNode::from_t_node_null_read_only(self.null_constant()));
        }
        if Bytecodes::clobbers_accumulator(self.bytecode()) {
            self.clobber_accumulator(TNode::from_t_node_null_read_only(self.null_constant()));
        }
        if Bytecodes::writes_implicit_register(self.bytecode()) {
            self.store_register_for_short_star(
                TNode::from_t_node_null_read_only(self.null_constant()),
                TNode::from_t_node_int_ptr_t(self.int_ptr_constant(2)),
            );
        }
        InterpreterAssembler::destroy(self);
    }

    pub unsafe fn is_load(
        &self,
        ret: Ptr<Matcher<Ptr<Node>>>,
        rep_matcher: Ptr<Matcher<MachineType>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        rt::object!(
            Matcher<Ptr<Node>>,
            t = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
        );
        rt::object!(
            Matcher<Ptr<Node>>,
            t_2 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
        );
        is_load(ret, rep_matcher, base_matcher, index_matcher, t, t_2);
    }

    pub unsafe fn is_load_from_object(
        &self,
        ret: Ptr<Matcher<Ptr<Node>>>,
        rep_matcher: Ptr<Matcher<MachineType>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        rt::object!(
            Matcher<Ptr<Node>>,
            t = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
        );
        rt::object!(
            Matcher<Ptr<Node>>,
            t_2 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
        );
        is_load_from_object(ret, rep_matcher, base_matcher, index_matcher, t, t_2);
    }

    pub unsafe fn is_store(
        &self,
        ret: Ptr<Matcher<Ptr<Node>>>,
        rep_matcher: Ptr<Matcher<StoreRepresentation>>,
        base_matcher: Ptr<Matcher<Ptr<Node>>>,
        index_matcher: Ptr<Matcher<Ptr<Node>>>,
        value_matcher: Ptr<Matcher<Ptr<Node>>>,
    ) {
        rt::object!(
            Matcher<Ptr<Node>>,
            t = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
        );
        rt::object!(
            Matcher<Ptr<Node>>,
            t_2 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
        );
        is_store(ret, rep_matcher, base_matcher, index_matcher, value_matcher, t, t_2);
    }

    pub unsafe fn is_word_not(&self, ret: Ptr<Matcher<Ptr<Node>>>, value_matcher: Ptr<Matcher<Ptr<Node>>>) {
        if SYSTEM_POINTER_SIZE == 8 {
            rt::object!(Matcher<isize>, t = <Matcher<isize>>::construct_from_value(-1));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int64_constant(t));
            is_word64_xor(ret, value_matcher, t_2);
        } else {
            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(-1));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
            is_word32_xor(ret, value_matcher, t_2);
        }
    }

    pub unsafe fn is_unsigned_byte_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32) {
        rt::object!(Matcher<MachineType>, t = <Matcher<MachineType>>::construct_from_value(MachineType::Uint8()));
        rt::object!(
            Matcher<i32>,
            t_3 = <Matcher<i32>>::construct_from_value(
                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32
            )
        );
        rt::object!(Matcher<Ptr<Node>>, t_2 = is_parameter(t_3));
        rt::object!(
            Matcher<i32>,
            t_6 = <Matcher<i32>>::construct_from_value(
                InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32
            )
        );
        rt::object!(Matcher<Ptr<Node>>, t_5 = is_parameter(t_6));
        rt::object!(Matcher<Ptr<Node>>, t_7 = is_int_ptr_constant(offset as isize));
        rt::object!(Matcher<Ptr<Node>>, t_4 = is_int_ptr_add(t_5, t_7));
        self.is_load(ret, t, t_2, t_4);
    }

    pub unsafe fn is_signed_byte_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32) {
        rt::object!(Matcher<MachineType>, t = <Matcher<MachineType>>::construct_from_value(MachineType::Int8()));
        rt::object!(
            Matcher<i32>,
            t_3 = <Matcher<i32>>::construct_from_value(
                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32
            )
        );
        rt::object!(Matcher<Ptr<Node>>, t_2 = is_parameter(t_3));
        rt::object!(
            Matcher<i32>,
            t_6 = <Matcher<i32>>::construct_from_value(
                InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32
            )
        );
        rt::object!(Matcher<Ptr<Node>>, t_5 = is_parameter(t_6));
        rt::object!(Matcher<Ptr<Node>>, t_7 = is_int_ptr_constant(offset as isize));
        rt::object!(Matcher<Ptr<Node>>, t_4 = is_int_ptr_add(t_5, t_7));
        self.is_load(ret, t, t_2, t_4);
    }

    pub unsafe fn is_unsigned_short_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            rt::object!(Matcher<MachineType>, t = <Matcher<MachineType>>::construct_from_value(MachineType::Uint16()));
            rt::object!(
                Matcher<i32>,
                t_3 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_parameter(t_3));
            rt::object!(
                Matcher<i32>,
                t_6 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_parameter(t_6));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_int_ptr_constant(offset as isize));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_int_ptr_add(t_5, t_7));
            self.is_load(ret, t, t_2, t_4);
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 1;
            let mut bytes = rt::room!([Matcher<Ptr<Node>>; 2]);
            rt::construct_array(bytes.p().cast::<Matcher<Ptr<Node>>>(), rt::len(bytes.p()), |e_8| {
                *e_8.m() = <Matcher<Ptr<Node>>>::new()
            });
            let _bytes = rt::guard(bytes.p());
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<Ptr<Node>>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<Ptr<Node>>);
                    rt::temp!(t_6, Matcher<Ptr<Node>>);
                    rt::temp!(t_7, Matcher<Ptr<Node>>);
                    rt::temp!(t_8, Matcher<Ptr<Node>>);
                    bytes.p().cast::<Matcher<Ptr<Node>>>().offset(i as isize).assign_move({
                        t.p().construct_from_value(MachineType::Uint8());
                        let a = t.live();
                        t_2.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32);
                        is_parameter(t_3.p(), t_2.live());
                        let a_2 = t_3.live();
                        t_4.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32);
                        is_parameter(t_5.p(), t_4.live());
                        let a_3 = t_5.live();
                        is_int_ptr_constant(
                            t_6.p(),
                            offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i)) as isize,
                        );
                        is_int_ptr_add(t_7.p(), a_3, t_6.live());
                        self.is_load(t_8.p(), a, a_2, t_7.live());
                        t_8.live()
                    });
                }
                i += 1;
            }
            let a = bytes[0].p();
            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_word32_shl(a, t_2));
            is_word32_or(ret, t_3, bytes[1].p());
        }
    }

    pub unsafe fn is_signed_short_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            rt::object!(Matcher<MachineType>, t = <Matcher<MachineType>>::construct_from_value(MachineType::Int16()));
            rt::object!(
                Matcher<i32>,
                t_3 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_parameter(t_3));
            rt::object!(
                Matcher<i32>,
                t_6 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_parameter(t_6));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_int_ptr_constant(offset as isize));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_int_ptr_add(t_5, t_7));
            self.is_load(ret, t, t_2, t_4);
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 1;
            let mut bytes = rt::room!([Matcher<Ptr<Node>>; 2]);
            rt::construct_array(bytes.p().cast::<Matcher<Ptr<Node>>>(), rt::len(bytes.p()), |e_8| {
                *e_8.m() = <Matcher<Ptr<Node>>>::new()
            });
            let _bytes = rt::guard(bytes.p());
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<Ptr<Node>>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<Ptr<Node>>);
                    rt::temp!(t_6, Matcher<Ptr<Node>>);
                    rt::temp!(t_7, Matcher<Ptr<Node>>);
                    rt::temp!(t_8, Matcher<Ptr<Node>>);
                    bytes.p().cast::<Matcher<Ptr<Node>>>().offset(i as isize).assign_move({
                        t.p().construct_from_value(if i == 0 { MachineType::Int8() } else { MachineType::Uint8() });
                        let a = t.live();
                        t_2.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32);
                        is_parameter(t_3.p(), t_2.live());
                        let a_2 = t_3.live();
                        t_4.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32);
                        is_parameter(t_5.p(), t_4.live());
                        let a_3 = t_5.live();
                        is_int_ptr_constant(
                            t_6.p(),
                            offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i)) as isize,
                        );
                        is_int_ptr_add(t_7.p(), a_3, t_6.live());
                        self.is_load(t_8.p(), a, a_2, t_7.live());
                        t_8.live()
                    });
                }
                i += 1;
            }
            let a = bytes[0].p();
            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_word32_shl(a, t_2));
            is_word32_or(ret, t_3, bytes[1].p());
        }
    }

    pub unsafe fn is_unsigned_quad_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            rt::object!(Matcher<MachineType>, t = <Matcher<MachineType>>::construct_from_value(MachineType::Uint32()));
            rt::object!(
                Matcher<i32>,
                t_3 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_parameter(t_3));
            rt::object!(
                Matcher<i32>,
                t_6 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_parameter(t_6));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_int_ptr_constant(offset as isize));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_int_ptr_add(t_5, t_7));
            self.is_load(ret, t, t_2, t_4);
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 3;
            let mut bytes = rt::room!([Matcher<Ptr<Node>>; 4]);
            rt::construct_array(bytes.p().cast::<Matcher<Ptr<Node>>>(), rt::len(bytes.p()), |e_8| {
                *e_8.m() = <Matcher<Ptr<Node>>>::new()
            });
            let _bytes = rt::guard(bytes.p());
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<Ptr<Node>>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<Ptr<Node>>);
                    rt::temp!(t_6, Matcher<Ptr<Node>>);
                    rt::temp!(t_7, Matcher<Ptr<Node>>);
                    rt::temp!(t_8, Matcher<Ptr<Node>>);
                    bytes.p().cast::<Matcher<Ptr<Node>>>().offset(i as isize).assign_move({
                        t.p().construct_from_value(MachineType::Uint8());
                        let a = t.live();
                        t_2.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32);
                        is_parameter(t_3.p(), t_2.live());
                        let a_2 = t_3.live();
                        t_4.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32);
                        is_parameter(t_5.p(), t_4.live());
                        let a_3 = t_5.live();
                        is_int_ptr_constant(
                            t_6.p(),
                            offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i)) as isize,
                        );
                        is_int_ptr_add(t_7.p(), a_3, t_6.live());
                        self.is_load(t_8.p(), a, a_2, t_7.live());
                        t_8.live()
                    });
                }
                i += 1;
            }
            let a = bytes[0].p();
            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(3 * BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_word32_shl(a, t_2));
            let a_2 = bytes[1].p();
            rt::object!(Matcher<i32>, t_4 = <Matcher<i32>>::construct_from_value(2 * BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_constant(t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_word32_shl(a_2, t_5));
            let a_3 = bytes[2].p();
            rt::object!(Matcher<i32>, t_7 = <Matcher<i32>>::construct_from_value(1 * BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_8 = is_int32_constant(t_7));
            rt::object!(Matcher<Ptr<Node>>, t_9 = is_word32_shl(a_3, t_8));
            rt::object!(Matcher<Ptr<Node>>, t_10 = is_word32_or(t_9, bytes[3].p()));
            rt::object!(Matcher<Ptr<Node>>, t_11 = is_word32_or(t_6, t_10));
            is_word32_or(ret, t_3, t_11);
        }
    }

    pub unsafe fn is_signed_quad_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            rt::object!(Matcher<MachineType>, t = <Matcher<MachineType>>::construct_from_value(MachineType::Int32()));
            rt::object!(
                Matcher<i32>,
                t_3 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_parameter(t_3));
            rt::object!(
                Matcher<i32>,
                t_6 = <Matcher<i32>>::construct_from_value(
                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32
                )
            );
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_parameter(t_6));
            rt::object!(Matcher<Ptr<Node>>, t_7 = is_int_ptr_constant(offset as isize));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_int_ptr_add(t_5, t_7));
            self.is_load(ret, t, t_2, t_4);
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 3;
            let mut bytes = rt::room!([Matcher<Ptr<Node>>; 4]);
            rt::construct_array(bytes.p().cast::<Matcher<Ptr<Node>>>(), rt::len(bytes.p()), |e_8| {
                *e_8.m() = <Matcher<Ptr<Node>>>::new()
            });
            let _bytes = rt::guard(bytes.p());
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<Ptr<Node>>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<Ptr<Node>>);
                    rt::temp!(t_6, Matcher<Ptr<Node>>);
                    rt::temp!(t_7, Matcher<Ptr<Node>>);
                    rt::temp!(t_8, Matcher<Ptr<Node>>);
                    bytes.p().cast::<Matcher<Ptr<Node>>>().offset(i as isize).assign_move({
                        t.p().construct_from_value(if i == 0 { MachineType::Int8() } else { MachineType::Uint8() });
                        let a = t.live();
                        t_2.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32);
                        is_parameter(t_3.p(), t_2.live());
                        let a_2 = t_3.live();
                        t_4.p()
                            .construct_from_value(InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32);
                        is_parameter(t_5.p(), t_4.live());
                        let a_3 = t_5.live();
                        is_int_ptr_constant(
                            t_6.p(),
                            offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i)) as isize,
                        );
                        is_int_ptr_add(t_7.p(), a_3, t_6.live());
                        self.is_load(t_8.p(), a, a_2, t_7.live());
                        t_8.live()
                    });
                }
                i += 1;
            }
            let a = bytes[0].p();
            rt::object!(Matcher<i32>, t = <Matcher<i32>>::construct_from_value(3 * BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_2 = is_int32_constant(t));
            rt::object!(Matcher<Ptr<Node>>, t_3 = is_word32_shl(a, t_2));
            let a_2 = bytes[1].p();
            rt::object!(Matcher<i32>, t_4 = <Matcher<i32>>::construct_from_value(2 * BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_constant(t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_word32_shl(a_2, t_5));
            let a_3 = bytes[2].p();
            rt::object!(Matcher<i32>, t_7 = <Matcher<i32>>::construct_from_value(1 * BITS_PER_BYTE));
            rt::object!(Matcher<Ptr<Node>>, t_8 = is_int32_constant(t_7));
            rt::object!(Matcher<Ptr<Node>>, t_9 = is_word32_shl(a_3, t_8));
            rt::object!(Matcher<Ptr<Node>>, t_10 = is_word32_or(t_9, bytes[3].p()));
            rt::object!(Matcher<Ptr<Node>>, t_11 = is_word32_or(t_6, t_10));
            is_word32_or(ret, t_3, t_11);
        }
    }

    pub unsafe fn is_signed_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32, operand_size: OperandSize) {
        match operand_size {
            OperandSize::Byte => {
                self.is_signed_byte_operand(ret, offset);
            }
            OperandSize::Short => {
                self.is_signed_short_operand(ret, offset);
            }
            OperandSize::Quad => {
                self.is_signed_quad_operand(ret, offset);
            }
            OperandSize::None => {
                unreachable!();
            }
        }
    }

    pub unsafe fn is_unsigned_operand(&self, ret: Ptr<Matcher<Ptr<Node>>>, offset: i32, operand_size: OperandSize) {
        match operand_size {
            OperandSize::Byte => {
                self.is_unsigned_byte_operand(ret, offset);
            }
            OperandSize::Short => {
                self.is_unsigned_short_operand(ret, offset);
            }
            OperandSize::Quad => {
                self.is_unsigned_quad_operand(ret, offset);
            }
            OperandSize::None => {
                unreachable!();
            }
        }
    }

    pub unsafe fn is_load_register_operand(
        &self,
        ret: Ptr<Matcher<Ptr<Node>>>,
        offset: i32,
        operand_size: OperandSize,
    ) {
        let mut reg_operand = rt::room!(Matcher<Ptr<Node>>);
        {
            rt::object!(Matcher<Ptr<Node>>, t = self.is_signed_operand(offset, operand_size));
            is_change_int32_to_int_ptr(reg_operand.p(), t);
        }
        let _reg_operand = rt::guard(reg_operand.p());
        rt::object!(Matcher<MachineType>, t = <Matcher<MachineType>>::construct_from_value(MachineType::Pointer()));
        rt::object!(Matcher<Ptr<Node>>, t_3 = is_load_parent_frame_pointer());
        rt::object!(Matcher<Ptr<Node>>, t_4 = is_int_ptr_constant(SYSTEM_POINTER_SIZE_LOG2 as isize));
        rt::object!(Matcher<Ptr<Node>>, t_5 = is_word_shl(reg_operand.p(), t_4));
        rt::object!(Matcher<Ptr<Node>>, t_2 = self.is_load(t, t_3, t_5));
        is_bitcast_word_to_tagged(ret, t_2);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestBytecodeOperandTest {
    pub base: InterpreterAssemblerTest,
}

rt::derives!(InterpreterAssemblerTestBytecodeOperandTest, base: InterpreterAssemblerTest);

impl InterpreterAssemblerTestBytecodeOperandTest {
    pub unsafe fn test_body(&self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                        305,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"bytecode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(bytecode.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !bytecode_done {
                    for operand_scale in rt::values_in(OPERAND_SCALES.p()) {
                        let mut operand_scale_done = false;
                        while !operand_scale_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                                    306,
                                    t.shl_i8_array::<14>(Ptr::new(rt::literal(b"operand_scale\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl_2(operand_scale.p()),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !operand_scale_done {
                                {
                                    rt::object!(
                                        state = InterpreterAssemblerTestState::construct(self.p().cast(), bytecode)
                                    );
                                    rt::object!(
                                        m = InterpreterAssemblerForTest::construct(state, bytecode, operand_scale)
                                    );
                                    let number_of_operands = Bytecodes::number_of_operands(bytecode);
                                    for i in 0..number_of_operands {
                                        let offset = Bytecodes::get_operand_offset(bytecode, i, operand_scale);
                                        let operand_type = Bytecodes::get_operand_type(bytecode, i);
                                        let operand_size = Bytecodes::size_of_operand(operand_type, operand_scale);
                                        match Bytecodes::get_operand_type(bytecode, i) {
                                            OperandType::RegCount => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_count(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandCount(i)",
                                                    321
                                                );
                                            }
                                            OperandType::Flag8 => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_flag8(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandFlag8(i)",
                                                    325
                                                );
                                            }
                                            OperandType::Flag16 => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_flag16(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandFlag16(i)",
                                                    329
                                                );
                                            }
                                            OperandType::EmbeddedFeedback => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_embedded_feedback(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandEmbeddedFeedback(i)",
                                                    333
                                                );
                                            }
                                            OperandType::ConstantPoolIndex => {
                                                expect_that_4!(
                                                    Ptr::to(&mut m.bytecode_operand_constant_pool_index(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandConstantPoolIndex(i)",
                                                    338
                                                );
                                            }
                                            OperandType::FeedbackSlot => {
                                                expect_that_4!(
                                                    Ptr::to(&mut m.bytecode_operand_feedback_slot(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandFeedbackSlot(i)",
                                                    343
                                                );
                                            }
                                            OperandType::ContextSlot => {
                                                expect_that_4!(
                                                    Ptr::to(&mut m.bytecode_operand_context_slot(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandContextSlot(i)",
                                                    348
                                                );
                                            }
                                            OperandType::CoverageSlot => {
                                                expect_that_4!(
                                                    Ptr::to(&mut m.bytecode_operand_coverage_slot(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandCoverageSlot(i)",
                                                    353
                                                );
                                            }
                                            OperandType::AbortReason => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_abort_reason(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandAbortReason(i)",
                                                    357
                                                );
                                            }
                                            OperandType::NativeContextIndex => {
                                                expect_that_4!(
                                                    Ptr::to(&mut m.bytecode_operand_native_context_index(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandNativeContextIndex(i)",
                                                    362
                                                );
                                            }
                                            OperandType::UImm => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_u_imm(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandUImm(i)",
                                                    366
                                                );
                                            }
                                            OperandType::Imm => {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::object!(
                                                        Matcher<Ptr<Node>>,
                                                        t = m.is_signed_operand(offset, operand_size)
                                                    );
                                                    rt::object!(
                                                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                                        t_2 = make_predicate_formatter_from_matcher(t)
                                                    );
                                                    t_2.call(
                                                        gtest_ar.p(),
                                                        c"m.BytecodeOperandImm(i)".p(),
                                                        Ptr::to(&mut m.bytecode_operand_imm(i)),
                                                    );
                                                }
                                                let _gtest_ar = rt::guard(gtest_ar.p());
                                                if !gtest_ar.to_bool() {
                                                    rt::object!(t = Message::construct());
                                                    rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 370, gtest_ar.failure_message()));
                                                    t_2.assign(t);
                                                }
                                            }
                                            OperandType::RuntimeId => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_runtime_id(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandRuntimeId(i)",
                                                    375
                                                );
                                            }
                                            OperandType::IntrinsicId => {
                                                expect_that_3!(
                                                    Ptr::to(&mut m.bytecode_operand_intrinsic_id(i)),
                                                    m,
                                                    offset,
                                                    operand_size,
                                                    c"m.BytecodeOperandIntrinsicId(i)",
                                                    379
                                                );
                                            }
                                            OperandType::RegList
                                            | OperandType::Reg
                                            | OperandType::RegPair
                                            | OperandType::RegOut
                                            | OperandType::RegOutList
                                            | OperandType::RegOutPair
                                            | OperandType::RegOutTriple
                                            | OperandType::RegInOut => {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::object!(
                                                        Matcher<Ptr<Node>>,
                                                        t = m.is_load_register_operand(offset, operand_size)
                                                    );
                                                    rt::object!(
                                                        PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                                        t_2 = make_predicate_formatter_from_matcher(t)
                                                    );
                                                    t_2.call(
                                                        gtest_ar.p(),
                                                        c"m.LoadRegisterAtOperandIndex(i)".p(),
                                                        Ptr::to(&mut m.load_register_at_operand_index(i)),
                                                    );
                                                }
                                                let _gtest_ar = rt::guard(gtest_ar.p());
                                                if !gtest_ar.to_bool() {
                                                    rt::object!(t = Message::construct());
                                                    rt::object!(t_2 = AssertHelper::construct(TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 390, gtest_ar.failure_message()));
                                                    t_2.assign(t);
                                                }
                                            }
                                            OperandType::None => {
                                                unreachable!();
                                            }
                                        }
                                    }
                                }
                                operand_scale_done = true;
                            }
                        }
                    }
                    bytecode_done = true;
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"BytecodeOperand".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 302)).0), get_type_id_interpreter_assembler_test(), SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 302), SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 302), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterAssemblerTestBytecodeOperandTest>(TestFactoryImpl::<InterpreterAssemblerTestBytecodeOperandTest>::new_interpreter_assembler_test_bytecode_operand_test())).0).release().cast())
    };
}

pub static OPERAND_SCALES: rt::Const<[OperandScale; 3]> =
    rt::Const::new([operand_scale::SINGLE, operand_scale::DOUBLE, operand_scale::QUADRUPLE]);

impl InterpreterAssemblerTestBytecodeOperandTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_ASSEMBLER_TEST_BYTECODE_OPERAND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestBytecodeOperandTestVtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTestBytecodeOperandTest),
    pub delete: unsafe fn(*mut InterpreterAssemblerTestBytecodeOperandTest),
    pub set_up: unsafe fn(*mut InterpreterAssemblerTestBytecodeOperandTest),
    pub tear_down: unsafe fn(*mut InterpreterAssemblerTestBytecodeOperandTest),
    pub test_body: unsafe fn(*mut InterpreterAssemblerTestBytecodeOperandTest),
    pub setup: unsafe fn(*mut InterpreterAssemblerTestBytecodeOperandTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_ASSEMBLER_TEST_BYTECODE_OPERAND_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTestBytecodeOperandTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterAssemblerTestBytecodeOperandTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestGetContextTest {
    pub base: InterpreterAssemblerTest,
}

rt::derives!(InterpreterAssemblerTestGetContextTest, base: InterpreterAssemblerTest);

impl InterpreterAssemblerTestGetContextTest {
    pub unsafe fn test_body(&self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                        401,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"bytecode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(bytecode.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !bytecode_done {
                    {
                        rt::object!(state = InterpreterAssemblerTestState::construct(self.p().cast(), bytecode));
                        rt::object!(m = InterpreterAssemblerForTest::construct(state, bytecode, operand_scale::SINGLE));
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::object!(
                                Matcher<MachineType>,
                                t = <Matcher<MachineType>>::construct_from_value(MachineType::Pointer())
                            );
                            rt::object!(Matcher<Ptr<Node>>, t_5 = is_load_parent_frame_pointer());
                            rt::object!(
                                Matcher<Ptr<Node>>,
                                t_6 = is_int_ptr_constant(
                                    Register::current_context().to_operand().wrapping_mul(SYSTEM_POINTER_SIZE) as isize
                                )
                            );
                            rt::object!(Matcher<Ptr<Node>>, t_4 = m.is_load(t, t_5, t_6));
                            rt::object!(Matcher<Ptr<Node>>, t_3 = is_bitcast_word_to_tagged(t_4));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_2 = make_predicate_formatter_from_matcher(t_3)
                            );
                            t_2.call(gtest_ar.p(), c"m.GetContext()".p(), Ptr::to(&mut m.get_context()));
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                                    409,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    bytecode_done = true;
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_GET_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_get_context_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_GET_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetContext".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 400)).0), get_type_id_interpreter_assembler_test(), SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 400), SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 400), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterAssemblerTestGetContextTest>(TestFactoryImpl::<InterpreterAssemblerTestGetContextTest>::new_interpreter_assembler_test_get_context_test())).0).release().cast())
    };
}

impl InterpreterAssemblerTestGetContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_ASSEMBLER_TEST_GET_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestGetContextTestVtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTestGetContextTest),
    pub delete: unsafe fn(*mut InterpreterAssemblerTestGetContextTest),
    pub set_up: unsafe fn(*mut InterpreterAssemblerTestGetContextTest),
    pub tear_down: unsafe fn(*mut InterpreterAssemblerTestGetContextTest),
    pub test_body: unsafe fn(*mut InterpreterAssemblerTestGetContextTest),
    pub setup: unsafe fn(*mut InterpreterAssemblerTestGetContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_ASSEMBLER_TEST_GET_CONTEXT_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTestGetContextTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterAssemblerTestGetContextTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestLoadObjectFieldTest {
    pub base: InterpreterAssemblerTest,
}

rt::derives!(InterpreterAssemblerTestLoadObjectFieldTest, base: InterpreterAssemblerTest);

impl InterpreterAssemblerTestLoadObjectFieldTest {
    pub unsafe fn test_body(&self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                        414,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"bytecode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(bytecode.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !bytecode_done {
                    {
                        rt::object!(state = InterpreterAssemblerTestState::construct(self.p().cast(), bytecode));
                        rt::object!(m = InterpreterAssemblerForTest::construct(state, bytecode, operand_scale::SINGLE));
                        let object = m.reinterpret_cast::<HeapObject>(m.int_ptr_constant(0xDEADBEEF).to_node_ptr());
                        let offset: i32 = 16;
                        let load_field = m.load_object_field(object, offset);
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::temp!(t, Matcher<MachineType>);
                            let mut t_4 = rt::room!(EqMatcher<TNode<HeapObject>>);
                            t.p().construct_from_value(MachineType::AnyTagged());
                            let a = t.live();
                            rt::object!(
                                Matcher<Ptr<Node>>,
                                t_5 =
                                    <Matcher<Ptr<Node>>>::construct_from_value_void::<EqMatcher<TNode<HeapObject>>>({
                                        t_4 = eq(object);
                                        t_4.p()
                                    })
                            );
                            rt::object!(
                                Matcher<Ptr<Node>>,
                                t_6 = is_int_ptr_constant((offset - HEAP_OBJECT_TAG) as isize)
                            );
                            rt::object!(Matcher<Ptr<Node>>, t_3 = m.is_load_from_object(a, t_5, t_6));
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_2 = make_predicate_formatter_from_matcher(t_3)
                            );
                            t_2.call(gtest_ar.p(), c"load_field".p(), load_field.p());
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                                    424,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    bytecode_done = true;
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_LOAD_OBJECT_FIELD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_load_object_field_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_LOAD_OBJECT_FIELD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"LoadObjectField".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 413)).0), get_type_id_interpreter_assembler_test(), SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 413), SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 413), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterAssemblerTestLoadObjectFieldTest>(TestFactoryImpl::<InterpreterAssemblerTestLoadObjectFieldTest>::new_interpreter_assembler_test_load_object_field_test())).0).release().cast())
    };
}

impl InterpreterAssemblerTestLoadObjectFieldTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_ASSEMBLER_TEST_LOAD_OBJECT_FIELD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestLoadObjectFieldTestVtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTestLoadObjectFieldTest),
    pub delete: unsafe fn(*mut InterpreterAssemblerTestLoadObjectFieldTest),
    pub set_up: unsafe fn(*mut InterpreterAssemblerTestLoadObjectFieldTest),
    pub tear_down: unsafe fn(*mut InterpreterAssemblerTestLoadObjectFieldTest),
    pub test_body: unsafe fn(*mut InterpreterAssemblerTestLoadObjectFieldTest),
    pub setup: unsafe fn(*mut InterpreterAssemblerTestLoadObjectFieldTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_ASSEMBLER_TEST_LOAD_OBJECT_FIELD_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTestLoadObjectFieldTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterAssemblerTestLoadObjectFieldTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestCallRuntime2Test {
    pub base: InterpreterAssemblerTest,
}

rt::derives!(InterpreterAssemblerTestCallRuntime2Test, base: InterpreterAssemblerTest);

impl InterpreterAssemblerTestCallRuntime2Test {
    pub unsafe fn test_body(&self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                        429,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"bytecode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(bytecode.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !bytecode_done {
                    {
                        rt::object!(state = InterpreterAssemblerTestState::construct(self.p().cast(), bytecode));
                        rt::object!(m = InterpreterAssemblerForTest::construct(state, bytecode, operand_scale::SINGLE));
                        let arg1 = m.reinterpret_cast::<Object>(m.int32_constant(2).to_node_ptr());
                        let arg2 = m.reinterpret_cast::<Object>(m.int32_constant(3).to_node_ptr());
                        let context = m.reinterpret_cast::<Object>(m.int32_constant(4).to_node_ptr());
                        let call_runtime = m.call_runtime_with_2_args::<Object>(FunctionId::Add, context, arg1, arg2);
                        let mut gtest_ar = rt::room!(AssertionResult);
                        {
                            rt::temp!(t, Matcher<Ptr<CallDescriptor>>);
                            rt::temp!(t_4, Matcher<Ptr<Node>>);
                            let mut t_5 = rt::room!(EqMatcher<TNode<Object>>);
                            rt::temp!(t_6, Matcher<Ptr<Node>>);
                            let mut t_14 = rt::room!(EqMatcher<TNode<Object>>);
                            rt::temp!(t_7, Matcher<Ptr<Node>>);
                            rt::temp!(t_8, Matcher<Ptr<Node>>);
                            rt::temp!(t_10, Matcher<i32>);
                            rt::temp!(t_9, Matcher<Ptr<Node>>);
                            let mut t_15 = rt::room!(EqMatcher<TNode<Object>>);
                            t.p().construct_from_value_void(N__STATIC.p());
                            let a = t.live();
                            t_4.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
                            let a_2 = t_4.live();
                            t_6.p().construct_from_value_void::<EqMatcher<TNode<Object>>>({
                                t_5 = eq(arg1);
                                t_5.p()
                            });
                            let a_3 = t_6.live();
                            t_7.p().construct_from_value_void::<EqMatcher<TNode<Object>>>({
                                t_14 = eq(arg2);
                                t_14.p()
                            });
                            let a_4 = t_7.live();
                            t_8.p().construct_from_value_void::<AnythingMatcher>(N__STATIC.p());
                            let a_5 = t_8.live();
                            t_10.p().construct_from_value(2);
                            is_int32_constant(t_9.p(), t_10.live());
                            let a_6 = t_9.live();
                            rt::object!(
                                Matcher<Ptr<Node>>,
                                t_11 = <Matcher<Ptr<Node>>>::construct_from_value_void::<EqMatcher<TNode<Object>>>({
                                    t_15 = eq(context);
                                    t_15.p()
                                })
                            );
                            rt::object!(
                                Matcher<Ptr<Node>>,
                                t_12 =
                                    <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
                            );
                            rt::object!(
                                Matcher<Ptr<Node>>,
                                t_13 =
                                    <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(N__STATIC.p())
                            );
                            rt::object!(
                                Matcher<Ptr<Node>>,
                                t_3 = is_call_with_value3_matcher_and_effect_matcher(
                                    a, a_2, a_3, a_4, a_5, a_6, t_11, t_12, t_13
                                )
                            );
                            rt::object!(
                                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                t_2 = make_predicate_formatter_from_matcher(t_3)
                            );
                            t_2.call(gtest_ar.p(), c"call_runtime".p(), call_runtime.p());
                        }
                        let _gtest_ar = rt::guard(gtest_ar.p());
                        if !gtest_ar.to_bool() {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::NonFatalFailure,
                                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                                    439,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                    }
                    bytecode_done = true;
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_call_runtime2_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CallRuntime2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 428)).0), get_type_id_interpreter_assembler_test(), SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 428), SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 428), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterAssemblerTestCallRuntime2Test>(TestFactoryImpl::<InterpreterAssemblerTestCallRuntime2Test>::new_interpreter_assembler_test_call_runtime2_test())).0).release().cast())
    };
}

impl InterpreterAssemblerTestCallRuntime2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestCallRuntime2TestVtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTestCallRuntime2Test),
    pub delete: unsafe fn(*mut InterpreterAssemblerTestCallRuntime2Test),
    pub set_up: unsafe fn(*mut InterpreterAssemblerTestCallRuntime2Test),
    pub tear_down: unsafe fn(*mut InterpreterAssemblerTestCallRuntime2Test),
    pub test_body: unsafe fn(*mut InterpreterAssemblerTestCallRuntime2Test),
    pub setup: unsafe fn(*mut InterpreterAssemblerTestCallRuntime2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME2_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTestCallRuntime2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterAssemblerTestCallRuntime2TestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestCallRuntimeTest {
    pub base: InterpreterAssemblerTest,
}

rt::derives!(InterpreterAssemblerTestCallRuntimeTest, base: InterpreterAssemblerTest);

impl InterpreterAssemblerTestCallRuntimeTest {
    pub unsafe fn test_body(&self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                rt::local!(gtest_trace, ScopedTrace);
                {
                    rt::object!(t = Message::construct());
                    gtest_trace.construct_message(
                        c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                        445,
                        t.shl_i8_array::<9>(Ptr::new(rt::literal(b"bytecode\0")))
                            .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                            .shl_2(bytecode.p()),
                    );
                }
                let _gtest_trace = rt::guard(gtest_trace);
                while !bytecode_done {
                    for result_size in rt::values_in(RESULT_SIZES.p()) {
                        let mut result_size_done = false;
                        while !result_size_done {
                            rt::local!(gtest_trace_2, ScopedTrace);
                            {
                                rt::object!(t = Message::construct());
                                gtest_trace_2.construct_message(
                                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(),
                                    446,
                                    t.shl_i8_array::<12>(Ptr::new(rt::literal(b"result_size\0")))
                                        .shl_i8_array::<4>(Ptr::new(rt::literal(b" = \0")))
                                        .shl(result_size),
                                );
                            }
                            let _gtest_trace_2 = rt::guard(gtest_trace_2);
                            while !result_size_done {
                                if Bytecodes::is_call_runtime(bytecode) {
                                    rt::object!(
                                        state = InterpreterAssemblerTestState::construct(self.p().cast(), bytecode)
                                    );
                                    rt::object!(
                                        m = InterpreterAssemblerForTest::construct(
                                            state,
                                            bytecode,
                                            operand_scale::SINGLE
                                        )
                                    );
                                    let builtin = Builtins::CallableFor(
                                        InternalTestWithIsolate::isolate(self),
                                        Builtins::InterpreterCEntry(result_size),
                                    );
                                    let function_id = m.uint32_constant(0);
                                    let registers = RegListNodePair::new(
                                        m.int_ptr_constant(1),
                                        TNode::from_t_node_int32_t(m.int32_constant(2)),
                                    );
                                    let context = m.reinterpret_cast::<Context>(m.int32_constant(4).to_node_ptr());
                                    rt::local!(function_table, Matcher<Ptr<Node>>);
                                    {
                                        rt::object!(
                                            Matcher<ExternalReference>,
                                            t = <Matcher<ExternalReference>>::construct_from_value(
                                                ExternalReference::runtime_function_table_address_for_unittests(
                                                    InternalTestWithIsolate::isolate(self)
                                                )
                                            )
                                        );
                                        is_external_constant(function_table, t);
                                    }
                                    let _function_table = rt::guard(function_table);
                                    let mut function = rt::room!(Matcher<Ptr<Node>>);
                                    {
                                        let mut t = rt::room!(EqMatcher<TNode<Uint32T>>);
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = <Matcher<Ptr<Node>>>::construct_from_value_void::<
                                                EqMatcher<TNode<Uint32T>>,
                                            >({
                                                t = eq(function_id);
                                                t.p()
                                            })
                                        );
                                        rt::object!(
                                            Matcher<i32>,
                                            t_3 = <Matcher<i32>>::construct_from_value(
                                                size_of::<RuntimeFunction>() as i32
                                            )
                                        );
                                        rt::object!(Matcher<Ptr<Node>>, t_6 = is_int32_constant(t_3));
                                        rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_mul(t_2, t_6));
                                        rt::object!(Matcher<Ptr<Node>>, t_4 = is_change_uint32_to_word(t_5));
                                        is_int_ptr_add(function.p(), function_table, t_4);
                                    }
                                    let _function = rt::guard(function.p());
                                    rt::local!(function_entry, Matcher<Ptr<Node>>);
                                    {
                                        rt::object!(
                                            Matcher<MachineType>,
                                            t = <Matcher<MachineType>>::construct_from_value(MachineType::Pointer())
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_2 = is_int_ptr_constant(offset_of!(RuntimeFunction, entry) as isize)
                                        );
                                        m.is_load(function_entry, t, function.p(), t_2);
                                    }
                                    let _function_entry = rt::guard(function_entry);
                                    let call_runtime = m
                                        .call_runtime_n::<Object>(function_id, context, registers.p(), result_size)
                                        .to_node_ptr();
                                    let mut gtest_ar = rt::room!(AssertionResult);
                                    {
                                        rt::temp!(t, Matcher<Ptr<CallDescriptor>>);
                                        rt::temp!(t_2, Matcher<Ptr<Node>>);
                                        let mut t_3 = rt::room!(EqMatcher<TNode<Word32T>>);
                                        rt::temp!(t_4, Matcher<Ptr<Node>>);
                                        let mut t_5 = rt::room!(EqMatcher<TNode<IntPtrT>>);
                                        rt::temp!(t_6, Matcher<Ptr<Node>>);
                                        let mut t_7 = rt::room!(EqMatcher<TNode<Context>>);
                                        t.p().construct_from_value_void(N__STATIC.p());
                                        let a = t.live();
                                        is_heap_constant(t_2.p(), Handle_2::from_handle(builtin.code()));
                                        let a_2 = t_2.live();
                                        t_4.p().construct_from_value_void::<EqMatcher<TNode<Word32T>>>({
                                            t_3 = eq(registers.reg_count());
                                            t_3.p()
                                        });
                                        let a_3 = t_4.live();
                                        t_6.p().construct_from_value_void::<EqMatcher<TNode<IntPtrT>>>({
                                            t_5 = eq(registers.base_reg_location());
                                            t_5.p()
                                        });
                                        let a_4 = t_6.live();
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_8 = <Matcher<Ptr<Node>>>::construct_from_value_void::<
                                                EqMatcher<TNode<Context>>,
                                            >({
                                                t_7 = eq(context);
                                                t_7.p()
                                            })
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_9 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_10 = <Matcher<Ptr<Node>>>::construct_from_value_void::<AnythingMatcher>(
                                                N__STATIC.p()
                                            )
                                        );
                                        rt::object!(
                                            Matcher<Ptr<Node>>,
                                            t_11 = is_call_with_value3_matcher_and_control_matcher(
                                                a,
                                                a_2,
                                                a_3,
                                                a_4,
                                                function_entry,
                                                t_8,
                                                t_9,
                                                t_10
                                            )
                                        );
                                        rt::object!(
                                            PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                                            t_12 = make_predicate_formatter_from_matcher(t_11)
                                        );
                                        t_12.call(gtest_ar.p(), c"call_runtime".p(), call_runtime.p());
                                    }
                                    let _gtest_ar = rt::guard(gtest_ar.p());
                                    if !gtest_ar.to_bool() {
                                        rt::object!(t = Message::construct());
                                        rt::object!(
                                            t_2 = AssertHelper::construct(
                                                TestPartResultType::NonFatalFailure,
                                                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                    .p(),
                                                476,
                                                gtest_ar.failure_message()
                                            )
                                        );
                                        t_2.assign(t);
                                    }
                                }
                                result_size_done = true;
                            }
                        }
                    }
                    bytecode_done = true;
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_call_runtime_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InterpreterAssemblerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CallRuntime".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 443)).0), get_type_id_interpreter_assembler_test(), SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 443), SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), 443), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInterpreterAssemblerTestCallRuntimeTest>(TestFactoryImpl::<InterpreterAssemblerTestCallRuntimeTest>::new_interpreter_assembler_test_call_runtime_test())).0).release().cast())
    };
}

pub static RESULT_SIZES: rt::Const<[i32; 2]> = rt::Const::new([1, 2]);

impl InterpreterAssemblerTestCallRuntimeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InterpreterAssemblerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InterpreterAssemblerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestCallRuntimeTestVtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTestCallRuntimeTest),
    pub delete: unsafe fn(*mut InterpreterAssemblerTestCallRuntimeTest),
    pub set_up: unsafe fn(*mut InterpreterAssemblerTestCallRuntimeTest),
    pub tear_down: unsafe fn(*mut InterpreterAssemblerTestCallRuntimeTest),
    pub test_body: unsafe fn(*mut InterpreterAssemblerTestCallRuntimeTest),
    pub setup: unsafe fn(*mut InterpreterAssemblerTestCallRuntimeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME_TEST_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTestCallRuntimeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InterpreterAssemblerTestCallRuntimeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
