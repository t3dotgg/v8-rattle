// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-assembler-unittest.cc, test/unittests/interpreter/interpreter-assembler-unittest.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::HEAP_OBJECT_TAG;
use crate::lib::memory::{
    UniquePtrInterpreterAssemblerTestBytecodeOperandTest, UniquePtrInterpreterAssemblerTestCallRuntime2Test,
    UniquePtrInterpreterAssemblerTestCallRuntimeTest, UniquePtrInterpreterAssemblerTestGetContextTest,
    UniquePtrInterpreterAssemblerTestLoadObjectFieldTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::arraysize_2;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::{
    InterpreterDispatchDescriptor, InterpreterDispatchDescriptorParameterIndices,
};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT, Word32T, WordT};
use crate::src::common::globals::{BITS_PER_BYTE, SYSTEM_POINTER_SIZE, SYSTEM_POINTER_SIZE_LOG2};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandSize, OperandType, operand_scale};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::interpreter::interpreter_assembler::{InterpreterAssembler, RegListNodePair};
use crate::src::objects::code::Code;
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
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_interpreter_assembler_test;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnythingMatcher, MatcherCastImplNodePtrMatcherContext, MatcherCastImplNodePtrMatcherInt32T,
    MatcherCastImplNodePtrMatcherNode, MatcherCastImplNodePtrMatcherObject, MatcherCastImplNodePtrMatcherUint32T,
    MatcherCastImplNodePtrMatcherUintPtrT, PredicateFormatterFromMatcher, __STATIC,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, Matcher, MatcherBaseValuePolicyContextTNodeEqMatcher, MatcherBaseValuePolicyHeapObjectTNodeEqMatcher,
    MatcherBaseValuePolicyIntPtrTTNodeEqMatcher, MatcherBaseValuePolicyObjectTNodeEqMatcher,
    MatcherBaseValuePolicyUint32TTNodeEqMatcher, MatcherBaseValuePolicyWord32T, eq,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestState {
    pub base: CodeAssemblerState,
}

impl InterpreterAssemblerTestState {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CodeAssemblerState::destroy(this as *mut CodeAssemblerState); }
}

impl rt::Destroy for InterpreterAssemblerTestState {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterAssemblerTestState) { InterpreterAssemblerTestState::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest {
    pub base: WithZoneMixinTestWithIsolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerForTest {
    pub base: InterpreterAssembler,
}

impl InterpreterAssemblerForTest {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        state: *mut InterpreterAssemblerTestState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::construct(
            this as *mut InterpreterAssembler,
            state as *mut CodeAssemblerState,
            bytecode,
            operand_scale,
        );
    }
}

impl rt::Destroy for InterpreterAssemblerForTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterAssemblerForTest) { InterpreterAssemblerForTest::destroy(this) }
}

impl InterpreterAssemblerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const INTERPRETER_ASSEMBLER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
        type_info: std::ptr::null(),
        slots: InterpreterAssemblerTestVtable {
            destroy: InterpreterAssemblerTest::destroy,
            delete: |p0| unsafe {
                InterpreterAssemblerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl InterpreterAssemblerTestState {
    pub unsafe fn construct(this: *mut Self, test: *mut InterpreterAssemblerTest, bytecode: Bytecode) {
        CodeAssemblerState::construct(
            this as *mut CodeAssemblerState,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                test as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            WithZoneMixinTestWithIsolate::zone(test as *mut WithZoneMixinTestWithIsolate),
            &InterpreterDispatchDescriptor::new().base.base,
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
    pub unsafe fn destroy(this: *mut Self) {
        // Tests don't necessarily read and write accumulator but
        // InterpreterAssembler checks accumulator uses.
        if Bytecodes::reads_accumulator(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::get_accumulator(this as *mut InterpreterAssembler);
        }
        if Bytecodes::writes_accumulator(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::set_accumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        if Bytecodes::clobbers_accumulator(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::clobber_accumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        if Bytecodes::writes_implicit_register(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::store_register_for_short_star(
                this as *mut InterpreterAssembler,
                TNode::<Object>::from_t_node_null_read_only(CodeStubAssembler::null_constant(
                    this as *mut CodeStubAssembler,
                )),
                TNode::<WordT>::from_t_node_int_ptr_t(CodeAssembler::int_ptr_constant(this as *mut CodeAssembler, 2)),
            );
        }
        InterpreterAssembler::destroy(this as *mut InterpreterAssembler);
    }

    pub unsafe fn is_load(
        ret: *mut Matcher<*mut Node>,
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
    ) {
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                t.p(),
                __STATIC.p(),
            );
            is_load(ret, rep_matcher, base_matcher, index_matcher, t.live(), {
                <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                    t_2.p(),
                    __STATIC.p(),
                );
                t_2.live()
            });
        }
    }

    pub unsafe fn is_load_from_object(
        ret: *mut Matcher<*mut Node>,
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
    ) {
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                t.p(),
                __STATIC.p(),
            );
            is_load_from_object(ret, rep_matcher, base_matcher, index_matcher, t.live(), {
                <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                    t_2.p(),
                    __STATIC.p(),
                );
                t_2.live()
            });
        }
    }

    pub unsafe fn is_store(
        ret: *mut Matcher<*mut Node>,
        this: *mut Self,
        rep_matcher: *const Matcher<StoreRepresentation>,
        base_matcher: *const Matcher<*mut Node>,
        index_matcher: *const Matcher<*mut Node>,
        value_matcher: *const Matcher<*mut Node>,
    ) {
        {
            rt::temp!(t, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                t.p(),
                __STATIC.p(),
            );
            is_store(ret, rep_matcher, base_matcher, index_matcher, value_matcher, t.live(), {
                <Matcher<*mut Node>>::construct_from_m::<*const AnythingMatcher, *const AnythingMatcher, ()>(
                    t_2.p(),
                    __STATIC.p(),
                );
                t_2.live()
            });
        }
    }

    pub unsafe fn is_word_not(ret: *mut Matcher<*mut Node>, this: *mut Self, value_matcher: *const Matcher<*mut Node>) {
        {
            rt::temp!(t, Matcher<isize>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<i32>);
            rt::temp!(t_3, Matcher<*mut Node>);
            if SYSTEM_POINTER_SIZE == 8 {
                is_int64_constant(t_2.p(), {
                    <Matcher<isize>>::construct_from_value(t.p(), -1);
                    t.live()
                });
                is_word64_xor(ret, value_matcher, t_2.live());
            } else {
                is_int32_constant(t_3.p(), {
                    <Matcher<i32>>::construct_from_value(t_4.p(), -1);
                    t_4.live()
                });
                is_word32_xor(ret, value_matcher, t_3.live());
            }
        }
    }

    pub unsafe fn is_unsigned_byte_operand(ret: *mut Matcher<*mut Node>, this: *mut Self, offset: i32) {
        {
            rt::temp!(t, Matcher<MachineType>);
            rt::temp!(t_3, Matcher<i32>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_6, Matcher<i32>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_7, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Uint8());
            Self::is_load(
                ret,
                this,
                t.live(),
                {
                    is_parameter(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(
                            t_3.p(),
                            InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                        );
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    is_int_ptr_add(
                        t_4.p(),
                        {
                            is_parameter(t_5.p(), {
                                <Matcher<i32>>::construct_from_value(
                                    t_6.p(),
                                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                                );
                                t_6.live()
                            });
                            t_5.live()
                        },
                        {
                            is_int_ptr_constant(t_7.p(), offset as isize);
                            t_7.live()
                        },
                    );
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn is_signed_byte_operand(ret: *mut Matcher<*mut Node>, this: *mut Self, offset: i32) {
        {
            rt::temp!(t, Matcher<MachineType>);
            rt::temp!(t_3, Matcher<i32>);
            rt::temp!(t_2, Matcher<*mut Node>);
            rt::temp!(t_6, Matcher<i32>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_7, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Int8());
            Self::is_load(
                ret,
                this,
                t.live(),
                {
                    is_parameter(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(
                            t_3.p(),
                            InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                        );
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    is_int_ptr_add(
                        t_4.p(),
                        {
                            is_parameter(t_5.p(), {
                                <Matcher<i32>>::construct_from_value(
                                    t_6.p(),
                                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                                );
                                t_6.live()
                            });
                            t_5.live()
                        },
                        {
                            is_int_ptr_constant(t_7.p(), offset as isize);
                            t_7.live()
                        },
                    );
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn is_unsigned_short_operand(ret: *mut Matcher<*mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            {
                rt::temp!(t, Matcher<MachineType>);
                rt::temp!(t_3, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Uint16());
                Self::is_load(
                    ret,
                    this,
                    t.live(),
                    {
                        is_parameter(t_2.p(), {
                            <Matcher<i32>>::construct_from_value(
                                t_3.p(),
                                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        is_int_ptr_add(
                            t_4.p(),
                            {
                                is_parameter(t_5.p(), {
                                    <Matcher<i32>>::construct_from_value(
                                        t_6.p(),
                                        InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                                    );
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                is_int_ptr_constant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 1;
            let mut bytes = rt::room!([Matcher<*mut Node>; 2]);
            rt::construct_array(&raw mut bytes as *mut Matcher<*mut Node>, rt::len(&raw const bytes), |e_8| {
                *e_8 = <Matcher<*mut Node>>::new()
            });
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<*mut Node>);
                    rt::temp!(t_6, Matcher<*mut Node>);
                    rt::temp!(t_7, Matcher<*mut Node>);
                    rt::temp!(t_8, Matcher<*mut Node>);
                    <Matcher<*mut Node>>::assign_move(
                        (&raw mut bytes as *mut Matcher<*mut Node>).offset(i as isize),
                        {
                            Self::is_load(
                                t_8.p(),
                                this,
                                {
                                    <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Uint8());
                                    t.live()
                                },
                                {
                                    is_parameter(t_3.p(), {
                                        <Matcher<i32>>::construct_from_value(
                                            t_2.p(),
                                            InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                                        );
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                {
                                    is_int_ptr_add(
                                        t_7.p(),
                                        {
                                            is_parameter(t_5.p(), {
                                                <Matcher<i32>>::construct_from_value(
                                                    t_4.p(),
                                                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset
                                                        as i32,
                                                );
                                                t_4.live()
                                            });
                                            t_5.live()
                                        },
                                        {
                                            is_int_ptr_constant(
                                                t_6.p(),
                                                offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_6.live()
                                        },
                                    );
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                    );
                }
                i += 1;
            }
            {
                rt::temp!(t, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                is_word32_shl(t_3.p(), &raw const bytes[0], {
                    is_int32_constant(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(t.p(), BITS_PER_BYTE);
                        t.live()
                    });
                    t_2.live()
                });
                is_word32_or(ret, t_3.live(), &raw const bytes[1]);
            }
        }
    }

    pub unsafe fn is_signed_short_operand(ret: *mut Matcher<*mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            {
                rt::temp!(t, Matcher<MachineType>);
                rt::temp!(t_3, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Int16());
                Self::is_load(
                    ret,
                    this,
                    t.live(),
                    {
                        is_parameter(t_2.p(), {
                            <Matcher<i32>>::construct_from_value(
                                t_3.p(),
                                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        is_int_ptr_add(
                            t_4.p(),
                            {
                                is_parameter(t_5.p(), {
                                    <Matcher<i32>>::construct_from_value(
                                        t_6.p(),
                                        InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                                    );
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                is_int_ptr_constant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 1;
            let mut bytes = rt::room!([Matcher<*mut Node>; 2]);
            rt::construct_array(&raw mut bytes as *mut Matcher<*mut Node>, rt::len(&raw const bytes), |e_8| {
                *e_8 = <Matcher<*mut Node>>::new()
            });
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<*mut Node>);
                    rt::temp!(t_6, Matcher<*mut Node>);
                    rt::temp!(t_7, Matcher<*mut Node>);
                    rt::temp!(t_8, Matcher<*mut Node>);
                    <Matcher<*mut Node>>::assign_move(
                        (&raw mut bytes as *mut Matcher<*mut Node>).offset(i as isize),
                        {
                            Self::is_load(
                                t_8.p(),
                                this,
                                {
                                    <Matcher<MachineType>>::construct_from_value(
                                        t.p(),
                                        if i == 0 { MachineType::Int8() } else { MachineType::Uint8() },
                                    );
                                    t.live()
                                },
                                {
                                    is_parameter(t_3.p(), {
                                        <Matcher<i32>>::construct_from_value(
                                            t_2.p(),
                                            InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                                        );
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                {
                                    is_int_ptr_add(
                                        t_7.p(),
                                        {
                                            is_parameter(t_5.p(), {
                                                <Matcher<i32>>::construct_from_value(
                                                    t_4.p(),
                                                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset
                                                        as i32,
                                                );
                                                t_4.live()
                                            });
                                            t_5.live()
                                        },
                                        {
                                            is_int_ptr_constant(
                                                t_6.p(),
                                                offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_6.live()
                                        },
                                    );
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                    );
                }
                i += 1;
            }
            {
                rt::temp!(t, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                is_word32_shl(t_3.p(), &raw const bytes[0], {
                    is_int32_constant(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(t.p(), BITS_PER_BYTE);
                        t.live()
                    });
                    t_2.live()
                });
                is_word32_or(ret, t_3.live(), &raw const bytes[1]);
            }
        }
    }

    pub unsafe fn is_unsigned_quad_operand(ret: *mut Matcher<*mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            {
                rt::temp!(t, Matcher<MachineType>);
                rt::temp!(t_3, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Uint32());
                Self::is_load(
                    ret,
                    this,
                    t.live(),
                    {
                        is_parameter(t_2.p(), {
                            <Matcher<i32>>::construct_from_value(
                                t_3.p(),
                                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        is_int_ptr_add(
                            t_4.p(),
                            {
                                is_parameter(t_5.p(), {
                                    <Matcher<i32>>::construct_from_value(
                                        t_6.p(),
                                        InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                                    );
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                is_int_ptr_constant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 3;
            let mut bytes = rt::room!([Matcher<*mut Node>; 4]);
            rt::construct_array(&raw mut bytes as *mut Matcher<*mut Node>, rt::len(&raw const bytes), |e_8| {
                *e_8 = <Matcher<*mut Node>>::new()
            });
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<*mut Node>);
                    rt::temp!(t_6, Matcher<*mut Node>);
                    rt::temp!(t_7, Matcher<*mut Node>);
                    rt::temp!(t_8, Matcher<*mut Node>);
                    <Matcher<*mut Node>>::assign_move(
                        (&raw mut bytes as *mut Matcher<*mut Node>).offset(i as isize),
                        {
                            Self::is_load(
                                t_8.p(),
                                this,
                                {
                                    <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Uint8());
                                    t.live()
                                },
                                {
                                    is_parameter(t_3.p(), {
                                        <Matcher<i32>>::construct_from_value(
                                            t_2.p(),
                                            InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                                        );
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                {
                                    is_int_ptr_add(
                                        t_7.p(),
                                        {
                                            is_parameter(t_5.p(), {
                                                <Matcher<i32>>::construct_from_value(
                                                    t_4.p(),
                                                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset
                                                        as i32,
                                                );
                                                t_4.live()
                                            });
                                            t_5.live()
                                        },
                                        {
                                            is_int_ptr_constant(
                                                t_6.p(),
                                                offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_6.live()
                                        },
                                    );
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                    );
                }
                i += 1;
            }
            {
                rt::temp!(t, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<i32>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<*mut Node>);
                is_word32_shl(t_3.p(), &raw const bytes[0], {
                    is_int32_constant(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(t.p(), 3 * BITS_PER_BYTE);
                        t.live()
                    });
                    t_2.live()
                });
                is_word32_or(ret, t_3.live(), {
                    is_word32_or(
                        t_11.p(),
                        {
                            is_word32_shl(t_6.p(), &raw const bytes[1], {
                                is_int32_constant(t_5.p(), {
                                    <Matcher<i32>>::construct_from_value(t_4.p(), 2 * BITS_PER_BYTE);
                                    t_4.live()
                                });
                                t_5.live()
                            });
                            t_6.live()
                        },
                        {
                            is_word32_or(
                                t_10.p(),
                                {
                                    is_word32_shl(t_9.p(), &raw const bytes[2], {
                                        is_int32_constant(t_8.p(), {
                                            <Matcher<i32>>::construct_from_value(t_7.p(), 1 * BITS_PER_BYTE);
                                            t_7.live()
                                        });
                                        t_8.live()
                                    });
                                    t_9.live()
                                },
                                &raw const bytes[3],
                            );
                            t_10.live()
                        },
                    );
                    t_11.live()
                });
            }
        }
    }

    pub unsafe fn is_signed_quad_operand(ret: *mut Matcher<*mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::target_supports_unaligned_access() {
            {
                rt::temp!(t, Matcher<MachineType>);
                rt::temp!(t_3, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Int32());
                Self::is_load(
                    ret,
                    this,
                    t.live(),
                    {
                        is_parameter(t_2.p(), {
                            <Matcher<i32>>::construct_from_value(
                                t_3.p(),
                                InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                            );
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        is_int_ptr_add(
                            t_4.p(),
                            {
                                is_parameter(t_5.p(), {
                                    <Matcher<i32>>::construct_from_value(
                                        t_6.p(),
                                        InterpreterDispatchDescriptorParameterIndices::BytecodeOffset as i32,
                                    );
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                is_int_ptr_constant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let step: i32 = -1;
            let msb_offset: i32 = 3;
            let mut bytes = rt::room!([Matcher<*mut Node>; 4]);
            rt::construct_array(&raw mut bytes as *mut Matcher<*mut Node>, rt::len(&raw const bytes), |e_8| {
                *e_8 = <Matcher<*mut Node>>::new()
            });
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < arraysize_2!(bytes) {
                {
                    rt::temp!(t, Matcher<MachineType>);
                    rt::temp!(t_2, Matcher<i32>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_4, Matcher<i32>);
                    rt::temp!(t_5, Matcher<*mut Node>);
                    rt::temp!(t_6, Matcher<*mut Node>);
                    rt::temp!(t_7, Matcher<*mut Node>);
                    rt::temp!(t_8, Matcher<*mut Node>);
                    <Matcher<*mut Node>>::assign_move(
                        (&raw mut bytes as *mut Matcher<*mut Node>).offset(i as isize),
                        {
                            Self::is_load(
                                t_8.p(),
                                this,
                                {
                                    <Matcher<MachineType>>::construct_from_value(
                                        t.p(),
                                        if i == 0 { MachineType::Int8() } else { MachineType::Uint8() },
                                    );
                                    t.live()
                                },
                                {
                                    is_parameter(t_3.p(), {
                                        <Matcher<i32>>::construct_from_value(
                                            t_2.p(),
                                            InterpreterDispatchDescriptorParameterIndices::BytecodeArray as i32,
                                        );
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                {
                                    is_int_ptr_add(
                                        t_7.p(),
                                        {
                                            is_parameter(t_5.p(), {
                                                <Matcher<i32>>::construct_from_value(
                                                    t_4.p(),
                                                    InterpreterDispatchDescriptorParameterIndices::BytecodeOffset
                                                        as i32,
                                                );
                                                t_4.live()
                                            });
                                            t_5.live()
                                        },
                                        {
                                            is_int_ptr_constant(
                                                t_6.p(),
                                                offset.wrapping_add(msb_offset).wrapping_add(step.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_6.live()
                                        },
                                    );
                                    t_7.live()
                                },
                            );
                            t_8.live()
                        },
                    );
                }
                i += 1;
            }
            {
                rt::temp!(t, Matcher<i32>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<i32>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<*mut Node>);
                is_word32_shl(t_3.p(), &raw const bytes[0], {
                    is_int32_constant(t_2.p(), {
                        <Matcher<i32>>::construct_from_value(t.p(), 3 * BITS_PER_BYTE);
                        t.live()
                    });
                    t_2.live()
                });
                is_word32_or(ret, t_3.live(), {
                    is_word32_or(
                        t_11.p(),
                        {
                            is_word32_shl(t_6.p(), &raw const bytes[1], {
                                is_int32_constant(t_5.p(), {
                                    <Matcher<i32>>::construct_from_value(t_4.p(), 2 * BITS_PER_BYTE);
                                    t_4.live()
                                });
                                t_5.live()
                            });
                            t_6.live()
                        },
                        {
                            is_word32_or(
                                t_10.p(),
                                {
                                    is_word32_shl(t_9.p(), &raw const bytes[2], {
                                        is_int32_constant(t_8.p(), {
                                            <Matcher<i32>>::construct_from_value(t_7.p(), 1 * BITS_PER_BYTE);
                                            t_7.live()
                                        });
                                        t_8.live()
                                    });
                                    t_9.live()
                                },
                                &raw const bytes[3],
                            );
                            t_10.live()
                        },
                    );
                    t_11.live()
                });
            }
        }
    }

    pub unsafe fn is_signed_operand(
        ret: *mut Matcher<*mut Node>,
        this: *mut Self,
        offset: i32,
        operand_size: OperandSize,
    ) {
        match operand_size {
            OperandSize::Byte => {
                Self::is_signed_byte_operand(ret, this, offset);
            }
            OperandSize::Short => {
                Self::is_signed_short_operand(ret, this, offset);
            }
            OperandSize::Quad => {
                Self::is_signed_quad_operand(ret, this, offset);
            }
            OperandSize::None => {
                unreachable!();
            }
        }
    }

    pub unsafe fn is_unsigned_operand(
        ret: *mut Matcher<*mut Node>,
        this: *mut Self,
        offset: i32,
        operand_size: OperandSize,
    ) {
        match operand_size {
            OperandSize::Byte => {
                Self::is_unsigned_byte_operand(ret, this, offset);
            }
            OperandSize::Short => {
                Self::is_unsigned_short_operand(ret, this, offset);
            }
            OperandSize::Quad => {
                Self::is_unsigned_quad_operand(ret, this, offset);
            }
            OperandSize::None => {
                unreachable!();
            }
        }
    }

    pub unsafe fn is_load_register_operand(
        ret: *mut Matcher<*mut Node>,
        this: *mut Self,
        offset: i32,
        operand_size: OperandSize,
    ) {
        let mut reg_operand = rt::room!(Matcher<*mut Node>);
        {
            rt::temp!(t, Matcher<*mut Node>);
            Self::is_signed_operand(t.p(), this, offset, operand_size);
            is_change_int32_to_int_ptr(&raw mut reg_operand, t.live());
        }
        let _reg_operand = rt::guard(&raw mut reg_operand);
        {
            rt::temp!(t, Matcher<MachineType>);
            rt::temp!(t_3, Matcher<*mut Node>);
            rt::temp!(t_4, Matcher<*mut Node>);
            rt::temp!(t_5, Matcher<*mut Node>);
            rt::temp!(t_2, Matcher<*mut Node>);
            Self::is_load(
                t_2.p(),
                this,
                {
                    <Matcher<MachineType>>::construct_from_value(t.p(), MachineType::Pointer());
                    t.live()
                },
                {
                    is_load_parent_frame_pointer(t_3.p());
                    t_3.live()
                },
                {
                    is_word_shl(t_5.p(), &raw const reg_operand, {
                        is_int_ptr_constant(t_4.p(), SYSTEM_POINTER_SIZE_LOG2 as isize);
                        t_4.live()
                    });
                    t_5.live()
                },
            );
            is_bitcast_word_to_tagged(ret, t_2.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestBytecodeOperandTest {
    pub base: InterpreterAssemblerTest,
}

impl InterpreterAssemblerTestBytecodeOperandTest {
    pub unsafe fn test_body(this: *mut Self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            305,
                            Message::shl_3::<*const Bytecode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"bytecode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !bytecode_done {
                        for operand_scale in rt::values_in(OPERAND_SCALES.p()) {
                            let mut operand_scale_done = false;
                            while !operand_scale_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            306,
                                            Message::shl_3::<*const OperandScale>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<14>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"operand_scale\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                &raw const operand_scale,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !operand_scale_done {
                                        {
                                            rt::object!(
                                                state = InterpreterAssemblerTestState::construct(
                                                    this as *mut InterpreterAssemblerTest,
                                                    bytecode
                                                )
                                            );
                                            rt::object!(
                                                m = InterpreterAssemblerForTest::construct(
                                                    state,
                                                    bytecode,
                                                    operand_scale
                                                )
                                            );
                                            let number_of_operands = Bytecodes::number_of_operands(bytecode);
                                            for i in 0..number_of_operands {
                                                let offset = Bytecodes::get_operand_offset(bytecode, i, operand_scale);
                                                let operand_type = Bytecodes::get_operand_type(bytecode, i);
                                                let operand_size =
                                                    Bytecodes::size_of_operand(operand_type, operand_scale);
                                                match Bytecodes::get_operand_type(bytecode, i) {
                                                    OperandType::RegCount => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Uint32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUint32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandCount(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_count(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 321, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::Flag8 => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Uint32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUint32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandFlag8(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_flag8(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 325, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::Flag16 => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Uint32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUint32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandFlag16(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_flag16(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 329, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::EmbeddedFeedback => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<TNode<Uint32T>, *mut Node, 0, MatcherCastImplNodePtrMatcherUint32T>(&raw mut gtest_ar, t_2.live(), c"m.BytecodeOperandEmbeddedFeedback(i)".as_ptr(), &InterpreterAssembler::bytecode_operand_embedded_feedback(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 333, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::ConstantPoolIndex => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(t_2, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_3,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_3.p(),
                                                                {
                                                                    is_change_uint32_to_word(t_2.p(), {
                                                                        InterpreterAssemblerForTest::is_unsigned_operand(t.p(), m, offset, operand_size);
                                                                        t.live()
                                                                    });
                                                                    t_2.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<TNode<UintPtrT>, *mut Node, 0, MatcherCastImplNodePtrMatcherUintPtrT>(&raw mut gtest_ar, t_3.live(), c"m.BytecodeOperandConstantPoolIndex(i)".as_ptr(), &InterpreterAssembler::bytecode_operand_constant_pool_index(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 338, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::FeedbackSlot => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(t_2, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_3,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_3.p(),
                                                                {
                                                                    is_change_uint32_to_word(t_2.p(), {
                                                                        InterpreterAssemblerForTest::is_unsigned_operand(t.p(), m, offset, operand_size);
                                                                        t.live()
                                                                    });
                                                                    t_2.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<UintPtrT>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUintPtrT,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_3.live(),
                                                                c"m.BytecodeOperandFeedbackSlot(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_feedback_slot(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 343, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::ContextSlot => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(t_2, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_3,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_3.p(),
                                                                {
                                                                    is_change_uint32_to_word(t_2.p(), {
                                                                        InterpreterAssemblerForTest::is_unsigned_operand(t.p(), m, offset, operand_size);
                                                                        t.live()
                                                                    });
                                                                    t_2.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<UintPtrT>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUintPtrT,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_3.live(),
                                                                c"m.BytecodeOperandContextSlot(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_context_slot(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 348, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::CoverageSlot => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(t_2, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_3,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_3.p(),
                                                                {
                                                                    is_change_uint32_to_word(t_2.p(), {
                                                                        InterpreterAssemblerForTest::is_unsigned_operand(t.p(), m, offset, operand_size);
                                                                        t.live()
                                                                    });
                                                                    t_2.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<UintPtrT>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUintPtrT,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_3.live(),
                                                                c"m.BytecodeOperandCoverageSlot(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_coverage_slot(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 353, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::AbortReason => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Uint32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUint32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandAbortReason(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_abort_reason(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 357, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::NativeContextIndex => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(t_2, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_3,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_3.p(),
                                                                {
                                                                    is_change_uint32_to_word(t_2.p(), {
                                                                        InterpreterAssemblerForTest::is_unsigned_operand(t.p(), m, offset, operand_size);
                                                                        t.live()
                                                                    });
                                                                    t_2.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<TNode<UintPtrT>, *mut Node, 0, MatcherCastImplNodePtrMatcherUintPtrT>(&raw mut gtest_ar, t_3.live(), c"m.BytecodeOperandNativeContextIndex(i)".as_ptr(), &InterpreterAssembler::bytecode_operand_native_context_index(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 362, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::UImm => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Uint32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUint32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandUImm(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_u_imm(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 366, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::Imm => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_signed_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Int32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherInt32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandImm(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_imm(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 370, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::RuntimeId => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Uint32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUint32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandRuntimeId(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_runtime_id(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 375, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
                                                    }
                                                    OperandType::IntrinsicId => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_unsigned_operand(
                                                                        t.p(),
                                                                        m,
                                                                        offset,
                                                                        operand_size,
                                                                    );
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Uint32T>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherUint32T,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.BytecodeOperandIntrinsicId(i)".as_ptr(),
                                                                &InterpreterAssembler::bytecode_operand_intrinsic_id(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 379, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
                                                        }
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
                                                            rt::temp!(t, Matcher<*mut Node>);
                                                            rt::temp!(
                                                                t_2,
                                                                PredicateFormatterFromMatcher<Matcher<*mut Node>>
                                                            );
                                                            make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                                t_2.p(),
                                                                {
                                                                    InterpreterAssemblerForTest::is_load_register_operand(t.p(), m, offset, operand_size);
                                                                    t.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                                TNode<Object>,
                                                                *mut Node,
                                                                0,
                                                                MatcherCastImplNodePtrMatcherObject,
                                                            >(
                                                                &raw mut gtest_ar,
                                                                t_2.live(),
                                                                c"m.LoadRegisterAtOperandIndex(i)".as_ptr(),
                                                                &InterpreterAssembler::load_register_at_operand_index(
                                                                    m as *mut InterpreterAssembler,
                                                                    i,
                                                                ),
                                                            );
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t, Message);
                                                                rt::temp!(t_2, AssertHelper);
                                                                Message::construct(t.p());
                                                                let a = t.live() as *const Message;
                                                                AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 390, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::assign(t_2.live(), a);
                                                            }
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
                        }
                        bytecode_done = true;
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterpreterAssemblerTestBytecodeOperandTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"BytecodeOperand".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    302,
                );
                t_2.live()
            },
            get_type_id_interpreter_assembler_test(),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                302,
            ),
            UniquePtrInterpreterAssemblerTestBytecodeOperandTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterpreterAssemblerTestBytecodeOperandTest>>(TestFactoryImplVtable::<InterpreterAssemblerTestBytecodeOperandTest>::new_interpreter_assembler_test_bytecode_operand_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static OPERAND_SCALES: rt::Const<[OperandScale; 3]> =
    rt::Const::new([operand_scale::SINGLE, operand_scale::DOUBLE, operand_scale::QUADRUPLE]);

impl InterpreterAssemblerTestBytecodeOperandTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterAssemblerTest::construct(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const INTERPRETER_ASSEMBLER_TEST_BYTECODE_OPERAND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssemblerTest::destroy(this as *mut InterpreterAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTestBytecodeOperandTestVtable {
        destroy: InterpreterAssemblerTestBytecodeOperandTest::destroy,
        delete: |p0| unsafe {
            InterpreterAssemblerTestBytecodeOperandTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterAssemblerTestBytecodeOperandTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestGetContextTest {
    pub base: InterpreterAssemblerTest,
}

impl InterpreterAssemblerTestGetContextTest {
    pub unsafe fn test_body(this: *mut Self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            401,
                            Message::shl_3::<*const Bytecode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"bytecode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !bytecode_done {
                        {
                            rt::object!(
                                state = InterpreterAssemblerTestState::construct(
                                    this as *mut InterpreterAssemblerTest,
                                    bytecode
                                )
                            );
                            rt::object!(
                                m = InterpreterAssemblerForTest::construct(state, bytecode, operand_scale::SINGLE)
                            );
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<MachineType>);
                                    rt::temp!(t_5, Matcher<*mut Node>);
                                    rt::temp!(t_6, Matcher<*mut Node>);
                                    rt::temp!(t_4, Matcher<*mut Node>);
                                    rt::temp!(t_3, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        is_bitcast_word_to_tagged(t_3.p(), {
                                            InterpreterAssemblerForTest::is_load(
                                                t_4.p(),
                                                m,
                                                {
                                                    <Matcher<MachineType>>::construct_from_value(
                                                        t.p(),
                                                        MachineType::Pointer(),
                                                    );
                                                    t.live()
                                                },
                                                {
                                                    is_load_parent_frame_pointer(t_5.p());
                                                    t_5.live()
                                                },
                                                {
                                                    is_int_ptr_constant(
                                                        t_6.p(),
                                                        Register::current_context()
                                                            .to_operand()
                                                            .wrapping_mul(SYSTEM_POINTER_SIZE)
                                                            as isize,
                                                    );
                                                    t_6.live()
                                                },
                                            );
                                            t_4.live()
                                        });
                                        t_3.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        TNode<Context>,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherContext,
                                    >(
                                        &raw mut gtest_ar,
                                        t_2.live(),
                                        c"m.GetContext()".as_ptr(),
                                        &InterpreterAssembler::get_context(m as *mut InterpreterAssembler),
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct(
                                            t_2.p(),
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            409,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        bytecode_done = true;
                    }
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_GET_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_get_context_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_GET_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterpreterAssemblerTestGetContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    400,
                );
                t_2.live()
            },
            get_type_id_interpreter_assembler_test(),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                400,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                400,
            ),
            UniquePtrInterpreterAssemblerTestGetContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterpreterAssemblerTestGetContextTest>>(TestFactoryImplVtable::<InterpreterAssemblerTestGetContextTest>::new_interpreter_assembler_test_get_context_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterAssemblerTestGetContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterAssemblerTest::construct(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const INTERPRETER_ASSEMBLER_TEST_GET_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssemblerTest::destroy(this as *mut InterpreterAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTestGetContextTestVtable {
        destroy: InterpreterAssemblerTestGetContextTest::destroy,
        delete: |p0| unsafe {
            InterpreterAssemblerTestGetContextTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterAssemblerTestGetContextTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestLoadObjectFieldTest {
    pub base: InterpreterAssemblerTest,
}

impl InterpreterAssemblerTestLoadObjectFieldTest {
    pub unsafe fn test_body(this: *mut Self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            414,
                            Message::shl_3::<*const Bytecode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"bytecode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !bytecode_done {
                        {
                            rt::object!(
                                state = InterpreterAssemblerTestState::construct(
                                    this as *mut InterpreterAssemblerTest,
                                    bytecode
                                )
                            );
                            rt::object!(
                                m = InterpreterAssemblerForTest::construct(state, bytecode, operand_scale::SINGLE)
                            );
                            let object = CodeAssembler::reinterpret_cast::<HeapObject>(
                                m as *mut CodeAssembler,
                                CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 0xDEADBEEF).to_node_ptr(),
                            );
                            let offset: i32 = 16;
                            let load_field =
                                CodeStubAssembler::load_object_field(m as *mut CodeStubAssembler, object, offset);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<MachineType>);
                                    let mut t_4 = rt::room!(EqMatcher<TNode<HeapObject>>);
                                    rt::temp!(t_5, Matcher<*mut Node>);
                                    rt::temp!(t_6, Matcher<*mut Node>);
                                    rt::temp!(t_3, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        InterpreterAssemblerForTest::is_load_from_object(
                                            t_3.p(),
                                            m,
                                            {
                                                <Matcher<MachineType>>::construct_from_value(
                                                    t.p(),
                                                    MachineType::AnyTagged(),
                                                );
                                                t.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *mut EqMatcher<TNode<HeapObject>>,
                                                    EqMatcher<TNode<HeapObject>>,
                                                    MatcherBaseValuePolicyHeapObjectTNodeEqMatcher,
                                                >(t_5.p(), {
                                                    t_4 = eq::<TNode<HeapObject>>(object);
                                                    &raw mut t_4
                                                });
                                                t_5.live()
                                            },
                                            {
                                                is_int_ptr_constant(t_6.p(), (offset - HEAP_OBJECT_TAG) as isize);
                                                t_6.live()
                                            },
                                        );
                                        t_3.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        TNode<Object>,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherObject,
                                    >(
                                        &raw mut gtest_ar, t_2.live(), c"load_field".as_ptr(), &raw const load_field
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct(
                                            t_2.p(),
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            424,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        bytecode_done = true;
                    }
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_LOAD_OBJECT_FIELD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_load_object_field_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_LOAD_OBJECT_FIELD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterpreterAssemblerTestLoadObjectFieldTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"LoadObjectField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    413,
                );
                t_2.live()
            },
            get_type_id_interpreter_assembler_test(),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                413,
            ),
            UniquePtrInterpreterAssemblerTestLoadObjectFieldTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterpreterAssemblerTestLoadObjectFieldTest>>(TestFactoryImplVtable::<InterpreterAssemblerTestLoadObjectFieldTest>::new_interpreter_assembler_test_load_object_field_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterAssemblerTestLoadObjectFieldTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterAssemblerTest::construct(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const INTERPRETER_ASSEMBLER_TEST_LOAD_OBJECT_FIELD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssemblerTest::destroy(this as *mut InterpreterAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTestLoadObjectFieldTestVtable {
        destroy: InterpreterAssemblerTestLoadObjectFieldTest::destroy,
        delete: |p0| unsafe {
            InterpreterAssemblerTestLoadObjectFieldTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterAssemblerTestLoadObjectFieldTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestCallRuntime2Test {
    pub base: InterpreterAssemblerTest,
}

impl InterpreterAssemblerTestCallRuntime2Test {
    pub unsafe fn test_body(this: *mut Self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            429,
                            Message::shl_3::<*const Bytecode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"bytecode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !bytecode_done {
                        {
                            rt::object!(
                                state = InterpreterAssemblerTestState::construct(
                                    this as *mut InterpreterAssemblerTest,
                                    bytecode
                                )
                            );
                            rt::object!(
                                m = InterpreterAssemblerForTest::construct(state, bytecode, operand_scale::SINGLE)
                            );
                            let arg1 = CodeAssembler::reinterpret_cast::<Object>(
                                m as *mut CodeAssembler,
                                CodeAssembler::int32_constant(m as *mut CodeAssembler, 2).to_node_ptr(),
                            );
                            let arg2 = CodeAssembler::reinterpret_cast::<Object>(
                                m as *mut CodeAssembler,
                                CodeAssembler::int32_constant(m as *mut CodeAssembler, 3).to_node_ptr(),
                            );
                            let context = CodeAssembler::reinterpret_cast::<Object>(
                                m as *mut CodeAssembler,
                                CodeAssembler::int32_constant(m as *mut CodeAssembler, 4).to_node_ptr(),
                            );
                            let call_runtime = CodeAssembler::call_runtime_function_id_3::<Object>(
                                m as *mut CodeAssembler,
                                FunctionId::Add,
                                context,
                                arg1,
                                arg2,
                            );
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t, Matcher<*const CallDescriptor>);
                                    rt::temp!(t_4, Matcher<*mut Node>);
                                    let mut t_5 = rt::room!(EqMatcher<TNode<Object>>);
                                    rt::temp!(t_6, Matcher<*mut Node>);
                                    let mut t_14 = rt::room!(EqMatcher<TNode<Object>>);
                                    rt::temp!(t_7, Matcher<*mut Node>);
                                    rt::temp!(t_8, Matcher<*mut Node>);
                                    rt::temp!(t_10, Matcher<i32>);
                                    rt::temp!(t_9, Matcher<*mut Node>);
                                    let mut t_15 = rt::room!(EqMatcher<TNode<Object>>);
                                    rt::temp!(t_11, Matcher<*mut Node>);
                                    rt::temp!(t_12, Matcher<*mut Node>);
                                    rt::temp!(t_13, Matcher<*mut Node>);
                                    rt::temp!(t_3, Matcher<*mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_2.p(), {
                                        is_call_with_value3_matcher_and_effect_matcher(
                                            t_3.p(),
                                            {
                                                <Matcher<*const CallDescriptor>>::construct_from_m(t.p(), __STATIC.p());
                                                t.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *const AnythingMatcher,
                                                    *const AnythingMatcher,
                                                    (),
                                                >(t_4.p(), __STATIC.p());
                                                t_4.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *mut EqMatcher<TNode<Object>>,
                                                    EqMatcher<TNode<Object>>,
                                                    MatcherBaseValuePolicyObjectTNodeEqMatcher,
                                                >(t_6.p(), {
                                                    t_5 = eq::<TNode<Object>>(arg1);
                                                    &raw mut t_5
                                                });
                                                t_6.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *mut EqMatcher<TNode<Object>>,
                                                    EqMatcher<TNode<Object>>,
                                                    MatcherBaseValuePolicyObjectTNodeEqMatcher,
                                                >(t_7.p(), {
                                                    t_14 = eq::<TNode<Object>>(arg2);
                                                    &raw mut t_14
                                                });
                                                t_7.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *const AnythingMatcher,
                                                    *const AnythingMatcher,
                                                    (),
                                                >(t_8.p(), __STATIC.p());
                                                t_8.live()
                                            },
                                            {
                                                is_int32_constant(t_9.p(), {
                                                    <Matcher<i32>>::construct_from_value(t_10.p(), 2);
                                                    t_10.live()
                                                });
                                                t_9.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *mut EqMatcher<TNode<Object>>,
                                                    EqMatcher<TNode<Object>>,
                                                    MatcherBaseValuePolicyObjectTNodeEqMatcher,
                                                >(t_11.p(), {
                                                    t_15 = eq::<TNode<Object>>(context);
                                                    &raw mut t_15
                                                });
                                                t_11.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *const AnythingMatcher,
                                                    *const AnythingMatcher,
                                                    (),
                                                >(
                                                    t_12.p(), __STATIC.p()
                                                );
                                                t_12.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_m::<
                                                    *const AnythingMatcher,
                                                    *const AnythingMatcher,
                                                    (),
                                                >(
                                                    t_13.p(), __STATIC.p()
                                                );
                                                t_13.live()
                                            },
                                        );
                                        t_3.live()
                                    });
                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                        TNode<Object>,
                                        *mut Node,
                                        0,
                                        MatcherCastImplNodePtrMatcherObject,
                                    >(
                                        &raw mut gtest_ar, t_2.live(), c"call_runtime".as_ptr(), &raw const call_runtime
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t, Message);
                                        rt::temp!(t_2, AssertHelper);
                                        Message::construct(t.p());
                                        let a = t.live() as *const Message;
                                        AssertHelper::construct(
                                            t_2.p(),
                                            TestPartResultType::NonFatalFailure,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            439,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::assign(t_2.live(), a);
                                    }
                                }
                            }
                        }
                        bytecode_done = true;
                    }
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_call_runtime2_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterpreterAssemblerTestCallRuntime2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallRuntime2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    428,
                );
                t_2.live()
            },
            get_type_id_interpreter_assembler_test(),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                428,
            ),
            UniquePtrInterpreterAssemblerTestCallRuntime2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterpreterAssemblerTestCallRuntime2Test>>(TestFactoryImplVtable::<InterpreterAssemblerTestCallRuntime2Test>::new_interpreter_assembler_test_call_runtime2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterAssemblerTestCallRuntime2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterAssemblerTest::construct(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssemblerTest::destroy(this as *mut InterpreterAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTestCallRuntime2TestVtable {
        destroy: InterpreterAssemblerTestCallRuntime2Test::destroy,
        delete: |p0| unsafe {
            InterpreterAssemblerTestCallRuntime2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterAssemblerTestCallRuntime2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestCallRuntimeTest {
    pub base: InterpreterAssemblerTest,
}

impl InterpreterAssemblerTestCallRuntimeTest {
    pub unsafe fn test_body(this: *mut Self) {
        for bytecode in rt::values_in(BYTECODES.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace, ScopedTrace);
                    {
                        rt::temp!(t, Message);
                        ScopedTrace::construct_message(
                            gtest_trace,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            445,
                            Message::shl_3::<*const Bytecode>(
                                Message::shl_i8_array::<4>(
                                    Message::shl_i8_array::<9>(
                                        {
                                            Message::construct(t.p());
                                            t.live()
                                        },
                                        rt::literal(b"bytecode\0"),
                                    ),
                                    rt::literal(b" = \0"),
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace = rt::guard(gtest_trace);
                    while !bytecode_done {
                        for result_size in rt::values_in(RESULT_SIZES.p()) {
                            let mut result_size_done = false;
                            while !result_size_done {
                                {
                                    rt::local!(gtest_trace_2, ScopedTrace);
                                    {
                                        rt::temp!(t, Message);
                                        ScopedTrace::construct_message(
                                            gtest_trace_2,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            446,
                                            Message::shl::<i32>(
                                                Message::shl_i8_array::<4>(
                                                    Message::shl_i8_array::<12>(
                                                        {
                                                            Message::construct(t.p());
                                                            t.live()
                                                        },
                                                        rt::literal(b"result_size\0"),
                                                    ),
                                                    rt::literal(b" = \0"),
                                                ),
                                                result_size,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_2 = rt::guard(gtest_trace_2);
                                    while !result_size_done {
                                        if Bytecodes::is_call_runtime(bytecode) {
                                            rt::object!(
                                                state = InterpreterAssemblerTestState::construct(
                                                    this as *mut InterpreterAssemblerTest,
                                                    bytecode
                                                )
                                            );
                                            rt::object!(
                                                m = InterpreterAssemblerForTest::construct(
                                                    state,
                                                    bytecode,
                                                    operand_scale::SINGLE
                                                )
                                            );
                                            let builtin = Builtins::CallableFor(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::isolate(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>), Builtins::InterpreterCEntry(result_size));
                                            let function_id =
                                                CodeAssembler::uint32_constant(m as *mut CodeAssembler, 0);
                                            let registers = RegListNodePair::new(
                                                CodeAssembler::int_ptr_constant(m as *mut CodeAssembler, 1),
                                                TNode::<Word32T>::from_t_node_int32_t(CodeAssembler::int32_constant(
                                                    m as *mut CodeAssembler,
                                                    2,
                                                )),
                                            );
                                            let context = CodeAssembler::reinterpret_cast::<Context>(
                                                m as *mut CodeAssembler,
                                                CodeAssembler::int32_constant(m as *mut CodeAssembler, 4).to_node_ptr(),
                                            );
                                            rt::local!(function_table, Matcher<*mut Node>);
                                            {
                                                rt::temp!(t, Matcher<ExternalReference>);
                                                <Matcher<ExternalReference>>::construct_from_value(t.p(), ExternalReference::runtime_function_table_address_for_unittests(WithInternalIsolateMixin::<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>::isolate(this as *const WithInternalIsolateMixin<WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>>)));
                                                is_external_constant(function_table, t.live());
                                            }
                                            let _function_table = rt::guard(function_table);
                                            let mut function = rt::room!(Matcher<*mut Node>);
                                            {
                                                let mut t = rt::room!(EqMatcher<TNode<Uint32T>>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                rt::temp!(t_3, Matcher<i32>);
                                                rt::temp!(t_6, Matcher<*mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node>);
                                                is_change_uint32_to_word(t_4.p(), {
                                                    is_int32_mul(
                                                        t_5.p(),
                                                        {
                                                            <Matcher<*mut Node>>::construct_from_m::<
                                                                *mut EqMatcher<TNode<Uint32T>>,
                                                                EqMatcher<TNode<Uint32T>>,
                                                                MatcherBaseValuePolicyUint32TTNodeEqMatcher,
                                                            >(
                                                                t_2.p(),
                                                                {
                                                                    t = eq::<TNode<Uint32T>>(function_id);
                                                                    &raw mut t
                                                                },
                                                            );
                                                            t_2.live()
                                                        },
                                                        {
                                                            is_int32_constant(t_6.p(), {
                                                                <Matcher<i32>>::construct_from_value(
                                                                    t_3.p(),
                                                                    size_of::<RuntimeFunction>() as i32,
                                                                );
                                                                t_3.live()
                                                            });
                                                            t_6.live()
                                                        },
                                                    );
                                                    t_5.live()
                                                });
                                                is_int_ptr_add(&raw mut function, function_table, t_4.live());
                                            }
                                            let _function = rt::guard(&raw mut function);
                                            rt::local!(function_entry, Matcher<*mut Node>);
                                            {
                                                rt::temp!(t, Matcher<MachineType>);
                                                rt::temp!(t_2, Matcher<*mut Node>);
                                                InterpreterAssemblerForTest::is_load(
                                                    function_entry,
                                                    m,
                                                    {
                                                        <Matcher<MachineType>>::construct_from_value(
                                                            t.p(),
                                                            MachineType::Pointer(),
                                                        );
                                                        t.live()
                                                    },
                                                    &raw const function,
                                                    {
                                                        is_int_ptr_constant(
                                                            t_2.p(),
                                                            offset_of!(RuntimeFunction, entry) as isize,
                                                        );
                                                        t_2.live()
                                                    },
                                                );
                                            }
                                            let _function_entry = rt::guard(function_entry);
                                            let call_runtime = InterpreterAssembler::call_runtime_n::<Object>(
                                                m as *mut InterpreterAssembler,
                                                function_id,
                                                context,
                                                &raw const registers,
                                                result_size,
                                            )
                                            .to_node_ptr();
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::temp!(t, Matcher<*const CallDescriptor>);
                                                    rt::temp!(t_2, Matcher<*mut Node>);
                                                    let mut t_3 = rt::room!(EqMatcher<TNode<Word32T>>);
                                                    rt::temp!(t_4, Matcher<*mut Node>);
                                                    let mut t_5 = rt::room!(EqMatcher<TNode<IntPtrT>>);
                                                    rt::temp!(t_6, Matcher<*mut Node>);
                                                    let mut t_7 = rt::room!(EqMatcher<TNode<Context>>);
                                                    rt::temp!(t_8, Matcher<*mut Node>);
                                                    rt::temp!(t_9, Matcher<*mut Node>);
                                                    rt::temp!(t_10, Matcher<*mut Node>);
                                                    rt::temp!(t_11, Matcher<*mut Node>);
                                                    rt::temp!(t_12, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                                                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(
                                                        t_12.p(),
                                                        {
                                                            is_call_with_value3_matcher_and_control_matcher(
                                                                t_11.p(),
                                                                {
                                                                    <Matcher<*const CallDescriptor>>::construct_from_m(
                                                                        t.p(),
                                                                        __STATIC.p(),
                                                                    );
                                                                    t.live()
                                                                },
                                                                {
                                                                    is_heap_constant(
                                                                        t_2.p(),
                                                                        Handle::<HeapObject>::from_handle::<Code>(
                                                                            builtin.code(),
                                                                        ),
                                                                    );
                                                                    t_2.live()
                                                                },
                                                                {
                                                                    <Matcher<*mut Node>>::construct_from_m::<
                                                                        *mut EqMatcher<TNode<Word32T>>,
                                                                        EqMatcher<TNode<Word32T>>,
                                                                        MatcherBaseValuePolicyWord32T,
                                                                    >(
                                                                        t_4.p(),
                                                                        {
                                                                            t_3 = eq::<TNode<Word32T>>(
                                                                                registers.reg_count(),
                                                                            );
                                                                            &raw mut t_3
                                                                        },
                                                                    );
                                                                    t_4.live()
                                                                },
                                                                {
                                                                    <Matcher<*mut Node>>::construct_from_m::<
                                                                        *mut EqMatcher<TNode<IntPtrT>>,
                                                                        EqMatcher<TNode<IntPtrT>>,
                                                                        MatcherBaseValuePolicyIntPtrTTNodeEqMatcher,
                                                                    >(
                                                                        t_6.p(),
                                                                        {
                                                                            t_5 = eq::<TNode<IntPtrT>>(
                                                                                registers.base_reg_location(),
                                                                            );
                                                                            &raw mut t_5
                                                                        },
                                                                    );
                                                                    t_6.live()
                                                                },
                                                                function_entry,
                                                                {
                                                                    <Matcher<*mut Node>>::construct_from_m::<
                                                                        *mut EqMatcher<TNode<Context>>,
                                                                        EqMatcher<TNode<Context>>,
                                                                        MatcherBaseValuePolicyContextTNodeEqMatcher,
                                                                    >(
                                                                        t_8.p(),
                                                                        {
                                                                            t_7 = eq::<TNode<Context>>(context);
                                                                            &raw mut t_7
                                                                        },
                                                                    );
                                                                    t_8.live()
                                                                },
                                                                {
                                                                    <Matcher<*mut Node>>::construct_from_m::<
                                                                        *const AnythingMatcher,
                                                                        *const AnythingMatcher,
                                                                        (),
                                                                    >(
                                                                        t_9.p(), __STATIC.p()
                                                                    );
                                                                    t_9.live()
                                                                },
                                                                {
                                                                    <Matcher<*mut Node>>::construct_from_m::<
                                                                        *const AnythingMatcher,
                                                                        *const AnythingMatcher,
                                                                        (),
                                                                    >(
                                                                        t_10.p(), __STATIC.p()
                                                                    );
                                                                    t_10.live()
                                                                },
                                                            );
                                                            t_11.live()
                                                        },
                                                    );
                                                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                                                        *mut Node,
                                                        *mut Node,
                                                        0,
                                                        MatcherCastImplNodePtrMatcherNode,
                                                    >(
                                                        &raw mut gtest_ar,
                                                        t_12.live(),
                                                        c"call_runtime".as_ptr(),
                                                        &raw const call_runtime,
                                                    );
                                                }
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t, Message);
                                                        rt::temp!(t_2, AssertHelper);
                                                        Message::construct(t.p());
                                                        let a = t.live() as *const Message;
                                                        AssertHelper::construct(t_2.p(), TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 476, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::assign(t_2.live(), a);
                                                    }
                                                }
                                            }
                                        }
                                        result_size_done = true;
                                    }
                                }
                            }
                        }
                        bytecode_done = true;
                    }
                }
            }
        }
    }
}

pub static INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_interpreter_assembler_test_call_runtime_test_test_info() {
    *INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInterpreterAssemblerTestCallRuntimeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CallRuntime".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    443,
                );
                t_2.live()
            },
            get_type_id_interpreter_assembler_test(),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                443,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                443,
            ),
            UniquePtrInterpreterAssemblerTestCallRuntimeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InterpreterAssemblerTestCallRuntimeTest>>(TestFactoryImplVtable::<InterpreterAssemblerTestCallRuntimeTest>::new_interpreter_assembler_test_call_runtime_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static RESULT_SIZES: rt::Const<[i32; 2]> = rt::Const::new([1, 2]);

impl InterpreterAssemblerTestCallRuntimeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InterpreterAssemblerTest::construct(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const INTERPRETER_ASSEMBLER_TEST_CALL_RUNTIME_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InterpreterAssemblerTest::destroy(this as *mut InterpreterAssemblerTest); }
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
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTestCallRuntimeTestVtable {
        destroy: InterpreterAssemblerTestCallRuntimeTest::destroy,
        delete: |p0| unsafe {
            InterpreterAssemblerTestCallRuntimeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InterpreterAssemblerTestCallRuntimeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
