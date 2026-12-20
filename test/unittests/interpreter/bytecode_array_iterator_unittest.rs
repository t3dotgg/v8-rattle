// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-iterator-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_2856};
use crate::lib::string::string;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::common::globals::{kFeedbackIsEmbedded, typeof_mode};
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::parsing::token::Token;
use crate::src::runtime::runtime::Runtime;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BytecodeArrayIteratorTest;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTest {
    pub base: TestWithIsolateAndZone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub delete: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub SetUp: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub TearDown: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub TestBody: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub Setup: unsafe fn(*mut BytecodeArrayIteratorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayIteratorTest_VTABLE: rt::Const<(rt::VTable<BytecodeArrayIteratorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeArrayIteratorTest_vtable {
            destroy: BytecodeArrayIteratorTest::dtor,
            delete: |p0| unsafe {
                BytecodeArrayIteratorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeArrayIteratorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const BytecodeArrayIteratorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTest_IteratesBytecodeArray_Test {
    pub base: BytecodeArrayIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayIteratorTest_IteratesBytecodeArray_Test),
    pub delete: unsafe fn(*mut BytecodeArrayIteratorTest_IteratesBytecodeArray_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayIteratorTest_IteratesBytecodeArray_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayIteratorTest_IteratesBytecodeArray_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayIteratorTest_IteratesBytecodeArray_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayIteratorTest_IteratesBytecodeArray_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_vtable {
        destroy: BytecodeArrayIteratorTest_IteratesBytecodeArray_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayIteratorTest_IteratesBytecodeArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayIteratorTest_IteratesBytecodeArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayIteratorTest_IteratesBytecodeArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayIteratorTest::ctor(this as *mut BytecodeArrayIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(feedback_spec, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            3,
            17,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<
                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
            >::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>,
            )),
        );
        let _ast_factory = rt::guard(ast_factory);
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::kMaxValue as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::FromInt(64);
        let smi_1 = Smi::FromInt(-65536);
        let reg_0 = Register::new(0);
        let reg_16 = Register::new(16); // Something not eligible for short Star.
        let pair = BytecodeUtils::NewRegisterList(0, 2);
        let triple = BytecodeUtils::NewRegisterList(0, 3);
        let param = Register::FromParameterIndex(2);
        let name = AstValueFactory::GetOneByteString(ast_factory, c"abc".as_ptr());
        let name_index: u32 = 2;
        let load_feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        let forin_feedback_slot = FeedbackVectorSpec::AddForInSlot(feedback_spec).ToInt() as u32;
        let load_global_feedback_slot =
            FeedbackVectorSpec::AddLoadGlobalICSlot(feedback_spec, typeof_mode::kNotInside).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::LoadGlobal(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_16), reg_16, name, load_feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, forin_feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)), name, load_global_feedback_slot as i32, typeof_mode::kNotInside));
        // Test iterator sees the expected output from the builder.
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        rt::local!(iterator, BytecodeArrayIterator);
        BytecodeArrayIterator::ctor(
            iterator,
            BytecodeArrayBuilder::ToBytecodeArray_Isolate(
                builder,
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            ),
            0,
        );
        let _iterator = rt::guard(iterator);
        let kPrefixByteSize: i32 = 1;
        let mut offset: i32 = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kLdaConstant,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_0".as_ptr(),
                &Object::NumberValue_Tagged_Object(
                    BytecodeArrayIterator::GetConstantForOperand(
                        iterator,
                        0,
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_0,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kLdaConstant,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        96,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_1".as_ptr(),
                &Object::NumberValue_Tagged_Object(
                    BytecodeArrayIterator::GetConstantForOperand(
                        iterator,
                        0,
                        WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                            WithDefaultPlatformMixin<Test>,
                            0,
                        >(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                            >,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_1,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaZero".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kLdaZero,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaZero, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_52, Message);
                    rt::temp!(t_54, AssertHelper);
                    Message::ctor(t_52.p());
                    let a_53 = t_52.live() as *const Message;
                    AssertHelper::ctor(
                        t_54.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        118,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_54.live(), a_53);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kLdaSmi,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Smi(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_0".as_ptr(),
                &Smi::FromInt(BytecodeArrayIterator::GetImmediateOperand(iterator, 0)),
                &raw const smi_0,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kLdaSmi,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        140,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        141,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kQuadruple".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kQuadruple,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Smi(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_1".as_ptr(),
                &Smi::FromInt(BytecodeArrayIterator::GetImmediateOperand(iterator, 0)),
                &raw const smi_1,
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset
            .wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kQuadruple).wrapping_add(kPrefixByteSize));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kStar,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor(
                        t_99.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_100, Message);
                    rt::temp!(t_102, AssertHelper);
                    Message::ctor(t_100.p());
                    let a_101 = t_100.live() as *const Message;
                    AssertHelper::ctor(
                        t_102.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_102.live(), a_101);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 0),
                &1,
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kLdar,
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = t_115.live() as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor(
                        t_120.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdar, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kAdd,
            );
            let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_121, Message);
                    rt::temp!(t_123, AssertHelper);
                    Message::ctor(t_121.p());
                    let a_122 = t_121.live() as *const Message;
                    AssertHelper::ctor(
                        t_123.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        166,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_123.live(), a_122);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_124, Message);
                    rt::temp!(t_126, AssertHelper);
                    Message::ctor(t_124.p());
                    let a_125 = t_124.live() as *const Message;
                    AssertHelper::ctor(
                        t_126.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        167,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_126.live(), a_125);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_127, Message);
                    rt::temp!(t_129, AssertHelper);
                    Message::ctor(t_127.p());
                    let a_128 = t_127.live() as *const Message;
                    AssertHelper::ctor(
                        t_129.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        168,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_129.live(), a_128);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_130, Message);
                    rt::temp!(t_132, AssertHelper);
                    Message::ctor(t_130.p());
                    let a_131 = t_130.live() as *const Message;
                    AssertHelper::ctor(
                        t_132.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        169,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_132.live(), a_131);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 0),
                &1,
            );
            let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_133, Message);
                    rt::temp!(t_135, AssertHelper);
                    Message::ctor(t_133.p());
                    let a_134 = t_133.live() as *const Message;
                    AssertHelper::ctor(
                        t_135.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_135.live(), a_134);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kStar,
            );
            let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_136, Message);
                    rt::temp!(t_138, AssertHelper);
                    Message::ctor(t_136.p());
                    let a_137 = t_136.live() as *const Message;
                    AssertHelper::ctor(
                        t_138.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        175,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_138.live(), a_137);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_139, Message);
                    rt::temp!(t_141, AssertHelper);
                    Message::ctor(t_139.p());
                    let a_140 = t_139.live() as *const Message;
                    AssertHelper::ctor(
                        t_141.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_141.live(), a_140);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_142, Message);
                    rt::temp!(t_144, AssertHelper);
                    Message::ctor(t_142.p());
                    let a_143 = t_142.live() as *const Message;
                    AssertHelper::ctor(
                        t_144.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        177,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_144.live(), a_143);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 0),
                &1,
            );
            let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = t_148.live() as *const Message;
                    AssertHelper::ctor(
                        t_150.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kGetNamedProperty,
            );
            let _gtest_ar_51 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_151, Message);
                    rt::temp!(t_153, AssertHelper);
                    Message::ctor(t_151.p());
                    let a_152 = t_151.live() as *const Message;
                    AssertHelper::ctor(
                        t_153.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_153.live(), a_152);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_52 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_154, Message);
                    rt::temp!(t_156, AssertHelper);
                    Message::ctor(t_154.p());
                    let a_155 = t_154.live() as *const Message;
                    AssertHelper::ctor(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_53 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_159.live(), a_158);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_54 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_160, Message);
                    rt::temp!(t_162, AssertHelper);
                    Message::ctor(t_160.p());
                    let a_161 = t_160.live() as *const Message;
                    AssertHelper::ctor(
                        t_162.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_162.live(), a_161);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetConstantPoolIndexOperand(1)".as_ptr(),
                c"name_index".as_ptr(),
                &BytecodeArrayIterator::GetConstantPoolIndexOperand(iterator, 1),
                &raw const name_index,
            );
            let _gtest_ar_55 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_163, Message);
                    rt::temp!(t_165, AssertHelper);
                    Message::ctor(t_163.p());
                    let a_164 = t_163.live() as *const Message;
                    AssertHelper::ctor(
                        t_165.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_165.live(), a_164);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(2)".as_ptr(),
                c"load_feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator, 2),
                &raw const load_feedback_slot,
            );
            let _gtest_ar_56 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_166, Message);
                    rt::temp!(t_168, AssertHelper);
                    Message::ctor(t_166.p());
                    let a_167 = t_166.live() as *const Message;
                    AssertHelper::ctor(
                        t_168.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_168.live(), a_167);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kGetNamedProperty, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kAdd,
            );
            let _gtest_ar_57 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_58 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_172, Message);
                    rt::temp!(t_174, AssertHelper);
                    Message::ctor(t_172.p());
                    let a_173 = t_172.live() as *const Message;
                    AssertHelper::ctor(
                        t_174.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_174.live(), a_173);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_59 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_175, Message);
                    rt::temp!(t_177, AssertHelper);
                    Message::ctor(t_175.p());
                    let a_176 = t_175.live() as *const Message;
                    AssertHelper::ctor(
                        t_177.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_177.live(), a_176);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_60 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_178, Message);
                    rt::temp!(t_180, AssertHelper);
                    Message::ctor(t_178.p());
                    let a_179 = t_178.live() as *const Message;
                    AssertHelper::ctor(
                        t_180.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_180.live(), a_179);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 0),
                &1,
            );
            let _gtest_ar_61 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_181, Message);
                    rt::temp!(t_183, AssertHelper);
                    Message::ctor(t_181.p());
                    let a_182 = t_181.live() as *const Message;
                    AssertHelper::ctor(
                        t_183.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_183.live(), a_182);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kStar,
            );
            let _gtest_ar_62 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_184, Message);
                    rt::temp!(t_186, AssertHelper);
                    Message::ctor(t_184.p());
                    let a_185 = t_184.live() as *const Message;
                    AssertHelper::ctor(
                        t_186.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_186.live(), a_185);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_63 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_187, Message);
                    rt::temp!(t_189, AssertHelper);
                    Message::ctor(t_187.p());
                    let a_188 = t_187.live() as *const Message;
                    AssertHelper::ctor(
                        t_189.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_189.live(), a_188);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_64 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_190, Message);
                    rt::temp!(t_192, AssertHelper);
                    Message::ctor(t_190.p());
                    let a_191 = t_190.live() as *const Message;
                    AssertHelper::ctor(
                        t_192.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_192.live(), a_191);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &param.index(),
            );
            let _gtest_ar_65 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_193, Message);
                    rt::temp!(t_195, AssertHelper);
                    Message::ctor(t_193.p());
                    let a_194 = t_193.live() as *const Message;
                    AssertHelper::ctor(
                        t_195.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_195.live(), a_194);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 0),
                &1,
            );
            let _gtest_ar_66 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_196, Message);
                    rt::temp!(t_198, AssertHelper);
                    Message::ctor(t_196.p());
                    let a_197 = t_196.live() as *const Message;
                    AssertHelper::ctor(
                        t_198.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_198.live(), a_197);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kCallRuntimeForPair,
            );
            let _gtest_ar_67 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_199, Message);
                    rt::temp!(t_201, AssertHelper);
                    Message::ctor(t_199.p());
                    let a_200 = t_199.live() as *const Message;
                    AssertHelper::ctor(
                        t_201.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        212,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_201.live(), a_200);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_68 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_202, Message);
                    rt::temp!(t_204, AssertHelper);
                    Message::ctor(t_202.p());
                    let a_203 = t_202.live() as *const Message;
                    AssertHelper::ctor(
                        t_204.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        213,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_204.live(), a_203);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_69 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_205, Message);
                    rt::temp!(t_207, AssertHelper);
                    Message::ctor(t_205.p());
                    let a_206 = t_205.live() as *const Message;
                    AssertHelper::ctor(
                        t_207.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        214,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_207.live(), a_206);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FunctionId_FunctionId(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadLookupSlotForCall".as_ptr(),
                &BytecodeArrayIterator::GetRuntimeIdOperand(iterator, 0),
                &Runtime::kLoadLookupSlotForCall,
            );
            let _gtest_ar_70 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_208, Message);
                    rt::temp!(t_210, AssertHelper);
                    Message::ctor(t_208.p());
                    let a_209 = t_208.live() as *const Message;
                    AssertHelper::ctor(
                        t_210.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_210.live(), a_209);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 1).index(),
                &param.index(),
            );
            let _gtest_ar_71 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_211, Message);
                    rt::temp!(t_213, AssertHelper);
                    Message::ctor(t_211.p());
                    let a_212 = t_211.live() as *const Message;
                    AssertHelper::ctor(
                        t_213.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        216,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_213.live(), a_212);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(1)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 1),
                &1,
            );
            let _gtest_ar_72 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_214, Message);
                    rt::temp!(t_216, AssertHelper);
                    Message::ctor(t_214.p());
                    let a_215 = t_214.live() as *const Message;
                    AssertHelper::ctor(
                        t_216.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_216.live(), a_215);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterCountOperand(iterator, 2),
                &1,
            );
            let _gtest_ar_73 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_217, Message);
                    rt::temp!(t_219, AssertHelper);
                    Message::ctor(t_217.p());
                    let a_218 = t_217.live() as *const Message;
                    AssertHelper::ctor(
                        t_219.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_219.live(), a_218);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(3).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 3).index(),
                &reg_0.index(),
            );
            let _gtest_ar_74 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_220, Message);
                    rt::temp!(t_222, AssertHelper);
                    Message::ctor(t_220.p());
                    let a_221 = t_220.live() as *const Message;
                    AssertHelper::ctor(
                        t_222.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_222.live(), a_221);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(3)".as_ptr(),
                c"2u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 3),
                &2,
            );
            let _gtest_ar_75 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_223, Message);
                    rt::temp!(t_225, AssertHelper);
                    Message::ctor(t_223.p());
                    let a_224 = t_223.live() as *const Message;
                    AssertHelper::ctor(
                        t_225.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_225.live(), a_224);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kCallRuntimeForPair, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kForInPrepare".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kForInPrepare,
            );
            let _gtest_ar_76 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_226, Message);
                    rt::temp!(t_228, AssertHelper);
                    Message::ctor(t_226.p());
                    let a_227 = t_226.live() as *const Message;
                    AssertHelper::ctor(
                        t_228.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        226,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_228.live(), a_227);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_77 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_229, Message);
                    rt::temp!(t_231, AssertHelper);
                    Message::ctor(t_229.p());
                    let a_230 = t_229.live() as *const Message;
                    AssertHelper::ctor(
                        t_231.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        227,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_231.live(), a_230);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_78 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_232, Message);
                    rt::temp!(t_234, AssertHelper);
                    Message::ctor(t_232.p());
                    let a_233 = t_232.live() as *const Message;
                    AssertHelper::ctor(
                        t_234.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_234.live(), a_233);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_79 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_235, Message);
                    rt::temp!(t_237, AssertHelper);
                    Message::ctor(t_235.p());
                    let a_236 = t_235.live() as *const Message;
                    AssertHelper::ctor(
                        t_237.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_237.live(), a_236);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"3u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator, 0),
                &3,
            );
            let _gtest_ar_80 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_238, Message);
                    rt::temp!(t_240, AssertHelper);
                    Message::ctor(t_238.p());
                    let a_239 = t_238.live() as *const Message;
                    AssertHelper::ctor(
                        t_240.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_240.live(), a_239);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(1)".as_ptr(),
                c"forin_feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator, 1),
                &raw const forin_feedback_slot,
            );
            let _gtest_ar_81 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_241, Message);
                    rt::temp!(t_243, AssertHelper);
                    Message::ctor(t_241.p());
                    let a_242 = t_241.live() as *const Message;
                    AssertHelper::ctor(
                        t_243.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_243.live(), a_242);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kForInPrepare, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntime".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kCallRuntime,
            );
            let _gtest_ar_82 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_244, Message);
                    rt::temp!(t_246, AssertHelper);
                    Message::ctor(t_244.p());
                    let a_245 = t_244.live() as *const Message;
                    AssertHelper::ctor(
                        t_246.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_246.live(), a_245);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_83 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_247, Message);
                    rt::temp!(t_249, AssertHelper);
                    Message::ctor(t_247.p());
                    let a_248 = t_247.live() as *const Message;
                    AssertHelper::ctor(
                        t_249.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_249.live(), a_248);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_84 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_250, Message);
                    rt::temp!(t_252, AssertHelper);
                    Message::ctor(t_250.p());
                    let a_251 = t_250.live() as *const Message;
                    AssertHelper::ctor(
                        t_252.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_252.live(), a_251);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FunctionId_FunctionId(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadIC_Miss".as_ptr(),
                &BytecodeArrayIterator::GetRuntimeIdOperand(iterator, 0),
                &Runtime::kLoadIC_Miss,
            );
            let _gtest_ar_85 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_253, Message);
                    rt::temp!(t_255, AssertHelper);
                    Message::ctor(t_253.p());
                    let a_254 = t_253.live() as *const Message;
                    AssertHelper::ctor(
                        t_255.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_255.live(), a_254);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator, 1).index(),
                &reg_0.index(),
            );
            let _gtest_ar_86 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_256, Message);
                    rt::temp!(t_258, AssertHelper);
                    Message::ctor(t_256.p());
                    let a_257 = t_256.live() as *const Message;
                    AssertHelper::ctor(
                        t_258.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_258.live(), a_257);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterCountOperand(iterator, 2),
                &1,
            );
            let _gtest_ar_87 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_259, Message);
                    rt::temp!(t_261, AssertHelper);
                    Message::ctor(t_259.p());
                    let a_260 = t_259.live() as *const Message;
                    AssertHelper::ctor(
                        t_261.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_261.live(), a_260);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kCallRuntime, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kDebugger".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kDebugger,
            );
            let _gtest_ar_88 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_262, Message);
                    rt::temp!(t_264, AssertHelper);
                    Message::ctor(t_262.p());
                    let a_263 = t_262.live() as *const Message;
                    AssertHelper::ctor(
                        t_264.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_264.live(), a_263);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_89 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_265, Message);
                    rt::temp!(t_267, AssertHelper);
                    Message::ctor(t_265.p());
                    let a_266 = t_265.live() as *const Message;
                    AssertHelper::ctor(
                        t_267.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        247,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_267.live(), a_266);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_90 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_268, Message);
                    rt::temp!(t_270, AssertHelper);
                    Message::ctor(t_268.p());
                    let a_269 = t_268.live() as *const Message;
                    AssertHelper::ctor(
                        t_270.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_270.live(), a_269);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kDebugger, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaGlobal".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kLdaGlobal,
            );
            let _gtest_ar_91 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_271, Message);
                    rt::temp!(t_273, AssertHelper);
                    Message::ctor(t_271.p());
                    let a_272 = t_271.live() as *const Message;
                    AssertHelper::ctor(
                        t_273.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_273.live(), a_272);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_92 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_274, Message);
                    rt::temp!(t_276, AssertHelper);
                    Message::ctor(t_274.p());
                    let a_275 = t_274.live() as *const Message;
                    AssertHelper::ctor(
                        t_276.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        254,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_276.live(), a_275);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_93 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_277, Message);
                    rt::temp!(t_279, AssertHelper);
                    Message::ctor(t_277.p());
                    let a_278 = t_277.live() as *const Message;
                    AssertHelper::ctor(
                        t_279.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        255,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_279.live(), a_278);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_bytecode_size()".as_ptr(),
                c"3".as_ptr(),
                &BytecodeArrayIterator::current_bytecode_size(iterator),
                &3,
            );
            let _gtest_ar_94 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_280, Message);
                    rt::temp!(t_282, AssertHelper);
                    Message::ctor(t_280.p());
                    let a_281 = t_280.live() as *const Message;
                    AssertHelper::ctor(
                        t_282.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_282.live(), a_281);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(1)".as_ptr(),
                c"load_global_feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator, 1),
                &raw const load_global_feedback_slot,
            );
            let _gtest_ar_95 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_283, Message);
                    rt::temp!(t_285, AssertHelper);
                    Message::ctor(t_283.p());
                    let a_284 = t_283.live() as *const Message;
                    AssertHelper::ctor(
                        t_285.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_285.live(), a_284);
                }
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaGlobal, operand_scale::kSingle));
        BytecodeArrayIterator::Advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &bytecode::kReturn,
            );
            let _gtest_ar_96 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_286, Message);
                    rt::temp!(t_288, AssertHelper);
                    Message::ctor(t_286.p());
                    let a_287 = t_286.live() as *const Message;
                    AssertHelper::ctor(
                        t_288.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        261,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_288.live(), a_287);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator),
                &raw const offset,
            );
            let _gtest_ar_97 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_289, Message);
                    rt::temp!(t_291, AssertHelper);
                    Message::ctor(t_289.p());
                    let a_290 = t_289.live() as *const Message;
                    AssertHelper::ctor(
                        t_291.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_291.live(), a_290);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_98 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_292, Message);
                    rt::temp!(t_294, AssertHelper);
                    Message::ctor(t_292.p());
                    let a_293 = t_292.live() as *const Message;
                    AssertHelper::ctor(
                        t_294.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_294.live(), a_293);
                }
            }
        }
        rt::check!(!BytecodeArrayIterator::done(iterator), V8_Fatal, c"!iterator.done()");
        BytecodeArrayIterator::Advance(iterator);
        rt::check!(BytecodeArrayIterator::done(iterator), V8_Fatal, c"iterator.done()");
    }
}

pub static BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_test_info_() {
    *BytecodeArrayIteratorTest_IteratesBytecodeArray_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2856);
        string::ctor_0(t_1.p(), c"BytecodeArrayIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratesBytecodeArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayIteratorTest(),
            SuiteApiResolver::<BytecodeArrayIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<BytecodeArrayIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_2856::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayIteratorTest_IteratesBytecodeArray_Test>>(
                    TestFactoryImpl::<BytecodeArrayIteratorTest_IteratesBytecodeArray_Test>::internal_new_6fced(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayIteratorTest_IteratesBytecodeArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayIteratorTest::dtor(this as *mut BytecodeArrayIteratorTest); }
}
