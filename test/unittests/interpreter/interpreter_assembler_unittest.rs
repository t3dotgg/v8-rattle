// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/interpreter-assembler-unittest.cc, test/unittests/interpreter/interpreter-assembler-unittest.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::kHeapObjectTag;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_01eb, unique_ptr_3e44, unique_ptr_710d, unique_ptr_82c5, unique_ptr_9d99,
};
use crate::lib::string::string;
use crate::src::base::logging::V8_Fatal;
use crate::src::builtins::builtins::Builtins;
use crate::src::codegen::code_stub_assembler::CodeStubAssembler;
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::codegen::interface_descriptors::InterpreterDispatchDescriptor;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, Word32T, WordT};
use crate::src::common::globals::{kBitsPerByte, kSystemPointerSize, kSystemPointerSizeLog2};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerState};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::machine_operator::StoreRepresentation;
use crate::src::compiler::node::Node;
use crate::src::handles::handles::Handle;
use crate::src::interpreter::bytecode_operands::{OperandScale, OperandSize, operand_scale, operand_size, operand_type};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes, bytecode};
use crate::src::interpreter::interpreter_assembler::{InterpreterAssembler, InterpreterAssembler_RegListNodePair};
use crate::src::objects::code::Code;
use crate::src::objects::code_kind::code_kind;
use crate::src::objects::contexts::Context;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Null;
use crate::src::objects::tagged::ReadOnly;
use crate::src::runtime::runtime::{Runtime, Runtime_Function};
use crate::test_::unittests::compiler::node_test_utils::{
    IsBitcastWordToTagged, IsChangeInt32ToIntPtr, IsChangeUint32ToWord, IsExternalConstant, IsHeapConstant,
    IsInt32Constant, IsInt32Mul, IsInt64Constant, IsIntPtrAdd, IsIntPtrConstant, IsLoad, IsLoadFromObject,
    IsLoadParentFramePointer, IsParameter, IsStore, IsWord32Or, IsWord32Shl, IsWord32Xor, IsWord64Xor, IsWordShl,
    compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_17dcd,
    compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_3a4a8,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::MakePredicateFormatterFromMatcher_Matcher_Node_ptr;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_InterpreterAssemblerTest;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher_Matcher_Node_ptr, unused__,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Eq, EqMatcher, Matcher};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;
use rt::offset_of;

impl InterpreterAssemblerTestState {
    pub unsafe fn ctor(this: *mut Self, test: *mut InterpreterAssemblerTest, bytecode: Bytecode) {
        CodeAssemblerState::ctor_CallInterfaceDescriptor_ref(
            this as *mut CodeAssemblerState,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                test as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
            TestWithIsolateAndZone::zone(test as *mut TestWithIsolateAndZone),
            &InterpreterDispatchDescriptor::new().base.base,
            code_kind::BYTECODE_HANDLER,
            Bytecodes::ToString(bytecode),
            builtin::NoBuiltinId,
        );
    }
}

pub static kBytecodes: rt::Const<[Bytecode; 217]> = rt::Const::new([
    bytecode::kWide,
    bytecode::kExtraWide,
    bytecode::kDebugBreakWide,
    bytecode::kDebugBreakExtraWide,
    bytecode::kDebugBreak0,
    bytecode::kDebugBreak1,
    bytecode::kDebugBreak2,
    bytecode::kDebugBreak3,
    bytecode::kDebugBreak4,
    bytecode::kDebugBreak5,
    bytecode::kDebugBreak6,
    bytecode::kLdar,
    bytecode::kLdaZero,
    bytecode::kLdaSmi,
    bytecode::kLdaUndefined,
    bytecode::kLdaNull,
    bytecode::kLdaTheHole,
    bytecode::kLdaTdzHole,
    bytecode::kLdaTrue,
    bytecode::kLdaFalse,
    bytecode::kLdaConstant,
    bytecode::kLdaContextSlotNoCell,
    bytecode::kLdaContextSlot,
    bytecode::kLdaImmutableContextSlot,
    bytecode::kLdaCurrentContextSlotNoCell,
    bytecode::kLdaCurrentContextSlot,
    bytecode::kLdaImmutableCurrentContextSlot,
    bytecode::kStar,
    bytecode::kMov,
    bytecode::kPushContext,
    bytecode::kPopContext,
    bytecode::kTestReferenceEqual,
    bytecode::kTestUndetectable,
    bytecode::kTestNull,
    bytecode::kTestUndefined,
    bytecode::kTestTypeOf,
    bytecode::kLdaGlobal,
    bytecode::kLdaGlobalInsideTypeof,
    bytecode::kStaGlobal,
    bytecode::kStaContextSlotNoCell,
    bytecode::kStaCurrentContextSlotNoCell,
    bytecode::kStaContextSlot,
    bytecode::kStaCurrentContextSlot,
    bytecode::kLdaLookupSlot,
    bytecode::kLdaLookupContextSlotNoCell,
    bytecode::kLdaLookupContextSlot,
    bytecode::kLdaLookupGlobalSlot,
    bytecode::kLdaLookupSlotInsideTypeof,
    bytecode::kLdaLookupContextSlotNoCellInsideTypeof,
    bytecode::kLdaLookupContextSlotInsideTypeof,
    bytecode::kLdaLookupGlobalSlotInsideTypeof,
    bytecode::kStaLookupSlot,
    bytecode::kGetNamedProperty,
    bytecode::kGetNamedPropertyFromSuper,
    bytecode::kGetKeyedProperty,
    bytecode::kGetEnumeratedKeyedProperty,
    bytecode::kGetPrivateField,
    bytecode::kLdaModuleVariable,
    bytecode::kStaModuleVariable,
    bytecode::kSetNamedProperty,
    bytecode::kDefineNamedOwnProperty,
    bytecode::kDefineNamedOwnPropertyInLiteral,
    bytecode::kSetKeyedProperty,
    bytecode::kDefineKeyedOwnProperty,
    bytecode::kStaInArrayLiteral,
    bytecode::kDefineKeyedOwnPropertyInLiteral,
    bytecode::kSetPrototypeProperties,
    bytecode::kSetPrivateField,
    bytecode::kAdd,
    bytecode::kSub,
    bytecode::kMul,
    bytecode::kDiv,
    bytecode::kMod,
    bytecode::kExp,
    bytecode::kBitwiseOr,
    bytecode::kBitwiseXor,
    bytecode::kBitwiseAnd,
    bytecode::kShiftLeft,
    bytecode::kShiftRight,
    bytecode::kShiftRightLogical,
    bytecode::kAdd_StringConstant_Internalize,
    bytecode::kAddSmi,
    bytecode::kSubSmi,
    bytecode::kMulSmi,
    bytecode::kDivSmi,
    bytecode::kModSmi,
    bytecode::kExpSmi,
    bytecode::kBitwiseOrSmi,
    bytecode::kBitwiseXorSmi,
    bytecode::kBitwiseAndSmi,
    bytecode::kShiftLeftSmi,
    bytecode::kShiftRightSmi,
    bytecode::kShiftRightLogicalSmi,
    bytecode::kInc,
    bytecode::kDec,
    bytecode::kNegate,
    bytecode::kBitwiseNot,
    bytecode::kToBooleanLogicalNot,
    bytecode::kLogicalNot,
    bytecode::kTypeOf,
    bytecode::kDeletePropertyStrict,
    bytecode::kDeletePropertySloppy,
    bytecode::kGetSuperConstructor,
    bytecode::kFindNonDefaultConstructorOrConstruct,
    bytecode::kCallAnyReceiver,
    bytecode::kCallProperty,
    bytecode::kCallProperty0,
    bytecode::kCallProperty1,
    bytecode::kCallProperty2,
    bytecode::kCallUndefinedReceiver,
    bytecode::kCallUndefinedReceiver0,
    bytecode::kCallUndefinedReceiver1,
    bytecode::kCallUndefinedReceiver2,
    bytecode::kCallWithSpread,
    bytecode::kCallRuntime,
    bytecode::kCallRuntimeForPair,
    bytecode::kCallJSRuntime,
    bytecode::kInvokeIntrinsic,
    bytecode::kConstruct,
    bytecode::kConstructWithSpread,
    bytecode::kConstructForwardAllArgs,
    bytecode::kTestEqual,
    bytecode::kTestEqualStrict,
    bytecode::kTestLessThan,
    bytecode::kTestGreaterThan,
    bytecode::kTestLessThanOrEqual,
    bytecode::kTestGreaterThanOrEqual,
    bytecode::kTestInstanceOf,
    bytecode::kTestIn,
    bytecode::kToName,
    bytecode::kToNumber,
    bytecode::kToNumeric,
    bytecode::kToObject,
    bytecode::kToString,
    bytecode::kToBoolean,
    bytecode::kCreateRegExpLiteral,
    bytecode::kCreateArrayLiteral,
    bytecode::kCreateArrayFromIterable,
    bytecode::kCreateEmptyArrayLiteral,
    bytecode::kCreateObjectLiteral,
    bytecode::kCreateEmptyObjectLiteral,
    bytecode::kCloneObject,
    bytecode::kGetTemplateObject,
    bytecode::kCreateClosure,
    bytecode::kCreateBlockContext,
    bytecode::kCreateCatchContext,
    bytecode::kCreateFunctionContext,
    bytecode::kCreateFunctionContextWithCells,
    bytecode::kCreateEvalContext,
    bytecode::kCreateWithContext,
    bytecode::kCreateMappedArguments,
    bytecode::kCreateUnmappedArguments,
    bytecode::kCreateRestParameter,
    bytecode::kJumpLoop,
    bytecode::kJump,
    bytecode::kJumpConstant,
    bytecode::kJumpIfNullConstant,
    bytecode::kJumpIfNotNullConstant,
    bytecode::kJumpIfUndefinedConstant,
    bytecode::kJumpIfNotUndefinedConstant,
    bytecode::kJumpIfUndefinedOrNullConstant,
    bytecode::kJumpIfTrueConstant,
    bytecode::kJumpIfFalseConstant,
    bytecode::kJumpIfJSReceiverConstant,
    bytecode::kJumpIfForInDoneConstant,
    bytecode::kJumpIfToBooleanTrueConstant,
    bytecode::kJumpIfToBooleanFalseConstant,
    bytecode::kJumpIfToBooleanTrue,
    bytecode::kJumpIfToBooleanFalse,
    bytecode::kJumpIfTrue,
    bytecode::kJumpIfFalse,
    bytecode::kJumpIfNull,
    bytecode::kJumpIfNotNull,
    bytecode::kJumpIfUndefined,
    bytecode::kJumpIfNotUndefined,
    bytecode::kJumpIfUndefinedOrNull,
    bytecode::kJumpIfJSReceiver,
    bytecode::kJumpIfForInDone,
    bytecode::kSwitchOnSmiNoFeedback,
    bytecode::kForInEnumerate,
    bytecode::kForInPrepare,
    bytecode::kForInNext,
    bytecode::kForInStep,
    bytecode::kForOfNext,
    bytecode::kSetPendingMessage,
    bytecode::kThrow,
    bytecode::kReThrow,
    bytecode::kReturn,
    bytecode::kThrowReferenceErrorIfTdzHole,
    bytecode::kThrowSuperNotCalledIfTdzHole,
    bytecode::kThrowSuperAlreadyCalledIfNotTdzHole,
    bytecode::kThrowIfNotSuperConstructor,
    bytecode::kSwitchOnGeneratorState,
    bytecode::kSuspendGenerator,
    bytecode::kResumeGenerator,
    bytecode::kGetIterator,
    bytecode::kArrayDestructure,
    bytecode::kDebugger,
    bytecode::kIncBlockCounter,
    bytecode::kAbort,
    bytecode::kStar15,
    bytecode::kStar14,
    bytecode::kStar13,
    bytecode::kStar12,
    bytecode::kStar11,
    bytecode::kStar10,
    bytecode::kStar9,
    bytecode::kStar8,
    bytecode::kStar7,
    bytecode::kStar6,
    bytecode::kStar5,
    bytecode::kStar4,
    bytecode::kStar3,
    bytecode::kStar2,
    bytecode::kStar1,
    bytecode::kStar0,
    bytecode::kIllegal,
]);

impl InterpreterAssemblerTest_InterpreterAssemblerForTest {
    pub unsafe fn dtor(this: *mut Self) {
        // Tests don't necessarily read and write accumulator but
        // InterpreterAssembler checks accumulator uses.
        if Bytecodes::ReadsAccumulator(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::GetAccumulator(this as *mut InterpreterAssembler);
        }
        if Bytecodes::WritesAccumulator(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::SetAccumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        if Bytecodes::ClobbersAccumulator(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::ClobberAccumulator(
                this as *mut InterpreterAssembler,
                TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                    this as *mut CodeStubAssembler,
                )),
            );
        }
        if Bytecodes::WritesImplicitRegister(InterpreterAssembler::bytecode(this as *const InterpreterAssembler)) {
            InterpreterAssembler::StoreRegisterForShortStar(
                this as *mut InterpreterAssembler,
                TNode::<Object>::new_T::<ReadOnly<Null>>(CodeStubAssembler::NullConstant(
                    this as *mut CodeStubAssembler,
                )),
                TNode::<WordT>::new_T::<IntPtrT>(CodeAssembler::IntPtrConstant(this as *mut CodeAssembler, 2)),
            );
        }
        InterpreterAssembler::dtor(this as *mut InterpreterAssembler);
    }

    pub unsafe fn IsLoad(
        ret: *mut Matcher<*mut Node, *mut Node>,
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType, MachineType>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        {
            rt::temp!(t_1, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                t_1.p(),
                unused__.p(),
            );
            IsLoad(ret, rep_matcher, base_matcher, index_matcher, t_1.live(), {
                Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                    t_2.p(),
                    unused__.p(),
                );
                t_2.live()
            });
        }
    }

    pub unsafe fn IsLoadFromObject(
        ret: *mut Matcher<*mut Node, *mut Node>,
        this: *mut Self,
        rep_matcher: *const Matcher<MachineType, MachineType>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        {
            rt::temp!(t_1, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                t_1.p(),
                unused__.p(),
            );
            IsLoadFromObject(ret, rep_matcher, base_matcher, index_matcher, t_1.live(), {
                Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                    t_2.p(),
                    unused__.p(),
                );
                t_2.live()
            });
        }
    }

    pub unsafe fn IsStore(
        ret: *mut Matcher<*mut Node, *mut Node>,
        this: *mut Self,
        rep_matcher: *const Matcher<StoreRepresentation, StoreRepresentation>,
        base_matcher: *const Matcher<*mut Node, *mut Node>,
        index_matcher: *const Matcher<*mut Node, *mut Node>,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        {
            rt::temp!(t_1, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                t_1.p(),
                unused__.p(),
            );
            IsStore(ret, rep_matcher, base_matcher, index_matcher, value_matcher, t_1.live(), {
                Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(
                    t_2.p(),
                    unused__.p(),
                );
                t_2.live()
            });
        }
    }

    pub unsafe fn IsWordNot(
        ret: *mut Matcher<*mut Node, *mut Node>,
        this: *mut Self,
        value_matcher: *const Matcher<*mut Node, *mut Node>,
    ) {
        {
            rt::temp!(t_2, Matcher<isize, isize>);
            rt::temp!(t_1, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_4, Matcher_i32);
            rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
            if kSystemPointerSize == 8 {
                IsInt64Constant(t_1.p(), {
                    Matcher::<isize, isize>::ctor_isize(t_2.p(), -1);
                    t_2.live()
                });
                IsWord64Xor(ret, value_matcher, t_1.live());
            } else {
                IsInt32Constant(t_3.p(), {
                    Matcher_i32::ctor(t_4.p(), -1);
                    t_4.live()
                });
                IsWord32Xor(ret, value_matcher, t_3.live());
            }
        }
    }

    pub unsafe fn IsUnsignedByteOperand(ret: *mut Matcher<*mut Node, *mut Node>, this: *mut Self, offset: i32) {
        {
            rt::temp!(t_1, Matcher<MachineType, MachineType>);
            rt::temp!(t_3, Matcher_i32);
            rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_6, Matcher_i32);
            rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
            Matcher::<MachineType, MachineType>::ctor_MachineType(t_1.p(), MachineType::Uint8());
            Self::IsLoad(
                ret,
                this,
                t_1.live(),
                {
                    IsParameter(t_2.p(), {
                        Matcher_i32::ctor(t_3.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    IsIntPtrAdd(
                        t_4.p(),
                        {
                            IsParameter(t_5.p(), {
                                Matcher_i32::ctor(t_6.p(), InterpreterDispatchDescriptor::kBytecodeOffset);
                                t_6.live()
                            });
                            t_5.live()
                        },
                        {
                            IsIntPtrConstant(t_7.p(), offset as isize);
                            t_7.live()
                        },
                    );
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn IsSignedByteOperand(ret: *mut Matcher<*mut Node, *mut Node>, this: *mut Self, offset: i32) {
        {
            rt::temp!(t_1, Matcher<MachineType, MachineType>);
            rt::temp!(t_3, Matcher_i32);
            rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_6, Matcher_i32);
            rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
            Matcher::<MachineType, MachineType>::ctor_MachineType(t_1.p(), MachineType::Int8());
            Self::IsLoad(
                ret,
                this,
                t_1.live(),
                {
                    IsParameter(t_2.p(), {
                        Matcher_i32::ctor(t_3.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                        t_3.live()
                    });
                    t_2.live()
                },
                {
                    IsIntPtrAdd(
                        t_4.p(),
                        {
                            IsParameter(t_5.p(), {
                                Matcher_i32::ctor(t_6.p(), InterpreterDispatchDescriptor::kBytecodeOffset);
                                t_6.live()
                            });
                            t_5.live()
                        },
                        {
                            IsIntPtrConstant(t_7.p(), offset as isize);
                            t_7.live()
                        },
                    );
                    t_4.live()
                },
            );
        }
    }

    pub unsafe fn IsUnsignedShortOperand(ret: *mut Matcher<*mut Node, *mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::TargetSupportsUnalignedAccess() {
            {
                rt::temp!(t_1, Matcher<MachineType, MachineType>);
                rt::temp!(t_3, Matcher_i32);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher_i32);
                rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                Matcher::<MachineType, MachineType>::ctor_MachineType(t_1.p(), MachineType::Uint16());
                Self::IsLoad(
                    ret,
                    this,
                    t_1.live(),
                    {
                        IsParameter(t_2.p(), {
                            Matcher_i32::ctor(t_3.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        IsIntPtrAdd(
                            t_4.p(),
                            {
                                IsParameter(t_5.p(), {
                                    Matcher_i32::ctor(t_6.p(), InterpreterDispatchDescriptor::kBytecodeOffset);
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                IsIntPtrConstant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let kStep: i32 = -1;
            let kMsbOffset: i32 = 1;
            let mut bytes = rt::room!([Matcher<*mut Node, *mut Node>; 2]);
            rt::construct_array(
                &raw mut bytes as *mut Matcher<*mut Node, *mut Node>,
                rt::len(&raw const bytes),
                |e_8| *e_8 = Matcher::<*mut Node, *mut Node>::new(),
            );
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < rt::len(&raw const bytes) as i32 {
                {
                    rt::temp!(t_10, Matcher<MachineType, MachineType>);
                    rt::temp!(t_12, Matcher_i32);
                    rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_15, Matcher_i32);
                    rt::temp!(t_14, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                    Matcher::<*mut Node, *mut Node>::op_assign(
                        (&raw mut bytes as *mut Matcher<*mut Node, *mut Node>).offset(i as isize),
                        {
                            Self::IsLoad(
                                t_9.p(),
                                this,
                                {
                                    Matcher::<MachineType, MachineType>::ctor_MachineType(
                                        t_10.p(),
                                        MachineType::Uint8(),
                                    );
                                    t_10.live()
                                },
                                {
                                    IsParameter(t_11.p(), {
                                        Matcher_i32::ctor(t_12.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                                        t_12.live()
                                    });
                                    t_11.live()
                                },
                                {
                                    IsIntPtrAdd(
                                        t_13.p(),
                                        {
                                            IsParameter(t_14.p(), {
                                                Matcher_i32::ctor(
                                                    t_15.p(),
                                                    InterpreterDispatchDescriptor::kBytecodeOffset,
                                                );
                                                t_15.live()
                                            });
                                            t_14.live()
                                        },
                                        {
                                            IsIntPtrConstant(
                                                t_16.p(),
                                                offset.wrapping_add(kMsbOffset).wrapping_add(kStep.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_16.live()
                                        },
                                    );
                                    t_13.live()
                                },
                            );
                            t_9.live()
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_19, Matcher_i32);
                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                IsWord32Shl(t_17.p(), &raw const bytes[0], {
                    IsInt32Constant(t_18.p(), {
                        Matcher_i32::ctor(t_19.p(), kBitsPerByte);
                        t_19.live()
                    });
                    t_18.live()
                });
                IsWord32Or(ret, t_17.live(), &raw const bytes[1]);
            }
        }
    }

    pub unsafe fn IsSignedShortOperand(ret: *mut Matcher<*mut Node, *mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::TargetSupportsUnalignedAccess() {
            {
                rt::temp!(t_1, Matcher<MachineType, MachineType>);
                rt::temp!(t_3, Matcher_i32);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher_i32);
                rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                Matcher::<MachineType, MachineType>::ctor_MachineType(t_1.p(), MachineType::Int16());
                Self::IsLoad(
                    ret,
                    this,
                    t_1.live(),
                    {
                        IsParameter(t_2.p(), {
                            Matcher_i32::ctor(t_3.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        IsIntPtrAdd(
                            t_4.p(),
                            {
                                IsParameter(t_5.p(), {
                                    Matcher_i32::ctor(t_6.p(), InterpreterDispatchDescriptor::kBytecodeOffset);
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                IsIntPtrConstant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let kStep: i32 = -1;
            let kMsbOffset: i32 = 1;
            let mut bytes = rt::room!([Matcher<*mut Node, *mut Node>; 2]);
            rt::construct_array(
                &raw mut bytes as *mut Matcher<*mut Node, *mut Node>,
                rt::len(&raw const bytes),
                |e_8| *e_8 = Matcher::<*mut Node, *mut Node>::new(),
            );
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < rt::len(&raw const bytes) as i32 {
                {
                    rt::temp!(t_10, Matcher<MachineType, MachineType>);
                    rt::temp!(t_12, Matcher_i32);
                    rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_15, Matcher_i32);
                    rt::temp!(t_14, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                    Matcher::<*mut Node, *mut Node>::op_assign(
                        (&raw mut bytes as *mut Matcher<*mut Node, *mut Node>).offset(i as isize),
                        {
                            Self::IsLoad(
                                t_9.p(),
                                this,
                                {
                                    Matcher::<MachineType, MachineType>::ctor_MachineType(
                                        t_10.p(),
                                        if i == 0 { MachineType::Int8() } else { MachineType::Uint8() },
                                    );
                                    t_10.live()
                                },
                                {
                                    IsParameter(t_11.p(), {
                                        Matcher_i32::ctor(t_12.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                                        t_12.live()
                                    });
                                    t_11.live()
                                },
                                {
                                    IsIntPtrAdd(
                                        t_13.p(),
                                        {
                                            IsParameter(t_14.p(), {
                                                Matcher_i32::ctor(
                                                    t_15.p(),
                                                    InterpreterDispatchDescriptor::kBytecodeOffset,
                                                );
                                                t_15.live()
                                            });
                                            t_14.live()
                                        },
                                        {
                                            IsIntPtrConstant(
                                                t_16.p(),
                                                offset.wrapping_add(kMsbOffset).wrapping_add(kStep.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_16.live()
                                        },
                                    );
                                    t_13.live()
                                },
                            );
                            t_9.live()
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_19, Matcher_i32);
                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                IsWord32Shl(t_17.p(), &raw const bytes[0], {
                    IsInt32Constant(t_18.p(), {
                        Matcher_i32::ctor(t_19.p(), kBitsPerByte);
                        t_19.live()
                    });
                    t_18.live()
                });
                IsWord32Or(ret, t_17.live(), &raw const bytes[1]);
            }
        }
    }

    pub unsafe fn IsUnsignedQuadOperand(ret: *mut Matcher<*mut Node, *mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::TargetSupportsUnalignedAccess() {
            {
                rt::temp!(t_1, Matcher<MachineType, MachineType>);
                rt::temp!(t_3, Matcher_i32);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher_i32);
                rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                Matcher::<MachineType, MachineType>::ctor_MachineType(t_1.p(), MachineType::Uint32());
                Self::IsLoad(
                    ret,
                    this,
                    t_1.live(),
                    {
                        IsParameter(t_2.p(), {
                            Matcher_i32::ctor(t_3.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        IsIntPtrAdd(
                            t_4.p(),
                            {
                                IsParameter(t_5.p(), {
                                    Matcher_i32::ctor(t_6.p(), InterpreterDispatchDescriptor::kBytecodeOffset);
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                IsIntPtrConstant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let kStep: i32 = -1;
            let kMsbOffset: i32 = 3;
            let mut bytes = rt::room!([Matcher<*mut Node, *mut Node>; 4]);
            rt::construct_array(
                &raw mut bytes as *mut Matcher<*mut Node, *mut Node>,
                rt::len(&raw const bytes),
                |e_8| *e_8 = Matcher::<*mut Node, *mut Node>::new(),
            );
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < rt::len(&raw const bytes) as i32 {
                {
                    rt::temp!(t_10, Matcher<MachineType, MachineType>);
                    rt::temp!(t_12, Matcher_i32);
                    rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_15, Matcher_i32);
                    rt::temp!(t_14, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                    Matcher::<*mut Node, *mut Node>::op_assign(
                        (&raw mut bytes as *mut Matcher<*mut Node, *mut Node>).offset(i as isize),
                        {
                            Self::IsLoad(
                                t_9.p(),
                                this,
                                {
                                    Matcher::<MachineType, MachineType>::ctor_MachineType(
                                        t_10.p(),
                                        MachineType::Uint8(),
                                    );
                                    t_10.live()
                                },
                                {
                                    IsParameter(t_11.p(), {
                                        Matcher_i32::ctor(t_12.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                                        t_12.live()
                                    });
                                    t_11.live()
                                },
                                {
                                    IsIntPtrAdd(
                                        t_13.p(),
                                        {
                                            IsParameter(t_14.p(), {
                                                Matcher_i32::ctor(
                                                    t_15.p(),
                                                    InterpreterDispatchDescriptor::kBytecodeOffset,
                                                );
                                                t_15.live()
                                            });
                                            t_14.live()
                                        },
                                        {
                                            IsIntPtrConstant(
                                                t_16.p(),
                                                offset.wrapping_add(kMsbOffset).wrapping_add(kStep.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_16.live()
                                        },
                                    );
                                    t_13.live()
                                },
                            );
                            t_9.live()
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_19, Matcher_i32);
                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher_i32);
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, Matcher_i32);
                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                IsWord32Shl(t_17.p(), &raw const bytes[0], {
                    IsInt32Constant(t_18.p(), {
                        Matcher_i32::ctor(t_19.p(), 3 * kBitsPerByte);
                        t_19.live()
                    });
                    t_18.live()
                });
                IsWord32Or(ret, t_17.live(), {
                    IsWord32Or(
                        t_20.p(),
                        {
                            IsWord32Shl(t_21.p(), &raw const bytes[1], {
                                IsInt32Constant(t_22.p(), {
                                    Matcher_i32::ctor(t_23.p(), 2 * kBitsPerByte);
                                    t_23.live()
                                });
                                t_22.live()
                            });
                            t_21.live()
                        },
                        {
                            IsWord32Or(
                                t_24.p(),
                                {
                                    IsWord32Shl(t_25.p(), &raw const bytes[2], {
                                        IsInt32Constant(t_26.p(), {
                                            Matcher_i32::ctor(t_27.p(), 1 * kBitsPerByte);
                                            t_27.live()
                                        });
                                        t_26.live()
                                    });
                                    t_25.live()
                                },
                                &raw const bytes[3],
                            );
                            t_24.live()
                        },
                    );
                    t_20.live()
                });
            }
        }
    }

    pub unsafe fn IsSignedQuadOperand(ret: *mut Matcher<*mut Node, *mut Node>, this: *mut Self, offset: i32) {
        if InterpreterAssembler::TargetSupportsUnalignedAccess() {
            {
                rt::temp!(t_1, Matcher<MachineType, MachineType>);
                rt::temp!(t_3, Matcher_i32);
                rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_6, Matcher_i32);
                rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                Matcher::<MachineType, MachineType>::ctor_MachineType(t_1.p(), MachineType::Int32());
                Self::IsLoad(
                    ret,
                    this,
                    t_1.live(),
                    {
                        IsParameter(t_2.p(), {
                            Matcher_i32::ctor(t_3.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                            t_3.live()
                        });
                        t_2.live()
                    },
                    {
                        IsIntPtrAdd(
                            t_4.p(),
                            {
                                IsParameter(t_5.p(), {
                                    Matcher_i32::ctor(t_6.p(), InterpreterDispatchDescriptor::kBytecodeOffset);
                                    t_6.live()
                                });
                                t_5.live()
                            },
                            {
                                IsIntPtrConstant(t_7.p(), offset as isize);
                                t_7.live()
                            },
                        );
                        t_4.live()
                    },
                );
            }
        } else {
            let kStep: i32 = -1;
            let kMsbOffset: i32 = 3;
            let mut bytes = rt::room!([Matcher<*mut Node, *mut Node>; 4]);
            rt::construct_array(
                &raw mut bytes as *mut Matcher<*mut Node, *mut Node>,
                rt::len(&raw const bytes),
                |e_8| *e_8 = Matcher::<*mut Node, *mut Node>::new(),
            );
            let _bytes = rt::guard(&raw mut bytes);
            let mut i: i32 = 0;
            while i < rt::len(&raw const bytes) as i32 {
                {
                    rt::temp!(t_10, Matcher<MachineType, MachineType>);
                    rt::temp!(t_12, Matcher_i32);
                    rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_15, Matcher_i32);
                    rt::temp!(t_14, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                    Matcher::<*mut Node, *mut Node>::op_assign(
                        (&raw mut bytes as *mut Matcher<*mut Node, *mut Node>).offset(i as isize),
                        {
                            Self::IsLoad(
                                t_9.p(),
                                this,
                                {
                                    Matcher::<MachineType, MachineType>::ctor_MachineType(
                                        t_10.p(),
                                        if i == 0 { MachineType::Int8() } else { MachineType::Uint8() },
                                    );
                                    t_10.live()
                                },
                                {
                                    IsParameter(t_11.p(), {
                                        Matcher_i32::ctor(t_12.p(), InterpreterDispatchDescriptor::kBytecodeArray);
                                        t_12.live()
                                    });
                                    t_11.live()
                                },
                                {
                                    IsIntPtrAdd(
                                        t_13.p(),
                                        {
                                            IsParameter(t_14.p(), {
                                                Matcher_i32::ctor(
                                                    t_15.p(),
                                                    InterpreterDispatchDescriptor::kBytecodeOffset,
                                                );
                                                t_15.live()
                                            });
                                            t_14.live()
                                        },
                                        {
                                            IsIntPtrConstant(
                                                t_16.p(),
                                                offset.wrapping_add(kMsbOffset).wrapping_add(kStep.wrapping_mul(i))
                                                    as isize,
                                            );
                                            t_16.live()
                                        },
                                    );
                                    t_13.live()
                                },
                            );
                            t_9.live()
                        },
                    );
                }
                i = i.wrapping_add(1);
            }
            {
                rt::temp!(t_19, Matcher_i32);
                rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_23, Matcher_i32);
                rt::temp!(t_22, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_21, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_27, Matcher_i32);
                rt::temp!(t_26, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                IsWord32Shl(t_17.p(), &raw const bytes[0], {
                    IsInt32Constant(t_18.p(), {
                        Matcher_i32::ctor(t_19.p(), 3 * kBitsPerByte);
                        t_19.live()
                    });
                    t_18.live()
                });
                IsWord32Or(ret, t_17.live(), {
                    IsWord32Or(
                        t_20.p(),
                        {
                            IsWord32Shl(t_21.p(), &raw const bytes[1], {
                                IsInt32Constant(t_22.p(), {
                                    Matcher_i32::ctor(t_23.p(), 2 * kBitsPerByte);
                                    t_23.live()
                                });
                                t_22.live()
                            });
                            t_21.live()
                        },
                        {
                            IsWord32Or(
                                t_24.p(),
                                {
                                    IsWord32Shl(t_25.p(), &raw const bytes[2], {
                                        IsInt32Constant(t_26.p(), {
                                            Matcher_i32::ctor(t_27.p(), 1 * kBitsPerByte);
                                            t_27.live()
                                        });
                                        t_26.live()
                                    });
                                    t_25.live()
                                },
                                &raw const bytes[3],
                            );
                            t_24.live()
                        },
                    );
                    t_20.live()
                });
            }
        }
    }

    pub unsafe fn IsSignedOperand(
        ret: *mut Matcher<*mut Node, *mut Node>,
        this: *mut Self,
        offset: i32,
        operand_size: OperandSize,
    ) {
        match operand_size {
            operand_size::kByte => {
                Self::IsSignedByteOperand(ret, this, offset);
                return;
            }
            operand_size::kShort => {
                Self::IsSignedShortOperand(ret, this, offset);
                return;
            }
            operand_size::kQuad => {
                Self::IsSignedQuadOperand(ret, this, offset);
                return;
            }
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        Matcher::<*mut Node, *mut Node>::testing_ctor_mutrtcvoid_mutrtcvoid_void_ptr_925_cb6f8(
            ret,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    pub unsafe fn IsUnsignedOperand(
        ret: *mut Matcher<*mut Node, *mut Node>,
        this: *mut Self,
        offset: i32,
        operand_size: OperandSize,
    ) {
        match operand_size {
            operand_size::kByte => {
                Self::IsUnsignedByteOperand(ret, this, offset);
                return;
            }
            operand_size::kShort => {
                Self::IsUnsignedShortOperand(ret, this, offset);
                return;
            }
            operand_size::kQuad => {
                Self::IsUnsignedQuadOperand(ret, this, offset);
                return;
            }
            operand_size::kNone => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        Matcher::<*mut Node, *mut Node>::testing_ctor_mutrtcvoid_mutrtcvoid_void_ptr_925_cb6f8(
            ret,
            std::ptr::null_mut::<rt::c_void>(),
            std::ptr::null_mut::<rt::c_void>(),
        );
    }

    pub unsafe fn IsLoadRegisterOperand(
        ret: *mut Matcher<*mut Node, *mut Node>,
        this: *mut Self,
        offset: i32,
        operand_size: OperandSize,
    ) {
        let mut reg_operand = rt::room!(Matcher<*mut Node, *mut Node>);
        {
            rt::temp!(t_1, Matcher<*mut Node, *mut Node>);
            Self::IsSignedOperand(t_1.p(), this, offset, operand_size);
            IsChangeInt32ToIntPtr(&raw mut reg_operand, t_1.live());
        }
        let _reg_operand = rt::guard(&raw mut reg_operand);
        {
            rt::temp!(t_3, Matcher<MachineType, MachineType>);
            rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
            rt::temp!(t_2, Matcher<*mut Node, *mut Node>);
            Self::IsLoad(
                t_2.p(),
                this,
                {
                    Matcher::<MachineType, MachineType>::ctor_MachineType(t_3.p(), MachineType::Pointer());
                    t_3.live()
                },
                {
                    IsLoadParentFramePointer(t_4.p());
                    t_4.live()
                },
                {
                    IsWordShl(t_5.p(), &raw const reg_operand, {
                        IsIntPtrConstant(t_6.p(), kSystemPointerSizeLog2 as isize);
                        t_6.live()
                    });
                    t_5.live()
                },
            );
            IsBitcastWordToTagged(ret, t_2.live());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_BytecodeOperand_Test {
    pub base: InterpreterAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_BytecodeOperand_Test_vtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTest_BytecodeOperand_Test),
    pub delete: unsafe fn(*mut InterpreterAssemblerTest_BytecodeOperand_Test),
    pub SetUp: unsafe fn(*mut InterpreterAssemblerTest_BytecodeOperand_Test),
    pub TearDown: unsafe fn(*mut InterpreterAssemblerTest_BytecodeOperand_Test),
    pub TestBody: unsafe fn(*mut InterpreterAssemblerTest_BytecodeOperand_Test),
    pub Setup: unsafe fn(*mut InterpreterAssemblerTest_BytecodeOperand_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterpreterAssemblerTest_BytecodeOperand_Test_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTest_BytecodeOperand_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTest_BytecodeOperand_Test_vtable {
        destroy: InterpreterAssemblerTest_BytecodeOperand_Test::dtor,
        delete: |p0| unsafe {
            InterpreterAssemblerTest_BytecodeOperand_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterpreterAssemblerTest_BytecodeOperand_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterpreterAssemblerTest_BytecodeOperand_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InterpreterAssemblerTest::ctor(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const InterpreterAssemblerTest_BytecodeOperand_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for bytecode in rt::values_in(kBytecodes.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace_305, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_305,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            305,
                            Message::op_shl_Bytecode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"bytecode".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace_305 = rt::guard(gtest_trace_305);
                    while !bytecode_done {
                        for operand_scale in
                            rt::values_in(InterpreterAssemblerTest_BytecodeOperand_Test_TestBody_kOperandScales.p())
                        {
                            let mut operand_scale_done = false;
                            while !operand_scale_done {
                                {
                                    rt::local!(gtest_trace_306, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_306,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            306,
                                            Message::op_shl_OperandScale(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<14>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"operand_scale".as_ptr() as *const [i8; 14],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                &raw const operand_scale,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_306 = rt::guard(gtest_trace_306);
                                    while !operand_scale_done {
                                        {
                                            rt::local!(state, InterpreterAssemblerTestState);
                                            InterpreterAssemblerTestState::ctor(
                                                state,
                                                this as *mut InterpreterAssemblerTest,
                                                bytecode,
                                            );
                                            let _state = rt::guard(state);
                                            rt::local!(m, InterpreterAssemblerTest_InterpreterAssemblerForTest);
                                            InterpreterAssemblerTest_InterpreterAssemblerForTest::ctor(
                                                m,
                                                state,
                                                bytecode,
                                                operand_scale,
                                            );
                                            let _m = rt::guard(m);
                                            let number_of_operands = Bytecodes::NumberOfOperands(bytecode);
                                            for i in 0..number_of_operands {
                                                let offset = Bytecodes::GetOperandOffset(bytecode, i, operand_scale);
                                                let operand_type = Bytecodes::GetOperandType(bytecode, i);
                                                let operand_size =
                                                    Bytecodes::SizeOfOperand(operand_type, operand_scale);
                                                match Bytecodes::GetOperandType(bytecode, i) {
                                                    operand_type::kRegCount => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_3,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_3.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_4.p(), m, offset, operand_size);
                                                                    t_4.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_3.live(), c"m.BytecodeOperandCount(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandCount(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_5, Message);
                                                                rt::temp!(t_7, AssertHelper);
                                                                Message::ctor(t_5.p());
                                                                let a_6 = t_5.live() as *const Message;
                                                                AssertHelper::ctor(t_7.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 321, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_7.live(), a_6);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kFlag8 => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_8,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_8.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_9.p(), m, offset, operand_size);
                                                                    t_9.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_8.live(), c"m.BytecodeOperandFlag8(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandFlag8(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_10, Message);
                                                                rt::temp!(t_12, AssertHelper);
                                                                Message::ctor(t_10.p());
                                                                let a_11 = t_10.live() as *const Message;
                                                                AssertHelper::ctor(t_12.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 325, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_12.live(), a_11);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kFlag16 => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_14, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_13,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_13.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_14.p(), m, offset, operand_size);
                                                                    t_14.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_13.live(), c"m.BytecodeOperandFlag16(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandFlag16(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_15, Message);
                                                                rt::temp!(t_17, AssertHelper);
                                                                Message::ctor(t_15.p());
                                                                let a_16 = t_15.live() as *const Message;
                                                                AssertHelper::ctor(t_17.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 329, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_17.live(), a_16);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kEmbeddedFeedback => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_18,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_18.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_19.p(), m, offset, operand_size);
                                                                    t_19.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_18.live(), c"m.BytecodeOperandEmbeddedFeedback(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandEmbeddedFeedback(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_20, Message);
                                                                rt::temp!(t_22, AssertHelper);
                                                                Message::ctor(t_20.p());
                                                                let a_21 = t_20.live() as *const Message;
                                                                AssertHelper::ctor(t_22.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 333, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_22.live(), a_21);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kConstantPoolIndex => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_25, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(t_24, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_23,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_23.p(),
                                                                {
                                                                    IsChangeUint32ToWord(t_24.p(), {
                                                                        InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_25.p(), m, offset, operand_size);
                                                                        t_25.live()
                                                                    });
                                                                    t_24.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_UintPtrT(&raw mut gtest_ar, t_23.live(), c"m.BytecodeOperandConstantPoolIndex(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandConstantPoolIndex(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_26, Message);
                                                                rt::temp!(t_28, AssertHelper);
                                                                Message::ctor(t_26.p());
                                                                let a_27 = t_26.live() as *const Message;
                                                                AssertHelper::ctor(t_28.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 338, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_28.live(), a_27);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kFeedbackSlot => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_31, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(t_30, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_29,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_29.p(),
                                                                {
                                                                    IsChangeUint32ToWord(t_30.p(), {
                                                                        InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_31.p(), m, offset, operand_size);
                                                                        t_31.live()
                                                                    });
                                                                    t_30.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_UintPtrT(&raw mut gtest_ar, t_29.live(), c"m.BytecodeOperandFeedbackSlot(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandFeedbackSlot(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_32, Message);
                                                                rt::temp!(t_34, AssertHelper);
                                                                Message::ctor(t_32.p());
                                                                let a_33 = t_32.live() as *const Message;
                                                                AssertHelper::ctor(t_34.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 343, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_34.live(), a_33);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kContextSlot => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_37, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(t_36, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_35,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_35.p(),
                                                                {
                                                                    IsChangeUint32ToWord(t_36.p(), {
                                                                        InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_37.p(), m, offset, operand_size);
                                                                        t_37.live()
                                                                    });
                                                                    t_36.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_UintPtrT(&raw mut gtest_ar, t_35.live(), c"m.BytecodeOperandContextSlot(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandContextSlot(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_38, Message);
                                                                rt::temp!(t_40, AssertHelper);
                                                                Message::ctor(t_38.p());
                                                                let a_39 = t_38.live() as *const Message;
                                                                AssertHelper::ctor(t_40.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 348, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_40.live(), a_39);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kCoverageSlot => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_43, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(t_42, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_41,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_41.p(),
                                                                {
                                                                    IsChangeUint32ToWord(t_42.p(), {
                                                                        InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_43.p(), m, offset, operand_size);
                                                                        t_43.live()
                                                                    });
                                                                    t_42.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_UintPtrT(&raw mut gtest_ar, t_41.live(), c"m.BytecodeOperandCoverageSlot(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandCoverageSlot(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_44, Message);
                                                                rt::temp!(t_46, AssertHelper);
                                                                Message::ctor(t_44.p());
                                                                let a_45 = t_44.live() as *const Message;
                                                                AssertHelper::ctor(t_46.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 353, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_46.live(), a_45);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kAbortReason => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_48, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_47,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_47.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_48.p(), m, offset, operand_size);
                                                                    t_48.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_47.live(), c"m.BytecodeOperandAbortReason(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandAbortReason(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_49, Message);
                                                                rt::temp!(t_51, AssertHelper);
                                                                Message::ctor(t_49.p());
                                                                let a_50 = t_49.live() as *const Message;
                                                                AssertHelper::ctor(t_51.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 357, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_51.live(), a_50);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kNativeContextIndex => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_54, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(t_53, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_52,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_52.p(),
                                                                {
                                                                    IsChangeUint32ToWord(t_53.p(), {
                                                                        InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_54.p(), m, offset, operand_size);
                                                                        t_54.live()
                                                                    });
                                                                    t_53.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_UintPtrT(&raw mut gtest_ar, t_52.live(), c"m.BytecodeOperandNativeContextIndex(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandNativeContextIndex(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_55, Message);
                                                                rt::temp!(t_57, AssertHelper);
                                                                Message::ctor(t_55.p());
                                                                let a_56 = t_55.live() as *const Message;
                                                                AssertHelper::ctor(t_57.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 362, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_57.live(), a_56);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kUImm => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_59, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_58,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_58.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_59.p(), m, offset, operand_size);
                                                                    t_59.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_58.live(), c"m.BytecodeOperandUImm(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandUImm(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_60, Message);
                                                                rt::temp!(t_62, AssertHelper);
                                                                Message::ctor(t_60.p());
                                                                let a_61 = t_60.live() as *const Message;
                                                                AssertHelper::ctor(t_62.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 366, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_62.live(), a_61);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kImm => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_64, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_63,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_63.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsSignedOperand(t_64.p(), m, offset, operand_size);
                                                                    t_64.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Int32T(&raw mut gtest_ar, t_63.live(), c"m.BytecodeOperandImm(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandImm(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_65, Message);
                                                                rt::temp!(t_67, AssertHelper);
                                                                Message::ctor(t_65.p());
                                                                let a_66 = t_65.live() as *const Message;
                                                                AssertHelper::ctor(t_67.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 370, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_67.live(), a_66);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kRuntimeId => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_69, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_68,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_68.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_69.p(), m, offset, operand_size);
                                                                    t_69.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_68.live(), c"m.BytecodeOperandRuntimeId(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandRuntimeId(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_70, Message);
                                                                rt::temp!(t_72, AssertHelper);
                                                                Message::ctor(t_70.p());
                                                                let a_71 = t_70.live() as *const Message;
                                                                AssertHelper::ctor(t_72.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 375, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_72.live(), a_71);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kIntrinsicId => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_74, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_73,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_73.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsUnsignedOperand(t_74.p(), m, offset, operand_size);
                                                                    t_74.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Uint32T(&raw mut gtest_ar, t_73.live(), c"m.BytecodeOperandIntrinsicId(i)".as_ptr(), &InterpreterAssembler::BytecodeOperandIntrinsicId(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_75, Message);
                                                                rt::temp!(t_77, AssertHelper);
                                                                Message::ctor(t_75.p());
                                                                let a_76 = t_75.live() as *const Message;
                                                                AssertHelper::ctor(t_77.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 379, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_77.live(), a_76);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kRegList
                                                    | operand_type::kReg
                                                    | operand_type::kRegPair
                                                    | operand_type::kRegOut
                                                    | operand_type::kRegOutList
                                                    | operand_type::kRegOutPair
                                                    | operand_type::kRegOutTriple
                                                    | operand_type::kRegInOut => {
                                                        let mut gtest_ar = rt::room!(AssertionResult);
                                                        {
                                                            rt::temp!(t_79, Matcher<*mut Node, *mut Node>);
                                                            rt::temp!(
                                                                t_78,
                                                                PredicateFormatterFromMatcher_Matcher_Node_ptr
                                                            );
                                                            MakePredicateFormatterFromMatcher_Matcher_Node_ptr(
                                                                t_78.p(),
                                                                {
                                                                    InterpreterAssemblerTest_InterpreterAssemblerForTest::IsLoadRegisterOperand(t_79.p(), m, offset, operand_size);
                                                                    t_79.live()
                                                                },
                                                            );
                                                            PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Object(&raw mut gtest_ar, t_78.live(), c"m.LoadRegisterAtOperandIndex(i)".as_ptr(), &InterpreterAssembler::LoadRegisterAtOperandIndex(m as *mut InterpreterAssembler, i));
                                                        }
                                                        let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
                                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                            {
                                                                rt::temp!(t_80, Message);
                                                                rt::temp!(t_82, AssertHelper);
                                                                Message::ctor(t_80.p());
                                                                let a_81 = t_80.live() as *const Message;
                                                                AssertHelper::ctor(t_82.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 390, AssertionResult::failure_message(&raw const gtest_ar));
                                                                AssertHelper::op_assign(t_82.live(), a_81);
                                                            }
                                                        }
                                                    }
                                                    operand_type::kNone => {
                                                        rt::fatal!(V8_Fatal, c"unreachable code");
                                                    }
                                                    _ => {}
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

pub static InterpreterAssemblerTest_BytecodeOperand_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterpreterAssemblerTest_BytecodeOperand_Test_test_info_() {
    *InterpreterAssemblerTest_BytecodeOperand_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_01eb);
        string::ctor_0(t_1.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BytecodeOperand".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_InterpreterAssemblerTest(),
            SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                302,
            ),
            unique_ptr_01eb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InterpreterAssemblerTest_BytecodeOperand_Test>>(
                    TestFactoryImpl::<InterpreterAssemblerTest_BytecodeOperand_Test>::internal_new_b18d0(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterAssemblerTest_BytecodeOperand_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssemblerTest::dtor(this as *mut InterpreterAssemblerTest); }
}

pub static InterpreterAssemblerTest_BytecodeOperand_Test_TestBody_kOperandScales: rt::Const<[OperandScale; 3]> =
    rt::Const::new([operand_scale::kSingle, operand_scale::kDouble, operand_scale::kQuadruple]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_GetContext_Test {
    pub base: InterpreterAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_GetContext_Test_vtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTest_GetContext_Test),
    pub delete: unsafe fn(*mut InterpreterAssemblerTest_GetContext_Test),
    pub SetUp: unsafe fn(*mut InterpreterAssemblerTest_GetContext_Test),
    pub TearDown: unsafe fn(*mut InterpreterAssemblerTest_GetContext_Test),
    pub TestBody: unsafe fn(*mut InterpreterAssemblerTest_GetContext_Test),
    pub Setup: unsafe fn(*mut InterpreterAssemblerTest_GetContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterpreterAssemblerTest_GetContext_Test_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTest_GetContext_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTest_GetContext_Test_vtable {
        destroy: InterpreterAssemblerTest_GetContext_Test::dtor,
        delete: |p0| unsafe {
            InterpreterAssemblerTest_GetContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterpreterAssemblerTest_GetContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterpreterAssemblerTest_GetContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InterpreterAssemblerTest::ctor(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const InterpreterAssemblerTest_GetContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for bytecode in rt::values_in(kBytecodes.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace_401, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_401,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            401,
                            Message::op_shl_Bytecode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"bytecode".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace_401 = rt::guard(gtest_trace_401);
                    while !bytecode_done {
                        {
                            rt::local!(state, InterpreterAssemblerTestState);
                            InterpreterAssemblerTestState::ctor(state, this as *mut InterpreterAssemblerTest, bytecode);
                            let _state = rt::guard(state);
                            rt::local!(m, InterpreterAssemblerTest_InterpreterAssemblerForTest);
                            InterpreterAssemblerTest_InterpreterAssemblerForTest::ctor(
                                m,
                                state,
                                bytecode,
                                operand_scale::kSingle,
                            );
                            let _m = rt::guard(m);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_5, Matcher<MachineType, MachineType>);
                                    rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_2.p(), {
                                        IsBitcastWordToTagged(t_3.p(), {
                                            InterpreterAssemblerTest_InterpreterAssemblerForTest::IsLoad(
                                                t_4.p(),
                                                m,
                                                {
                                                    Matcher::<MachineType, MachineType>::ctor_MachineType(
                                                        t_5.p(),
                                                        MachineType::Pointer(),
                                                    );
                                                    t_5.live()
                                                },
                                                {
                                                    IsLoadParentFramePointer(t_6.p());
                                                    t_6.live()
                                                },
                                                {
                                                    IsIntPtrConstant(
                                                        t_7.p(),
                                                        Register::current_context()
                                                            .ToOperand()
                                                            .wrapping_mul(kSystemPointerSize)
                                                            as isize,
                                                    );
                                                    t_7.live()
                                                },
                                            );
                                            t_4.live()
                                        });
                                        t_3.live()
                                    });
                                    PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Context(
                                        &raw mut gtest_ar,
                                        t_2.live(),
                                        c"m.GetContext()".as_ptr(),
                                        &InterpreterAssembler::GetContext(m as *mut InterpreterAssembler),
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            409,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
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

pub static InterpreterAssemblerTest_GetContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterpreterAssemblerTest_GetContext_Test_test_info_() {
    *InterpreterAssemblerTest_GetContext_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9d99);
            string::ctor_0(t_1.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetContext".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_InterpreterAssemblerTest(),
                SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                    400,
                ),
                SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                    400,
                ),
                unique_ptr_9d99::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<InterpreterAssemblerTest_GetContext_Test>>(
                        TestFactoryImpl::<InterpreterAssemblerTest_GetContext_Test>::internal_new_6f26b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InterpreterAssemblerTest_GetContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssemblerTest::dtor(this as *mut InterpreterAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_LoadObjectField_Test {
    pub base: InterpreterAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_LoadObjectField_Test_vtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTest_LoadObjectField_Test),
    pub delete: unsafe fn(*mut InterpreterAssemblerTest_LoadObjectField_Test),
    pub SetUp: unsafe fn(*mut InterpreterAssemblerTest_LoadObjectField_Test),
    pub TearDown: unsafe fn(*mut InterpreterAssemblerTest_LoadObjectField_Test),
    pub TestBody: unsafe fn(*mut InterpreterAssemblerTest_LoadObjectField_Test),
    pub Setup: unsafe fn(*mut InterpreterAssemblerTest_LoadObjectField_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterpreterAssemblerTest_LoadObjectField_Test_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTest_LoadObjectField_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTest_LoadObjectField_Test_vtable {
        destroy: InterpreterAssemblerTest_LoadObjectField_Test::dtor,
        delete: |p0| unsafe {
            InterpreterAssemblerTest_LoadObjectField_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterpreterAssemblerTest_LoadObjectField_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterpreterAssemblerTest_LoadObjectField_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InterpreterAssemblerTest::ctor(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const InterpreterAssemblerTest_LoadObjectField_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for bytecode in rt::values_in(kBytecodes.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace_414, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_414,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            414,
                            Message::op_shl_Bytecode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"bytecode".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace_414 = rt::guard(gtest_trace_414);
                    while !bytecode_done {
                        {
                            rt::local!(state, InterpreterAssemblerTestState);
                            InterpreterAssemblerTestState::ctor(state, this as *mut InterpreterAssemblerTest, bytecode);
                            let _state = rt::guard(state);
                            rt::local!(m, InterpreterAssemblerTest_InterpreterAssemblerForTest);
                            InterpreterAssemblerTest_InterpreterAssemblerForTest::ctor(
                                m,
                                state,
                                bytecode,
                                operand_scale::kSingle,
                            );
                            let _m = rt::guard(m);
                            let object = CodeAssembler::ReinterpretCast::<HeapObject>(
                                m as *mut CodeAssembler,
                                CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 0xDEADBEEF).to_Node_ptr(),
                            );
                            let offset: i32 = 16;
                            let load_field =
                                CodeStubAssembler::LoadObjectField(m as *mut CodeStubAssembler, object, offset);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_4, Matcher<MachineType, MachineType>);
                                    let mut t_7 = rt::room!(EqMatcher<TNode<HeapObject>>);
                                    rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_2.p(), {
                                        InterpreterAssemblerTest_InterpreterAssemblerForTest::IsLoadFromObject(
                                            t_3.p(),
                                            m,
                                            {
                                                Matcher::<MachineType, MachineType>::ctor_MachineType(
                                                    t_4.p(),
                                                    MachineType::AnyTagged(),
                                                );
                                                t_4.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_HeapObject_void(
                                                    t_5.p(),
                                                    {
                                                        t_7 = Eq::<TNode<HeapObject>>(object);
                                                        &raw mut t_7
                                                    },
                                                );
                                                t_5.live()
                                            },
                                            {
                                                IsIntPtrConstant(t_6.p(), offset.wrapping_sub(kHeapObjectTag) as isize);
                                                t_6.live()
                                            },
                                        );
                                        t_3.live()
                                    });
                                    PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Object(
                                        &raw mut gtest_ar,
                                        t_2.live(),
                                        c"load_field".as_ptr(),
                                        &raw const load_field,
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            424,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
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

pub static InterpreterAssemblerTest_LoadObjectField_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterpreterAssemblerTest_LoadObjectField_Test_test_info_() {
    *InterpreterAssemblerTest_LoadObjectField_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e44);
        string::ctor_0(t_1.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LoadObjectField".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_InterpreterAssemblerTest(),
            SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                413,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                413,
            ),
            unique_ptr_3e44::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InterpreterAssemblerTest_LoadObjectField_Test>>(
                    TestFactoryImpl::<InterpreterAssemblerTest_LoadObjectField_Test>::internal_new_01b50(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterAssemblerTest_LoadObjectField_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssemblerTest::dtor(this as *mut InterpreterAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_CallRuntime2_Test {
    pub base: InterpreterAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_CallRuntime2_Test_vtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime2_Test),
    pub delete: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime2_Test),
    pub SetUp: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime2_Test),
    pub TearDown: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime2_Test),
    pub TestBody: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime2_Test),
    pub Setup: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterpreterAssemblerTest_CallRuntime2_Test_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTest_CallRuntime2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTest_CallRuntime2_Test_vtable {
        destroy: InterpreterAssemblerTest_CallRuntime2_Test::dtor,
        delete: |p0| unsafe {
            InterpreterAssemblerTest_CallRuntime2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterpreterAssemblerTest_CallRuntime2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterpreterAssemblerTest_CallRuntime2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InterpreterAssemblerTest::ctor(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const InterpreterAssemblerTest_CallRuntime2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for bytecode in rt::values_in(kBytecodes.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace_429, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_429,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            429,
                            Message::op_shl_Bytecode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"bytecode".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace_429 = rt::guard(gtest_trace_429);
                    while !bytecode_done {
                        {
                            rt::local!(state, InterpreterAssemblerTestState);
                            InterpreterAssemblerTestState::ctor(state, this as *mut InterpreterAssemblerTest, bytecode);
                            let _state = rt::guard(state);
                            rt::local!(m, InterpreterAssemblerTest_InterpreterAssemblerForTest);
                            InterpreterAssemblerTest_InterpreterAssemblerForTest::ctor(
                                m,
                                state,
                                bytecode,
                                operand_scale::kSingle,
                            );
                            let _m = rt::guard(m);
                            let arg1 = CodeAssembler::ReinterpretCast::<Object>(
                                m as *mut CodeAssembler,
                                CodeAssembler::Int32Constant(m as *mut CodeAssembler, 2).to_Node_ptr(),
                            );
                            let arg2 = CodeAssembler::ReinterpretCast::<Object>(
                                m as *mut CodeAssembler,
                                CodeAssembler::Int32Constant(m as *mut CodeAssembler, 3).to_Node_ptr(),
                            );
                            let context = CodeAssembler::ReinterpretCast::<Object>(
                                m as *mut CodeAssembler,
                                CodeAssembler::Int32Constant(m as *mut CodeAssembler, 4).to_Node_ptr(),
                            );
                            let call_runtime = CodeAssembler::compiler_CallRuntime_FunctionId_TNode_Object_TNode_Object_TNode_Obje_f2713::<Object>(m as *mut CodeAssembler, Runtime::kAdd, context, arg1, arg2);
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                {
                                    rt::temp!(t_4, Matcher<*const CallDescriptor, *const CallDescriptor>);
                                    rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
                                    let mut t_14 = rt::room!(EqMatcher<TNode<Object>>);
                                    rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                                    let mut t_15 = rt::room!(EqMatcher<TNode<Object>>);
                                    rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_8, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_10, Matcher_i32);
                                    rt::temp!(t_9, Matcher<*mut Node, *mut Node>);
                                    let mut t_16 = rt::room!(EqMatcher<TNode<Object>>);
                                    rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_12, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_3, Matcher<*mut Node, *mut Node>);
                                    rt::temp!(t_2, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_2.p(), {
                                        compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_3a4a8(
                                            t_3.p(),
                                            {
                                                Matcher::<*const CallDescriptor, *const CallDescriptor>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_863a0(t_4.p(), unused__.p());
                                                t_4.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_5.p(), unused__.p());
                                                t_5.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Object_void(
                                                    t_6.p(),
                                                    {
                                                        t_14 = Eq::<TNode<Object>>(arg1);
                                                        &raw mut t_14
                                                    },
                                                );
                                                t_6.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Object_void(
                                                    t_7.p(),
                                                    {
                                                        t_15 = Eq::<TNode<Object>>(arg2);
                                                        &raw mut t_15
                                                    },
                                                );
                                                t_7.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_8.p(), unused__.p());
                                                t_8.live()
                                            },
                                            {
                                                IsInt32Constant(t_9.p(), {
                                                    Matcher_i32::ctor(t_10.p(), 2);
                                                    t_10.live()
                                                });
                                                t_9.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Object_void(
                                                    t_11.p(),
                                                    {
                                                        t_16 = Eq::<TNode<Object>>(context);
                                                        &raw mut t_16
                                                    },
                                                );
                                                t_11.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_12.p(), unused__.p());
                                                t_12.live()
                                            },
                                            {
                                                Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_13.p(), unused__.p());
                                                t_13.live()
                                            },
                                        );
                                        t_3.live()
                                    });
                                    PredicateFormatterFromMatcher_Matcher_Node_ptr::call_TNode_Object(
                                        &raw mut gtest_ar,
                                        t_2.live(),
                                        c"call_runtime".as_ptr(),
                                        &raw const call_runtime,
                                    );
                                }
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_17, Message);
                                        rt::temp!(t_19, AssertHelper);
                                        Message::ctor(t_17.p());
                                        let a_18 = t_17.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_19.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            439,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_19.live(), a_18);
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

pub static InterpreterAssemblerTest_CallRuntime2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterpreterAssemblerTest_CallRuntime2_Test_test_info_() {
    *InterpreterAssemblerTest_CallRuntime2_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82c5);
        string::ctor_0(t_1.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CallRuntime2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_InterpreterAssemblerTest(),
            SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                428,
            ),
            SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                428,
            ),
            unique_ptr_82c5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InterpreterAssemblerTest_CallRuntime2_Test>>(
                    TestFactoryImpl::<InterpreterAssemblerTest_CallRuntime2_Test>::internal_new_35260(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InterpreterAssemblerTest_CallRuntime2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssemblerTest::dtor(this as *mut InterpreterAssemblerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_CallRuntime_Test {
    pub base: InterpreterAssemblerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_CallRuntime_Test_vtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime_Test),
    pub delete: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime_Test),
    pub SetUp: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime_Test),
    pub TearDown: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime_Test),
    pub TestBody: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime_Test),
    pub Setup: unsafe fn(*mut InterpreterAssemblerTest_CallRuntime_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterpreterAssemblerTest_CallRuntime_Test_VTABLE: rt::Const<(
    rt::VTable<InterpreterAssemblerTest_CallRuntime_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InterpreterAssemblerTest_CallRuntime_Test_vtable {
        destroy: InterpreterAssemblerTest_CallRuntime_Test::dtor,
        delete: |p0| unsafe {
            InterpreterAssemblerTest_CallRuntime_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InterpreterAssemblerTest_CallRuntime_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InterpreterAssemblerTest_CallRuntime_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InterpreterAssemblerTest::ctor(this as *mut InterpreterAssemblerTest);
        *(this as *mut *const rt::Table) =
            &raw const InterpreterAssemblerTest_CallRuntime_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        for bytecode in rt::values_in(kBytecodes.p()) {
            let mut bytecode_done = false;
            while !bytecode_done {
                {
                    rt::local!(gtest_trace_445, ScopedTrace);
                    {
                        rt::temp!(t_1, Message);
                        ScopedTrace::ctor_Message(
                            gtest_trace_445,
                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                            445,
                            Message::op_shl_Bytecode(
                                Message::op_shl_i8_array_ref::<4>(
                                    Message::op_shl_i8_array_ref::<9>(
                                        {
                                            Message::ctor(t_1.p());
                                            t_1.live()
                                        },
                                        c"bytecode".as_ptr() as *const [i8; 9],
                                    ),
                                    c" = ".as_ptr() as *const [i8; 4],
                                ),
                                &raw const bytecode,
                            ),
                        );
                    }
                    let _gtest_trace_445 = rt::guard(gtest_trace_445);
                    while !bytecode_done {
                        for result_size in
                            rt::values_in(InterpreterAssemblerTest_CallRuntime_Test_TestBody_kResultSizes.p())
                        {
                            let mut result_size_done = false;
                            while !result_size_done {
                                {
                                    rt::local!(gtest_trace_446, ScopedTrace);
                                    {
                                        rt::temp!(t_2, Message);
                                        ScopedTrace::ctor_Message(
                                            gtest_trace_446,
                                            c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc"
                                                .as_ptr(),
                                            446,
                                            Message::op_shl_i32(
                                                Message::op_shl_i8_array_ref::<4>(
                                                    Message::op_shl_i8_array_ref::<12>(
                                                        {
                                                            Message::ctor(t_2.p());
                                                            t_2.live()
                                                        },
                                                        c"result_size".as_ptr() as *const [i8; 12],
                                                    ),
                                                    c" = ".as_ptr() as *const [i8; 4],
                                                ),
                                                result_size,
                                            ),
                                        );
                                    }
                                    let _gtest_trace_446 = rt::guard(gtest_trace_446);
                                    while !result_size_done {
                                        if Bytecodes::IsCallRuntime(bytecode) {
                                            rt::local!(state, InterpreterAssemblerTestState);
                                            InterpreterAssemblerTestState::ctor(
                                                state,
                                                this as *mut InterpreterAssemblerTest,
                                                bytecode,
                                            );
                                            let _state = rt::guard(state);
                                            rt::local!(m, InterpreterAssemblerTest_InterpreterAssemblerForTest);
                                            InterpreterAssemblerTest_InterpreterAssemblerForTest::ctor(
                                                m,
                                                state,
                                                bytecode,
                                                operand_scale::kSingle,
                                            );
                                            let _m = rt::guard(m);
                                            let builtin = Builtins::CallableFor(
                                                WithInternalIsolateMixin::<
                                                    WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                                >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                                    this as *const WithInternalIsolateMixin<
                                                        WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                                    >,
                                                ),
                                                Builtins::InterpreterCEntry(result_size),
                                            );
                                            let function_id = CodeAssembler::Uint32Constant(m as *mut CodeAssembler, 0);
                                            let registers = InterpreterAssembler_RegListNodePair::new(
                                                CodeAssembler::IntPtrConstant(m as *mut CodeAssembler, 1),
                                                TNode::<Word32T>::new_T::<Int32T>(CodeAssembler::Int32Constant(
                                                    m as *mut CodeAssembler,
                                                    2,
                                                )),
                                            );
                                            let context = CodeAssembler::ReinterpretCast::<Context>(
                                                m as *mut CodeAssembler,
                                                CodeAssembler::Int32Constant(m as *mut CodeAssembler, 4).to_Node_ptr(),
                                            );
                                            rt::local!(function_table, Matcher<*mut Node, *mut Node>);
                                            {
                                                rt::temp!(t_3, Matcher<ExternalReference, ExternalReference>);
                                                Matcher::<ExternalReference, ExternalReference>::ctor_ExternalReference(
                                                    t_3.p(),
                                                    ExternalReference::runtime_function_table_address_for_unittests(
                                                        WithInternalIsolateMixin::<
                                                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                                                        >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                                                            this as *const WithInternalIsolateMixin<
                                                                WithIsolateScopeMixin<
                                                                    WithIsolateMixin_TestWithPlatform,
                                                                >,
                                                            >,
                                                        ),
                                                    ),
                                                );
                                                IsExternalConstant(function_table, t_3.live());
                                            }
                                            let _function_table = rt::guard(function_table);
                                            let mut function = rt::room!(Matcher<*mut Node, *mut Node>);
                                            {
                                                let mut t_9 = rt::room!(EqMatcher<TNode<Uint32T>>);
                                                rt::temp!(t_6, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_8, Matcher_i32);
                                                rt::temp!(t_7, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_5, Matcher<*mut Node, *mut Node>);
                                                rt::temp!(t_4, Matcher<*mut Node, *mut Node>);
                                                IsChangeUint32ToWord(t_4.p(), {
                                                    IsInt32Mul(
                                                        t_5.p(),
                                                        {
                                                            Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Uint32T_void(t_6.p(), {
                                                            t_9 = Eq::<TNode<Uint32T>>(function_id);
                                                            &raw mut t_9
                                                        });
                                                            t_6.live()
                                                        },
                                                        {
                                                            IsInt32Constant(t_7.p(), {
                                                                Matcher_i32::ctor(
                                                                    t_8.p(),
                                                                    size_of::<Runtime_Function>() as i32,
                                                                );
                                                                t_8.live()
                                                            });
                                                            t_7.live()
                                                        },
                                                    );
                                                    t_5.live()
                                                });
                                                IsIntPtrAdd(&raw mut function, function_table, t_4.live());
                                            }
                                            let _function = rt::guard(&raw mut function);
                                            rt::local!(function_entry, Matcher<*mut Node, *mut Node>);
                                            {
                                                rt::temp!(t_10, Matcher<MachineType, MachineType>);
                                                rt::temp!(t_11, Matcher<*mut Node, *mut Node>);
                                                InterpreterAssemblerTest_InterpreterAssemblerForTest::IsLoad(
                                                    function_entry,
                                                    m,
                                                    {
                                                        Matcher::<MachineType, MachineType>::ctor_MachineType(
                                                            t_10.p(),
                                                            MachineType::Pointer(),
                                                        );
                                                        t_10.live()
                                                    },
                                                    &raw const function,
                                                    {
                                                        IsIntPtrConstant(
                                                            t_11.p(),
                                                            offset_of!(Runtime_Function, entry) as isize,
                                                        );
                                                        t_11.live()
                                                    },
                                                );
                                            }
                                            let _function_entry = rt::guard(function_entry);
                                            let call_runtime = InterpreterAssembler::CallRuntimeN::<Object>(
                                                m as *mut InterpreterAssembler,
                                                function_id,
                                                context,
                                                &raw const registers,
                                                result_size,
                                            )
                                            .to_Node_ptr();
                                            {
                                                let mut gtest_ar = rt::room!(AssertionResult);
                                                {
                                                    rt::temp!(
                                                        t_14,
                                                        Matcher<*const CallDescriptor, *const CallDescriptor>
                                                    );
                                                    rt::temp!(t_15, Matcher<*mut Node, *mut Node>);
                                                    let mut t_21 = rt::room!(EqMatcher<TNode<Word32T>>);
                                                    rt::temp!(t_16, Matcher<*mut Node, *mut Node>);
                                                    let mut t_22 = rt::room!(EqMatcher<TNode<IntPtrT>>);
                                                    rt::temp!(t_17, Matcher<*mut Node, *mut Node>);
                                                    let mut t_23 = rt::room!(EqMatcher<TNode<Context>>);
                                                    rt::temp!(t_18, Matcher<*mut Node, *mut Node>);
                                                    rt::temp!(t_19, Matcher<*mut Node, *mut Node>);
                                                    rt::temp!(t_20, Matcher<*mut Node, *mut Node>);
                                                    rt::temp!(t_13, Matcher<*mut Node, *mut Node>);
                                                    rt::temp!(t_12, PredicateFormatterFromMatcher_Matcher_Node_ptr);
                                                    MakePredicateFormatterFromMatcher_Matcher_Node_ptr(t_12.p(), {
                                                        compiler_IsCall_Matcher_const_CallDescriptor_ptr_ref_Matcher_No_17dcd(t_13.p(), {
                                                            Matcher::<*const CallDescriptor, *const CallDescriptor>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_863a0(t_14.p(), unused__.p());
                                                            t_14.live()
                                                        }, {
                                                            IsHeapConstant(t_15.p(), Handle::<HeapObject>::new_T_172::<Code>(builtin.code()));
                                                            t_15.live()
                                                        }, {
                                                            Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Word32T_void(t_16.p(), {
                                                                t_21 = Eq::<TNode<Word32T>>(registers.reg_count());
                                                                &raw mut t_21
                                                            });
                                                            t_16.live()
                                                        }, {
                                                            Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_IntPtrT_void(t_17.p(), {
                                                                t_22 = Eq::<TNode<IntPtrT>>(registers.base_reg_location());
                                                                &raw mut t_22
                                                            });
                                                            t_17.live()
                                                        }, function_entry, {
                                                            Matcher::<*mut Node, *mut Node>::ctor_EqMatcher_TNode_Context_void(t_18.p(), {
                                                                t_23 = Eq::<TNode<Context>>(context);
                                                                &raw mut t_23
                                                            });
                                                            t_18.live()
                                                        }, {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_19.p(), unused__.p());
                                                            t_19.live()
                                                        }, {
                                                            Matcher::<*mut Node, *mut Node>::testing_ctor_AnythingMatcher_ref_void_AnythingMatcher_ref_475_00819(t_20.p(), unused__.p());
                                                            t_20.live()
                                                        });
                                                        t_13.live()
                                                    });
                                                    PredicateFormatterFromMatcher_Matcher_Node_ptr::internal_call_Node_ptr_i8_ptr_Node_ptr_ref_const_1693_55604(&raw mut gtest_ar, t_12.live(), c"call_runtime".as_ptr(), &raw const call_runtime);
                                                }
                                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                    {
                                                        rt::temp!(t_24, Message);
                                                        rt::temp!(t_26, AssertHelper);
                                                        Message::ctor(t_24.p());
                                                        let a_25 = t_24.live() as *const Message;
                                                        AssertHelper::ctor(t_26.p(), TestPartResult::kNonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(), 476, AssertionResult::failure_message(&raw const gtest_ar));
                                                        AssertHelper::op_assign(t_26.live(), a_25);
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

pub static InterpreterAssemblerTest_CallRuntime_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InterpreterAssemblerTest_CallRuntime_Test_test_info_() {
    *InterpreterAssemblerTest_CallRuntime_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_710d);
            string::ctor_0(t_1.p(), c"InterpreterAssemblerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CallRuntime".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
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
                GetTypeId_InterpreterAssemblerTest(),
                SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                    443,
                ),
                SuiteApiResolver::<InterpreterAssemblerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".as_ptr(),
                    443,
                ),
                unique_ptr_710d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<InterpreterAssemblerTest_CallRuntime_Test>>(
                        TestFactoryImpl::<InterpreterAssemblerTest_CallRuntime_Test>::internal_new_3a71c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InterpreterAssemblerTest_CallRuntime_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InterpreterAssemblerTest::dtor(this as *mut InterpreterAssemblerTest); }
}

pub static InterpreterAssemblerTest_CallRuntime_Test_TestBody_kResultSizes: rt::Const<[i32; 2]> =
    rt::Const::new([1, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTestState {
    pub base: CodeAssemblerState,
}

impl rt::Destroy for InterpreterAssemblerTestState {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterAssemblerTestState) { InterpreterAssemblerTestState::dtor(this) }
}

impl InterpreterAssemblerTestState {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CodeAssemblerState::dtor(this as *mut CodeAssemblerState); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_vtable {
    pub destroy: unsafe fn(*mut InterpreterAssemblerTest),
    pub delete: unsafe fn(*mut InterpreterAssemblerTest),
    pub SetUp: unsafe fn(*mut InterpreterAssemblerTest),
    pub TearDown: unsafe fn(*mut InterpreterAssemblerTest),
    pub TestBody: unsafe fn(*mut InterpreterAssemblerTest),
    pub Setup: unsafe fn(*mut InterpreterAssemblerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InterpreterAssemblerTest_VTABLE: rt::Const<(rt::VTable<InterpreterAssemblerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: InterpreterAssemblerTest_vtable {
            destroy: InterpreterAssemblerTest::dtor,
            delete: |p0| unsafe {
                InterpreterAssemblerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl InterpreterAssemblerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const InterpreterAssemblerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InterpreterAssemblerTest_InterpreterAssemblerForTest {
    pub base: InterpreterAssembler,
}

impl rt::Destroy for InterpreterAssemblerTest_InterpreterAssemblerForTest {
    #[inline(always)]
    unsafe fn destroy(this: *mut InterpreterAssemblerTest_InterpreterAssemblerForTest) {
        InterpreterAssemblerTest_InterpreterAssemblerForTest::dtor(this)
    }
}

impl InterpreterAssemblerTest_InterpreterAssemblerForTest {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        state: *mut InterpreterAssemblerTestState,
        bytecode: Bytecode,
        operand_scale: OperandScale,
    ) {
        InterpreterAssembler::ctor(
            this as *mut InterpreterAssembler,
            state as *mut CodeAssemblerState,
            bytecode,
            operand_scale,
        );
    }
}
