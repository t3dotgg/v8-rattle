// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_3e68, unique_ptr_7c31, unique_ptr_984d, unique_ptr_afcd, unique_ptr_bfbc,
    unique_ptr_da9d, unique_ptr_ee40,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::codegen::source_position_table::SourcePositionTableBuilder;
use crate::src::common::globals::kFeedbackIsEmbedded;
use crate::src::execution::isolate::Isolate;
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_array_random_iterator::BytecodeArrayRandomIterator;
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecodes, bytecode};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::parsing::token::Token;
use crate::src::runtime::runtime::Runtime;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BytecodeArrayRandomIteratorTest;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub Setup: unsafe fn(*mut BytecodeArrayRandomIteratorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_VTABLE: rt::Const<(rt::VTable<BytecodeArrayRandomIteratorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeArrayRandomIteratorTest_vtable {
            destroy: BytecodeArrayRandomIteratorTest::dtor,
            delete: |p0| unsafe {
                BytecodeArrayRandomIteratorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeArrayRandomIteratorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test {
    pub base: BytecodeArrayRandomIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test),
    pub Setup: unsafe fn(
        *mut BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_vtable {
        destroy: BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::ctor(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            feedback_spec,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            3,
            3,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
        );
        let _ast_factory = rt::guard(ast_factory);
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::kMaxValue as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::FromInt(64);
        let smi_1 = Smi::FromInt(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::NewRegisterList(0, 2);
        let triple = BytecodeUtils::NewRegisterList(0, 3);
        let param = Register::FromParameterIndex(2);
        let name = AstValueFactory::GetOneByteString(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_1), reg_1, name, feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)));
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        let bytecodeArray = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        rt::local!(iterator, BytecodeArrayRandomIterator);
        BytecodeArrayRandomIterator::ctor(
            iterator,
            bytecodeArray,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _iterator = rt::guard(iterator);
        BytecodeArrayRandomIterator::GoToStart(iterator);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }
}

pub static BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_test_info_() {
    *BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bfbc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeArrayRandomIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidBeforeStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayRandomIteratorTest(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                26,
            ),
            unique_ptr_bfbc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test>>(
                    TestFactoryImpl::<BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test>::internal_new_70298(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTest_InvalidBeforeStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::dtor(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test {
    pub base: BytecodeArrayRandomIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_vtable {
        destroy: BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::ctor(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            feedback_spec,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            3,
            3,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
        );
        let _ast_factory = rt::guard(ast_factory);
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::kMaxValue as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::FromInt(64);
        let smi_1 = Smi::FromInt(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::NewRegisterList(0, 2);
        let triple = BytecodeUtils::NewRegisterList(0, 3);
        let param = Register::FromParameterIndex(2);
        let name = AstValueFactory::GetOneByteString(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_1), reg_1, name, feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)));
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        let bytecodeArray = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        rt::local!(iterator, BytecodeArrayRandomIterator);
        BytecodeArrayRandomIterator::ctor(
            iterator,
            bytecodeArray,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _iterator = rt::guard(iterator);
        BytecodeArrayRandomIterator::GoToEnd(iterator);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
    }
}

pub static BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_test_info_() {
    *BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_984d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeArrayRandomIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InvalidAfterEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayRandomIteratorTest(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_984d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test>>(
                    TestFactoryImpl::<BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test>::internal_new_760c9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTest_InvalidAfterEnd_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::dtor(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_AccessesFirst_Test {
    pub base: BytecodeArrayRandomIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_AccessesFirst_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesFirst_Test),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesFirst_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesFirst_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesFirst_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesFirst_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesFirst_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_AccessesFirst_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTest_AccessesFirst_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTest_AccessesFirst_Test_vtable {
        destroy: BytecodeArrayRandomIteratorTest_AccessesFirst_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTest_AccessesFirst_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayRandomIteratorTest_AccessesFirst_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayRandomIteratorTest_AccessesFirst_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::ctor(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_AccessesFirst_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            feedback_spec,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            3,
            3,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
        );
        let _ast_factory = rt::guard(ast_factory);
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::kMaxValue as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::FromInt(64);
        let smi_1 = Smi::FromInt(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::NewRegisterList(0, 2);
        let triple = BytecodeUtils::NewRegisterList(0, 3);
        let param = Register::FromParameterIndex(2);
        let name = AstValueFactory::GetOneByteString(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_1), reg_1, name, feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)));
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        let bytecodeArray = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        rt::local!(iterator, BytecodeArrayRandomIterator);
        BytecodeArrayRandomIterator::ctor(
            iterator,
            bytecodeArray,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _iterator = rt::guard(iterator);
        BytecodeArrayRandomIterator::GoToStart(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        178,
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
                c"iterator.current_index()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &0,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &0,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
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
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<TestWithIsolate>,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_0,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
    }
}

pub static BytecodeArrayRandomIteratorTest_AccessesFirst_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayRandomIteratorTest_AccessesFirst_Test_test_info_() {
    *BytecodeArrayRandomIteratorTest_AccessesFirst_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c31);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeArrayRandomIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    130,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayRandomIteratorTest(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                130,
            ),
            unique_ptr_7c31::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayRandomIteratorTest_AccessesFirst_Test>>(
                    TestFactoryImpl::<BytecodeArrayRandomIteratorTest_AccessesFirst_Test>::internal_new_96168(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTest_AccessesFirst_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::dtor(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_AccessesLast_Test {
    pub base: BytecodeArrayRandomIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_AccessesLast_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesLast_Test),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesLast_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesLast_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesLast_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesLast_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayRandomIteratorTest_AccessesLast_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_AccessesLast_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTest_AccessesLast_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTest_AccessesLast_Test_vtable {
        destroy: BytecodeArrayRandomIteratorTest_AccessesLast_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTest_AccessesLast_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayRandomIteratorTest_AccessesLast_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayRandomIteratorTest_AccessesLast_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::ctor(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_AccessesLast_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            feedback_spec,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            3,
            3,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
        );
        let _ast_factory = rt::guard(ast_factory);
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::kMaxValue as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::FromInt(64);
        let smi_1 = Smi::FromInt(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::NewRegisterList(0, 2);
        let triple = BytecodeUtils::NewRegisterList(0, 3);
        let param = Register::FromParameterIndex(2);
        let name = AstValueFactory::GetOneByteString(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_1), reg_1, name, feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)));
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        let bytecodeArray = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        rt::local!(iterator, BytecodeArrayRandomIterator);
        BytecodeArrayRandomIterator::ctor(
            iterator,
            bytecodeArray,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _iterator = rt::guard(iterator);
        BytecodeArrayRandomIterator::GoToEnd(iterator);
        let offset = BytecodeArray::length(bytecodeArray.internal_op_arrow_const_e867b().op_arrow())
            .wrapping_sub(Bytecodes::Size(bytecode::kReturn, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kReturn,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        237,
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
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        241,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
    }
}

pub static BytecodeArrayRandomIteratorTest_AccessesLast_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayRandomIteratorTest_AccessesLast_Test_test_info_() {
    *BytecodeArrayRandomIteratorTest_AccessesLast_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ee40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeArrayRandomIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessesLast".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayRandomIteratorTest(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                187,
            ),
            unique_ptr_ee40::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayRandomIteratorTest_AccessesLast_Test>>(
                    TestFactoryImpl::<BytecodeArrayRandomIteratorTest_AccessesLast_Test>::internal_new_421fc(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTest_AccessesLast_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::dtor(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_RandomAccessValid_Test {
    pub base: BytecodeArrayRandomIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest_RandomAccessValid_Test),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest_RandomAccessValid_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest_RandomAccessValid_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest_RandomAccessValid_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest_RandomAccessValid_Test),
    pub Setup: unsafe fn(
        *mut BytecodeArrayRandomIteratorTest_RandomAccessValid_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_vtable {
        destroy: BytecodeArrayRandomIteratorTest_RandomAccessValid_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTest_RandomAccessValid_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayRandomIteratorTest_RandomAccessValid_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayRandomIteratorTest_RandomAccessValid_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::ctor(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            feedback_spec,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            3,
            17,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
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
        let feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_16), reg_16, name, feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)));
        // Test iterator sees the expected output from the builder.
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        rt::local!(iterator, BytecodeArrayRandomIterator);
        BytecodeArrayRandomIterator::ctor(
            iterator,
            BytecodeArrayBuilder::ToBytecodeArray_Isolate(
                builder,
                WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<TestWithIsolate>,
                ),
            ),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _iterator = rt::guard(iterator);
        let kPrefixByteSize: i32 = 1;
        BytecodeArrayRandomIterator::GoToIndex(iterator, 11);
        let mut offset = Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle);
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaZero, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset
            .wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kQuadruple).wrapping_add(kPrefixByteSize));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdar, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kAdd,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        308,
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
                c"iterator.current_index()".as_ptr(),
                c"11".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &11,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_22, basic_string<i8>);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_21.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::GoToIndex(iterator, 2);
        offset = Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle);
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaConstant,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"2".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &2,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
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
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<TestWithIsolate>,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_1,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_35, Message);
                    rt::temp!(t_37, AssertHelper);
                    Message::ctor(t_35.p());
                    let a_36 = t_35.live() as *const Message;
                    AssertHelper::ctor(
                        t_37.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_37.live(), a_36);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_41, basic_string<i8>);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_40.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        326,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_41.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_41.live()
                        }),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::GoToIndex(iterator, 16);
        offset = Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle);
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaZero, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset
            .wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kQuadruple).wrapping_add(kPrefixByteSize));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kGetNamedProperty, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kCallRuntimeForPair,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        347,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"16".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &16,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FunctionId_FunctionId(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadLookupSlotForCall".as_ptr(),
                &BytecodeArrayIterator::GetRuntimeIdOperand(iterator as *const BytecodeArrayIterator, 0),
                &Runtime::kLoadLookupSlotForCall,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor(
                        t_56.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 1).index(),
                &param.index(),
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_57, Message);
                    rt::temp!(t_59, AssertHelper);
                    Message::ctor(t_57.p());
                    let a_58 = t_57.live() as *const Message;
                    AssertHelper::ctor(
                        t_59.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_59.live(), a_58);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(1)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 1),
                &1,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_60, Message);
                    rt::temp!(t_62, AssertHelper);
                    Message::ctor(t_60.p());
                    let a_61 = t_60.live() as *const Message;
                    AssertHelper::ctor(
                        t_62.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_62.live(), a_61);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterCountOperand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_63, Message);
                    rt::temp!(t_65, AssertHelper);
                    Message::ctor(t_63.p());
                    let a_64 = t_63.live() as *const Message;
                    AssertHelper::ctor(
                        t_65.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_65.live(), a_64);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(3).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 3).index(),
                &reg_0.index(),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_66, Message);
                    rt::temp!(t_68, AssertHelper);
                    Message::ctor(t_66.p());
                    let a_67 = t_66.live() as *const Message;
                    AssertHelper::ctor(
                        t_68.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_68.live(), a_67);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(3)".as_ptr(),
                c"2u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 3),
                &2,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_69, Message);
                    rt::temp!(t_71, AssertHelper);
                    Message::ctor(t_69.p());
                    let a_70 = t_69.live() as *const Message;
                    AssertHelper::ctor(
                        t_71.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_71.live(), a_70);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_72, Message);
                    rt::temp!(t_75, basic_string<i8>);
                    rt::temp!(t_74, AssertHelper);
                    Message::ctor(t_72.p());
                    let a_73 = t_72.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_74.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        357,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_75.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_75.live()
                        }),
                    );
                    AssertHelper::op_assign(t_74.live(), a_73);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_sub_assign(iterator, 3);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kGetNamedProperty, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kGetNamedProperty,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"13".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &13,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor(
                        t_81.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_82, Message);
                    rt::temp!(t_84, AssertHelper);
                    Message::ctor(t_82.p());
                    let a_83 = t_82.live() as *const Message;
                    AssertHelper::ctor(
                        t_84.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_84.live(), a_83);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_85, Message);
                    rt::temp!(t_87, AssertHelper);
                    Message::ctor(t_85.p());
                    let a_86 = t_85.live() as *const Message;
                    AssertHelper::ctor(
                        t_87.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_87.live(), a_86);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_88, Message);
                    rt::temp!(t_90, AssertHelper);
                    Message::ctor(t_88.p());
                    let a_89 = t_88.live() as *const Message;
                    AssertHelper::ctor(
                        t_90.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_90.live(), a_89);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetConstantPoolIndexOperand(1)".as_ptr(),
                c"name_index".as_ptr(),
                &BytecodeArrayIterator::GetConstantPoolIndexOperand(iterator as *const BytecodeArrayIterator, 1),
                &raw const name_index,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_91, Message);
                    rt::temp!(t_93, AssertHelper);
                    Message::ctor(t_91.p());
                    let a_92 = t_91.live() as *const Message;
                    AssertHelper::ctor(
                        t_93.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_93.live(), a_92);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(2)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator as *const BytecodeArrayIterator, 2),
                &raw const feedback_slot,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_94, Message);
                    rt::temp!(t_96, AssertHelper);
                    Message::ctor(t_94.p());
                    let a_95 = t_94.live() as *const Message;
                    AssertHelper::ctor(
                        t_96.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_96.live(), a_95);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_97, Message);
                    rt::temp!(t_100, basic_string<i8>);
                    rt::temp!(t_99, AssertHelper);
                    Message::ctor(t_97.p());
                    let a_98 = t_97.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_99.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        371,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_100.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_100.live()
                        }),
                    );
                    AssertHelper::op_assign(t_99.live(), a_98);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_add_assign(iterator, 2);
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kGetNamedProperty, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"15".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &15,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_104, Message);
                    rt::temp!(t_106, AssertHelper);
                    Message::ctor(t_104.p());
                    let a_105 = t_104.live() as *const Message;
                    AssertHelper::ctor(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_107, Message);
                    rt::temp!(t_109, AssertHelper);
                    Message::ctor(t_107.p());
                    let a_108 = t_107.live() as *const Message;
                    AssertHelper::ctor(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &param.index(),
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor(
                        t_115.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_116, Message);
                    rt::temp!(t_118, AssertHelper);
                    Message::ctor(t_116.p());
                    let a_117 = t_116.live() as *const Message;
                    AssertHelper::ctor(
                        t_118.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_118.live(), a_117);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_119, Message);
                    rt::temp!(t_122, basic_string<i8>);
                    rt::temp!(t_121, AssertHelper);
                    Message::ctor(t_119.p());
                    let a_120 = t_119.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_121.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        383,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_122.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_122.live()
                        }),
                    );
                    AssertHelper::op_assign(t_121.live(), a_120);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::GoToIndex(iterator, 20);
        offset = Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle);
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaZero, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        offset = offset
            .wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kQuadruple).wrapping_add(kPrefixByteSize));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kGetNamedProperty, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kCallRuntimeForPair, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kForInPrepare, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kCallRuntime, operand_scale::kSingle));
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kDebugger, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kReturn,
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_123, Message);
                    rt::temp!(t_125, AssertHelper);
                    Message::ctor(t_123.p());
                    let a_124 = t_123.live() as *const Message;
                    AssertHelper::ctor(
                        t_125.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_125.live(), a_124);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_126, Message);
                    rt::temp!(t_128, AssertHelper);
                    Message::ctor(t_126.p());
                    let a_127 = t_126.live() as *const Message;
                    AssertHelper::ctor(
                        t_128.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        410,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_128.live(), a_127);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_129, Message);
                    rt::temp!(t_131, AssertHelper);
                    Message::ctor(t_129.p());
                    let a_130 = t_129.live() as *const Message;
                    AssertHelper::ctor(
                        t_131.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_131.live(), a_130);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_132, Message);
                    rt::temp!(t_134, AssertHelper);
                    Message::ctor(t_132.p());
                    let a_133 = t_132.live() as *const Message;
                    AssertHelper::ctor(
                        t_134.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_134.live(), a_133);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_135, Message);
                    rt::temp!(t_138, basic_string<i8>);
                    rt::temp!(t_137, AssertHelper);
                    Message::ctor(t_135.p());
                    let a_136 = t_135.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_137.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_138.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_138.live()
                        }),
                    );
                    AssertHelper::op_assign(t_137.live(), a_136);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::GoToIndex(iterator, 22);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_139, Message);
                    rt::temp!(t_142, basic_string<i8>);
                    rt::temp!(t_141, AssertHelper);
                    Message::ctor(t_139.p());
                    let a_140 = t_139.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_141.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        416,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_142.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_142.live()
                        }),
                    );
                    AssertHelper::op_assign(t_141.live(), a_140);
                }
            }
        }
        BytecodeArrayRandomIterator::GoToIndex(iterator, -5);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_143, Message);
                    rt::temp!(t_146, basic_string<i8>);
                    rt::temp!(t_145, AssertHelper);
                    Message::ctor(t_143.p());
                    let a_144 = t_143.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_145.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_146.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_146.live()
                        }),
                    );
                    AssertHelper::op_assign(t_145.live(), a_144);
                }
            }
        }
    }
}

pub static BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_test_info_() {
    *BytecodeArrayRandomIteratorTest_RandomAccessValid_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3e68);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeArrayRandomIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RandomAccessValid".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayRandomIteratorTest(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_3e68::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayRandomIteratorTest_RandomAccessValid_Test>>(
                    TestFactoryImpl::<BytecodeArrayRandomIteratorTest_RandomAccessValid_Test>::internal_new_044ce(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTest_RandomAccessValid_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::dtor(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test {
    pub base: BytecodeArrayRandomIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test),
    pub Setup: unsafe fn(
        *mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_vtable {
        destroy: BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::ctor(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            feedback_spec,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            3,
            17,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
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
        let feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_16), reg_16, name, feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)));
        // Test iterator sees the expected output from the builder.
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        rt::local!(iterator, BytecodeArrayRandomIterator);
        BytecodeArrayRandomIterator::ctor(
            iterator,
            BytecodeArrayBuilder::ToBytecodeArray_Isolate(
                builder,
                WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                    this as *const WithInternalIsolateMixin<TestWithIsolate>,
                ),
            ),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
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
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        472,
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
                c"iterator.current_index()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &0,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        475,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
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
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<TestWithIsolate>,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_0,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        478,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        482,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"1".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &1,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        484,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, basic_string<i8>);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaConstant,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"2".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &2,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        493,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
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
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<TestWithIsolate>,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_1,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_54, basic_string<i8>);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_53.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        496,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_54.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_54.live()
                        }),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_55, Message);
                    rt::temp!(t_57, AssertHelper);
                    Message::ctor(t_55.p());
                    let a_56 = t_55.live() as *const Message;
                    AssertHelper::ctor(
                        t_57.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        500,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_57.live(), a_56);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"3".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &3,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        502,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_63.live(), a_62);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        503,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_66.live(), a_65);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_70, basic_string<i8>);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_69.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_70.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_70.live()
                        }),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaZero".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaZero,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"4".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &4,
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        509,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_80, Message);
                    rt::temp!(t_82, AssertHelper);
                    Message::ctor(t_80.p());
                    let a_81 = t_80.live() as *const Message;
                    AssertHelper::ctor(
                        t_82.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_82.live(), a_81);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_86, basic_string<i8>);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_85.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        512,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_86.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_86.live()
                        }),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaZero, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_87, Message);
                    rt::temp!(t_89, AssertHelper);
                    Message::ctor(t_87.p());
                    let a_88 = t_87.live() as *const Message;
                    AssertHelper::ctor(
                        t_89.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_89.live(), a_88);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"5".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &5,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_90, Message);
                    rt::temp!(t_92, AssertHelper);
                    Message::ctor(t_90.p());
                    let a_91 = t_90.live() as *const Message;
                    AssertHelper::ctor(
                        t_92.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        517,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_92.live(), a_91);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_93, Message);
                    rt::temp!(t_95, AssertHelper);
                    Message::ctor(t_93.p());
                    let a_94 = t_93.live() as *const Message;
                    AssertHelper::ctor(
                        t_95.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_95.live(), a_94);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_96, Message);
                    rt::temp!(t_98, AssertHelper);
                    Message::ctor(t_96.p());
                    let a_97 = t_96.live() as *const Message;
                    AssertHelper::ctor(
                        t_98.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        519,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_98.live(), a_97);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_99, Message);
                    rt::temp!(t_102, basic_string<i8>);
                    rt::temp!(t_101, AssertHelper);
                    Message::ctor(t_99.p());
                    let a_100 = t_99.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_101.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        520,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_102.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_102.live()
                        }),
                    );
                    AssertHelper::op_assign(t_101.live(), a_100);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaSmi,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_103, Message);
                    rt::temp!(t_105, AssertHelper);
                    Message::ctor(t_103.p());
                    let a_104 = t_103.live() as *const Message;
                    AssertHelper::ctor(
                        t_105.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_105.live(), a_104);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"6".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &6,
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_106, Message);
                    rt::temp!(t_108, AssertHelper);
                    Message::ctor(t_106.p());
                    let a_107 = t_106.live() as *const Message;
                    AssertHelper::ctor(
                        t_108.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        525,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_108.live(), a_107);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_109, Message);
                    rt::temp!(t_111, AssertHelper);
                    Message::ctor(t_109.p());
                    let a_110 = t_109.live() as *const Message;
                    AssertHelper::ctor(
                        t_111.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        526,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_111.live(), a_110);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_112, Message);
                    rt::temp!(t_114, AssertHelper);
                    Message::ctor(t_112.p());
                    let a_113 = t_112.live() as *const Message;
                    AssertHelper::ctor(
                        t_114.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        527,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_114.live(), a_113);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Smi(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_0".as_ptr(),
                &Smi::FromInt(BytecodeArrayIterator::GetImmediateOperand(iterator as *const BytecodeArrayIterator, 0)),
                &raw const smi_0,
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_115, Message);
                    rt::temp!(t_117, AssertHelper);
                    Message::ctor(t_115.p());
                    let a_116 = t_115.live() as *const Message;
                    AssertHelper::ctor(
                        t_117.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_117.live(), a_116);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_118, Message);
                    rt::temp!(t_121, basic_string<i8>);
                    rt::temp!(t_120, AssertHelper);
                    Message::ctor(t_118.p());
                    let a_119 = t_118.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_120.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        529,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_121.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_121.live()
                        }),
                    );
                    AssertHelper::op_assign(t_120.live(), a_119);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_122, Message);
                    rt::temp!(t_124, AssertHelper);
                    Message::ctor(t_122.p());
                    let a_123 = t_122.live() as *const Message;
                    AssertHelper::ctor(
                        t_124.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        533,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_124.live(), a_123);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"7".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &7,
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_125, Message);
                    rt::temp!(t_127, AssertHelper);
                    Message::ctor(t_125.p());
                    let a_126 = t_125.live() as *const Message;
                    AssertHelper::ctor(
                        t_127.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_127.live(), a_126);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_128, Message);
                    rt::temp!(t_130, AssertHelper);
                    Message::ctor(t_128.p());
                    let a_129 = t_128.live() as *const Message;
                    AssertHelper::ctor(
                        t_130.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        535,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_130.live(), a_129);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_131, Message);
                    rt::temp!(t_133, AssertHelper);
                    Message::ctor(t_131.p());
                    let a_132 = t_131.live() as *const Message;
                    AssertHelper::ctor(
                        t_133.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        536,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_133.live(), a_132);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_134, Message);
                    rt::temp!(t_137, basic_string<i8>);
                    rt::temp!(t_136, AssertHelper);
                    Message::ctor(t_134.p());
                    let a_135 = t_134.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_136.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        537,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_137.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_137.live()
                        }),
                    );
                    AssertHelper::op_assign(t_136.live(), a_135);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaSmi,
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_138, Message);
                    rt::temp!(t_140, AssertHelper);
                    Message::ctor(t_138.p());
                    let a_139 = t_138.live() as *const Message;
                    AssertHelper::ctor(
                        t_140.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        541,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_140.live(), a_139);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"8".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &8,
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_141, Message);
                    rt::temp!(t_143, AssertHelper);
                    Message::ctor(t_141.p());
                    let a_142 = t_141.live() as *const Message;
                    AssertHelper::ctor(
                        t_143.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_143.live(), a_142);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_144, Message);
                    rt::temp!(t_146, AssertHelper);
                    Message::ctor(t_144.p());
                    let a_145 = t_144.live() as *const Message;
                    AssertHelper::ctor(
                        t_146.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        543,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_146.live(), a_145);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kQuadruple".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kQuadruple,
            );
            let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_147, Message);
                    rt::temp!(t_149, AssertHelper);
                    Message::ctor(t_147.p());
                    let a_148 = t_147.live() as *const Message;
                    AssertHelper::ctor(
                        t_149.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        544,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_149.live(), a_148);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Smi(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_1".as_ptr(),
                &Smi::FromInt(BytecodeArrayIterator::GetImmediateOperand(iterator as *const BytecodeArrayIterator, 0)),
                &raw const smi_1,
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_150, Message);
                    rt::temp!(t_152, AssertHelper);
                    Message::ctor(t_150.p());
                    let a_151 = t_150.live() as *const Message;
                    AssertHelper::ctor(
                        t_152.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_152.live(), a_151);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_153, Message);
                    rt::temp!(t_156, basic_string<i8>);
                    rt::temp!(t_155, AssertHelper);
                    Message::ctor(t_153.p());
                    let a_154 = t_153.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_155.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_156.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_156.live()
                        }),
                    );
                    AssertHelper::op_assign(t_155.live(), a_154);
                }
                return;
            }
        }
        offset = offset
            .wrapping_add(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kQuadruple).wrapping_add(kPrefixByteSize));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar,
            );
            let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor(
                        t_159.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        551,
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
                c"iterator.current_index()".as_ptr(),
                c"9".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &9,
            );
            let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_160, Message);
                    rt::temp!(t_162, AssertHelper);
                    Message::ctor(t_160.p());
                    let a_161 = t_160.live() as *const Message;
                    AssertHelper::ctor(
                        t_162.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        552,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_162.live(), a_161);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_163, Message);
                    rt::temp!(t_165, AssertHelper);
                    Message::ctor(t_163.p());
                    let a_164 = t_163.live() as *const Message;
                    AssertHelper::ctor(
                        t_165.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        553,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_165.live(), a_164);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_166, Message);
                    rt::temp!(t_168, AssertHelper);
                    Message::ctor(t_166.p());
                    let a_167 = t_166.live() as *const Message;
                    AssertHelper::ctor(
                        t_168.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_168.live(), a_167);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_169, Message);
                    rt::temp!(t_171, AssertHelper);
                    Message::ctor(t_169.p());
                    let a_170 = t_169.live() as *const Message;
                    AssertHelper::ctor(
                        t_171.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        555,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_171.live(), a_170);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_172, Message);
                    rt::temp!(t_174, AssertHelper);
                    Message::ctor(t_172.p());
                    let a_173 = t_172.live() as *const Message;
                    AssertHelper::ctor(
                        t_174.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        556,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_174.live(), a_173);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_175, Message);
                    rt::temp!(t_178, basic_string<i8>);
                    rt::temp!(t_177, AssertHelper);
                    Message::ctor(t_175.p());
                    let a_176 = t_175.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_177.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        557,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_178.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_178.live()
                        }),
                    );
                    AssertHelper::op_assign(t_177.live(), a_176);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdar,
            );
            let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_179, Message);
                    rt::temp!(t_181, AssertHelper);
                    Message::ctor(t_179.p());
                    let a_180 = t_179.live() as *const Message;
                    AssertHelper::ctor(
                        t_181.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_181.live(), a_180);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"10".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &10,
            );
            let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_182, Message);
                    rt::temp!(t_184, AssertHelper);
                    Message::ctor(t_182.p());
                    let a_183 = t_182.live() as *const Message;
                    AssertHelper::ctor(
                        t_184.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_184.live(), a_183);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_185, Message);
                    rt::temp!(t_187, AssertHelper);
                    Message::ctor(t_185.p());
                    let a_186 = t_185.live() as *const Message;
                    AssertHelper::ctor(
                        t_187.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_187.live(), a_186);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_188, Message);
                    rt::temp!(t_190, AssertHelper);
                    Message::ctor(t_188.p());
                    let a_189 = t_188.live() as *const Message;
                    AssertHelper::ctor(
                        t_190.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        564,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_190.live(), a_189);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_51 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_191, Message);
                    rt::temp!(t_193, AssertHelper);
                    Message::ctor(t_191.p());
                    let a_192 = t_191.live() as *const Message;
                    AssertHelper::ctor(
                        t_193.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        565,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_193.live(), a_192);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_194, Message);
                    rt::temp!(t_197, basic_string<i8>);
                    rt::temp!(t_196, AssertHelper);
                    Message::ctor(t_194.p());
                    let a_195 = t_194.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_196.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        566,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_197.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_197.live()
                        }),
                    );
                    AssertHelper::op_assign(t_196.live(), a_195);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kLdar, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kAdd,
            );
            let _gtest_ar_52 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_198, Message);
                    rt::temp!(t_200, AssertHelper);
                    Message::ctor(t_198.p());
                    let a_199 = t_198.live() as *const Message;
                    AssertHelper::ctor(
                        t_200.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        570,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_200.live(), a_199);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"11".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &11,
            );
            let _gtest_ar_53 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_201, Message);
                    rt::temp!(t_203, AssertHelper);
                    Message::ctor(t_201.p());
                    let a_202 = t_201.live() as *const Message;
                    AssertHelper::ctor(
                        t_203.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        571,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_203.live(), a_202);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_54 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_204, Message);
                    rt::temp!(t_206, AssertHelper);
                    Message::ctor(t_204.p());
                    let a_205 = t_204.live() as *const Message;
                    AssertHelper::ctor(
                        t_206.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        572,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_206.live(), a_205);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_55 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_207, Message);
                    rt::temp!(t_209, AssertHelper);
                    Message::ctor(t_207.p());
                    let a_208 = t_207.live() as *const Message;
                    AssertHelper::ctor(
                        t_209.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_209.live(), a_208);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_56 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_210, Message);
                    rt::temp!(t_212, AssertHelper);
                    Message::ctor(t_210.p());
                    let a_211 = t_210.live() as *const Message;
                    AssertHelper::ctor(
                        t_212.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_212.live(), a_211);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_57 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_213, Message);
                    rt::temp!(t_215, AssertHelper);
                    Message::ctor(t_213.p());
                    let a_214 = t_213.live() as *const Message;
                    AssertHelper::ctor(
                        t_215.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        575,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_215.live(), a_214);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_216, Message);
                    rt::temp!(t_219, basic_string<i8>);
                    rt::temp!(t_218, AssertHelper);
                    Message::ctor(t_216.p());
                    let a_217 = t_216.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_218.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        576,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_219.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_219.live()
                        }),
                    );
                    AssertHelper::op_assign(t_218.live(), a_217);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar,
            );
            let _gtest_ar_58 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_220, Message);
                    rt::temp!(t_222, AssertHelper);
                    Message::ctor(t_220.p());
                    let a_221 = t_220.live() as *const Message;
                    AssertHelper::ctor(
                        t_222.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        580,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_222.live(), a_221);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"12".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &12,
            );
            let _gtest_ar_59 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_223, Message);
                    rt::temp!(t_225, AssertHelper);
                    Message::ctor(t_223.p());
                    let a_224 = t_223.live() as *const Message;
                    AssertHelper::ctor(
                        t_225.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_225.live(), a_224);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_60 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_226, Message);
                    rt::temp!(t_228, AssertHelper);
                    Message::ctor(t_226.p());
                    let a_227 = t_226.live() as *const Message;
                    AssertHelper::ctor(
                        t_228.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_228.live(), a_227);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_61 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_229, Message);
                    rt::temp!(t_231, AssertHelper);
                    Message::ctor(t_229.p());
                    let a_230 = t_229.live() as *const Message;
                    AssertHelper::ctor(
                        t_231.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        583,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_231.live(), a_230);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_62 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_232, Message);
                    rt::temp!(t_234, AssertHelper);
                    Message::ctor(t_232.p());
                    let a_233 = t_232.live() as *const Message;
                    AssertHelper::ctor(
                        t_234.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        584,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_234.live(), a_233);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_63 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_235, Message);
                    rt::temp!(t_237, AssertHelper);
                    Message::ctor(t_235.p());
                    let a_236 = t_235.live() as *const Message;
                    AssertHelper::ctor(
                        t_237.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        585,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_237.live(), a_236);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_238, Message);
                    rt::temp!(t_241, basic_string<i8>);
                    rt::temp!(t_240, AssertHelper);
                    Message::ctor(t_238.p());
                    let a_239 = t_238.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_240.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        586,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_241.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_241.live()
                        }),
                    );
                    AssertHelper::op_assign(t_240.live(), a_239);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kGetNamedProperty,
            );
            let _gtest_ar_64 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_242, Message);
                    rt::temp!(t_244, AssertHelper);
                    Message::ctor(t_242.p());
                    let a_243 = t_242.live() as *const Message;
                    AssertHelper::ctor(
                        t_244.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        590,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_244.live(), a_243);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"13".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &13,
            );
            let _gtest_ar_65 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_245, Message);
                    rt::temp!(t_247, AssertHelper);
                    Message::ctor(t_245.p());
                    let a_246 = t_245.live() as *const Message;
                    AssertHelper::ctor(
                        t_247.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_247.live(), a_246);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_66 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_248, Message);
                    rt::temp!(t_250, AssertHelper);
                    Message::ctor(t_248.p());
                    let a_249 = t_248.live() as *const Message;
                    AssertHelper::ctor(
                        t_250.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        592,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_250.live(), a_249);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_67 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_251, Message);
                    rt::temp!(t_253, AssertHelper);
                    Message::ctor(t_251.p());
                    let a_252 = t_251.live() as *const Message;
                    AssertHelper::ctor(
                        t_253.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_253.live(), a_252);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_68 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_254, Message);
                    rt::temp!(t_256, AssertHelper);
                    Message::ctor(t_254.p());
                    let a_255 = t_254.live() as *const Message;
                    AssertHelper::ctor(
                        t_256.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        594,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_256.live(), a_255);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetConstantPoolIndexOperand(1)".as_ptr(),
                c"name_index".as_ptr(),
                &BytecodeArrayIterator::GetConstantPoolIndexOperand(iterator as *const BytecodeArrayIterator, 1),
                &raw const name_index,
            );
            let _gtest_ar_69 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_257, Message);
                    rt::temp!(t_259, AssertHelper);
                    Message::ctor(t_257.p());
                    let a_258 = t_257.live() as *const Message;
                    AssertHelper::ctor(
                        t_259.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        595,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_259.live(), a_258);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(2)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator as *const BytecodeArrayIterator, 2),
                &raw const feedback_slot,
            );
            let _gtest_ar_70 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_260, Message);
                    rt::temp!(t_262, AssertHelper);
                    Message::ctor(t_260.p());
                    let a_261 = t_260.live() as *const Message;
                    AssertHelper::ctor(
                        t_262.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        596,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_262.live(), a_261);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_263, Message);
                    rt::temp!(t_266, basic_string<i8>);
                    rt::temp!(t_265, AssertHelper);
                    Message::ctor(t_263.p());
                    let a_264 = t_263.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_265.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        597,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_266.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_266.live()
                        }),
                    );
                    AssertHelper::op_assign(t_265.live(), a_264);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kGetNamedProperty, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kAdd,
            );
            let _gtest_ar_71 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_267, Message);
                    rt::temp!(t_269, AssertHelper);
                    Message::ctor(t_267.p());
                    let a_268 = t_267.live() as *const Message;
                    AssertHelper::ctor(
                        t_269.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_269.live(), a_268);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"14".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &14,
            );
            let _gtest_ar_72 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_270, Message);
                    rt::temp!(t_272, AssertHelper);
                    Message::ctor(t_270.p());
                    let a_271 = t_270.live() as *const Message;
                    AssertHelper::ctor(
                        t_272.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        602,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_272.live(), a_271);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_73 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_273, Message);
                    rt::temp!(t_275, AssertHelper);
                    Message::ctor(t_273.p());
                    let a_274 = t_273.live() as *const Message;
                    AssertHelper::ctor(
                        t_275.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_275.live(), a_274);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_74 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_276, Message);
                    rt::temp!(t_278, AssertHelper);
                    Message::ctor(t_276.p());
                    let a_277 = t_276.live() as *const Message;
                    AssertHelper::ctor(
                        t_278.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        604,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_278.live(), a_277);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_75 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_279, Message);
                    rt::temp!(t_281, AssertHelper);
                    Message::ctor(t_279.p());
                    let a_280 = t_279.live() as *const Message;
                    AssertHelper::ctor(
                        t_281.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        605,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_281.live(), a_280);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_76 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_282, Message);
                    rt::temp!(t_284, AssertHelper);
                    Message::ctor(t_282.p());
                    let a_283 = t_282.live() as *const Message;
                    AssertHelper::ctor(
                        t_284.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        606,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_284.live(), a_283);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_285, Message);
                    rt::temp!(t_288, basic_string<i8>);
                    rt::temp!(t_287, AssertHelper);
                    Message::ctor(t_285.p());
                    let a_286 = t_285.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_287.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        607,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_288.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_288.live()
                        }),
                    );
                    AssertHelper::op_assign(t_287.live(), a_286);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar,
            );
            let _gtest_ar_77 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_289, Message);
                    rt::temp!(t_291, AssertHelper);
                    Message::ctor(t_289.p());
                    let a_290 = t_289.live() as *const Message;
                    AssertHelper::ctor(
                        t_291.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        611,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_291.live(), a_290);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"15".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &15,
            );
            let _gtest_ar_78 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_292, Message);
                    rt::temp!(t_294, AssertHelper);
                    Message::ctor(t_292.p());
                    let a_293 = t_292.live() as *const Message;
                    AssertHelper::ctor(
                        t_294.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        612,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_294.live(), a_293);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_79 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_295, Message);
                    rt::temp!(t_297, AssertHelper);
                    Message::ctor(t_295.p());
                    let a_296 = t_295.live() as *const Message;
                    AssertHelper::ctor(
                        t_297.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        613,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_297.live(), a_296);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_80 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_298, Message);
                    rt::temp!(t_300, AssertHelper);
                    Message::ctor(t_298.p());
                    let a_299 = t_298.live() as *const Message;
                    AssertHelper::ctor(
                        t_300.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        614,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_300.live(), a_299);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &param.index(),
            );
            let _gtest_ar_81 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_301, Message);
                    rt::temp!(t_303, AssertHelper);
                    Message::ctor(t_301.p());
                    let a_302 = t_301.live() as *const Message;
                    AssertHelper::ctor(
                        t_303.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        615,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_303.live(), a_302);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_82 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_304, Message);
                    rt::temp!(t_306, AssertHelper);
                    Message::ctor(t_304.p());
                    let a_305 = t_304.live() as *const Message;
                    AssertHelper::ctor(
                        t_306.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        616,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_306.live(), a_305);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_307, Message);
                    rt::temp!(t_310, basic_string<i8>);
                    rt::temp!(t_309, AssertHelper);
                    Message::ctor(t_307.p());
                    let a_308 = t_307.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_309.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        617,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_310.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_310.live()
                        }),
                    );
                    AssertHelper::op_assign(t_309.live(), a_308);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kCallRuntimeForPair,
            );
            let _gtest_ar_83 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_311, Message);
                    rt::temp!(t_313, AssertHelper);
                    Message::ctor(t_311.p());
                    let a_312 = t_311.live() as *const Message;
                    AssertHelper::ctor(
                        t_313.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        621,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_313.live(), a_312);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"16".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &16,
            );
            let _gtest_ar_84 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_314, Message);
                    rt::temp!(t_316, AssertHelper);
                    Message::ctor(t_314.p());
                    let a_315 = t_314.live() as *const Message;
                    AssertHelper::ctor(
                        t_316.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        622,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_316.live(), a_315);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_85 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_317, Message);
                    rt::temp!(t_319, AssertHelper);
                    Message::ctor(t_317.p());
                    let a_318 = t_317.live() as *const Message;
                    AssertHelper::ctor(
                        t_319.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        623,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_319.live(), a_318);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_86 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_320, Message);
                    rt::temp!(t_322, AssertHelper);
                    Message::ctor(t_320.p());
                    let a_321 = t_320.live() as *const Message;
                    AssertHelper::ctor(
                        t_322.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_322.live(), a_321);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FunctionId_FunctionId(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadLookupSlotForCall".as_ptr(),
                &BytecodeArrayIterator::GetRuntimeIdOperand(iterator as *const BytecodeArrayIterator, 0),
                &Runtime::kLoadLookupSlotForCall,
            );
            let _gtest_ar_87 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_323, Message);
                    rt::temp!(t_325, AssertHelper);
                    Message::ctor(t_323.p());
                    let a_324 = t_323.live() as *const Message;
                    AssertHelper::ctor(
                        t_325.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        625,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_325.live(), a_324);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 1).index(),
                &param.index(),
            );
            let _gtest_ar_88 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_326, Message);
                    rt::temp!(t_328, AssertHelper);
                    Message::ctor(t_326.p());
                    let a_327 = t_326.live() as *const Message;
                    AssertHelper::ctor(
                        t_328.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        626,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_328.live(), a_327);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(1)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 1),
                &1,
            );
            let _gtest_ar_89 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_329, Message);
                    rt::temp!(t_331, AssertHelper);
                    Message::ctor(t_329.p());
                    let a_330 = t_329.live() as *const Message;
                    AssertHelper::ctor(
                        t_331.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        627,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_331.live(), a_330);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterCountOperand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
            let _gtest_ar_90 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_332, Message);
                    rt::temp!(t_334, AssertHelper);
                    Message::ctor(t_332.p());
                    let a_333 = t_332.live() as *const Message;
                    AssertHelper::ctor(
                        t_334.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        628,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_334.live(), a_333);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(3).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 3).index(),
                &reg_0.index(),
            );
            let _gtest_ar_91 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_335, Message);
                    rt::temp!(t_337, AssertHelper);
                    Message::ctor(t_335.p());
                    let a_336 = t_335.live() as *const Message;
                    AssertHelper::ctor(
                        t_337.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        629,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_337.live(), a_336);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(3)".as_ptr(),
                c"2u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 3),
                &2,
            );
            let _gtest_ar_92 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_338, Message);
                    rt::temp!(t_340, AssertHelper);
                    Message::ctor(t_338.p());
                    let a_339 = t_338.live() as *const Message;
                    AssertHelper::ctor(
                        t_340.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        630,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_340.live(), a_339);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_341, Message);
                    rt::temp!(t_344, basic_string<i8>);
                    rt::temp!(t_343, AssertHelper);
                    Message::ctor(t_341.p());
                    let a_342 = t_341.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_343.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        631,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_344.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_344.live()
                        }),
                    );
                    AssertHelper::op_assign(t_343.live(), a_342);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kCallRuntimeForPair, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kForInPrepare".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kForInPrepare,
            );
            let _gtest_ar_93 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_345, Message);
                    rt::temp!(t_347, AssertHelper);
                    Message::ctor(t_345.p());
                    let a_346 = t_345.live() as *const Message;
                    AssertHelper::ctor(
                        t_347.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        636,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_347.live(), a_346);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"17".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &17,
            );
            let _gtest_ar_94 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_348, Message);
                    rt::temp!(t_350, AssertHelper);
                    Message::ctor(t_348.p());
                    let a_349 = t_348.live() as *const Message;
                    AssertHelper::ctor(
                        t_350.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        637,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_350.live(), a_349);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_95 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_351, Message);
                    rt::temp!(t_353, AssertHelper);
                    Message::ctor(t_351.p());
                    let a_352 = t_351.live() as *const Message;
                    AssertHelper::ctor(
                        t_353.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        638,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_353.live(), a_352);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_96 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_354, Message);
                    rt::temp!(t_356, AssertHelper);
                    Message::ctor(t_354.p());
                    let a_355 = t_354.live() as *const Message;
                    AssertHelper::ctor(
                        t_356.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        639,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_356.live(), a_355);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_97 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_357, Message);
                    rt::temp!(t_359, AssertHelper);
                    Message::ctor(t_357.p());
                    let a_358 = t_357.live() as *const Message;
                    AssertHelper::ctor(
                        t_359.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_359.live(), a_358);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"3u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &3,
            );
            let _gtest_ar_98 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_360, Message);
                    rt::temp!(t_362, AssertHelper);
                    Message::ctor(t_360.p());
                    let a_361 = t_360.live() as *const Message;
                    AssertHelper::ctor(
                        t_362.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        641,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_362.live(), a_361);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(1)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator as *const BytecodeArrayIterator, 1),
                &raw const feedback_slot,
            );
            let _gtest_ar_99 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_363, Message);
                    rt::temp!(t_365, AssertHelper);
                    Message::ctor(t_363.p());
                    let a_364 = t_363.live() as *const Message;
                    AssertHelper::ctor(
                        t_365.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_365.live(), a_364);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_366, Message);
                    rt::temp!(t_369, basic_string<i8>);
                    rt::temp!(t_368, AssertHelper);
                    Message::ctor(t_366.p());
                    let a_367 = t_366.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_368.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        643,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_369.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_369.live()
                        }),
                    );
                    AssertHelper::op_assign(t_368.live(), a_367);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kForInPrepare, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntime".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kCallRuntime,
            );
            let _gtest_ar_100 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_370, Message);
                    rt::temp!(t_372, AssertHelper);
                    Message::ctor(t_370.p());
                    let a_371 = t_370.live() as *const Message;
                    AssertHelper::ctor(
                        t_372.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        647,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_372.live(), a_371);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"18".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &18,
            );
            let _gtest_ar_101 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_373, Message);
                    rt::temp!(t_375, AssertHelper);
                    Message::ctor(t_373.p());
                    let a_374 = t_373.live() as *const Message;
                    AssertHelper::ctor(
                        t_375.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_375.live(), a_374);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_102 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_376, Message);
                    rt::temp!(t_378, AssertHelper);
                    Message::ctor(t_376.p());
                    let a_377 = t_376.live() as *const Message;
                    AssertHelper::ctor(
                        t_378.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        649,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_378.live(), a_377);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_103 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_379, Message);
                    rt::temp!(t_381, AssertHelper);
                    Message::ctor(t_379.p());
                    let a_380 = t_379.live() as *const Message;
                    AssertHelper::ctor(
                        t_381.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        650,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_381.live(), a_380);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FunctionId_FunctionId(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadIC_Miss".as_ptr(),
                &BytecodeArrayIterator::GetRuntimeIdOperand(iterator as *const BytecodeArrayIterator, 0),
                &Runtime::kLoadIC_Miss,
            );
            let _gtest_ar_104 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_382, Message);
                    rt::temp!(t_384, AssertHelper);
                    Message::ctor(t_382.p());
                    let a_383 = t_382.live() as *const Message;
                    AssertHelper::ctor(
                        t_384.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_384.live(), a_383);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 1).index(),
                &reg_0.index(),
            );
            let _gtest_ar_105 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_385, Message);
                    rt::temp!(t_387, AssertHelper);
                    Message::ctor(t_385.p());
                    let a_386 = t_385.live() as *const Message;
                    AssertHelper::ctor(
                        t_387.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_387.live(), a_386);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterCountOperand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
            let _gtest_ar_106 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_388, Message);
                    rt::temp!(t_390, AssertHelper);
                    Message::ctor(t_388.p());
                    let a_389 = t_388.live() as *const Message;
                    AssertHelper::ctor(
                        t_390.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        653,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_390.live(), a_389);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_391, Message);
                    rt::temp!(t_394, basic_string<i8>);
                    rt::temp!(t_393, AssertHelper);
                    Message::ctor(t_391.p());
                    let a_392 = t_391.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_393.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        654,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_394.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_394.live()
                        }),
                    );
                    AssertHelper::op_assign(t_393.live(), a_392);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kCallRuntime, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kDebugger".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kDebugger,
            );
            let _gtest_ar_107 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_395, Message);
                    rt::temp!(t_397, AssertHelper);
                    Message::ctor(t_395.p());
                    let a_396 = t_395.live() as *const Message;
                    AssertHelper::ctor(
                        t_397.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_397.live(), a_396);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"19".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &19,
            );
            let _gtest_ar_108 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_398, Message);
                    rt::temp!(t_400, AssertHelper);
                    Message::ctor(t_398.p());
                    let a_399 = t_398.live() as *const Message;
                    AssertHelper::ctor(
                        t_400.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_400.live(), a_399);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_109 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_401, Message);
                    rt::temp!(t_403, AssertHelper);
                    Message::ctor(t_401.p());
                    let a_402 = t_401.live() as *const Message;
                    AssertHelper::ctor(
                        t_403.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        660,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_403.live(), a_402);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_110 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_404, Message);
                    rt::temp!(t_406, AssertHelper);
                    Message::ctor(t_404.p());
                    let a_405 = t_404.live() as *const Message;
                    AssertHelper::ctor(
                        t_406.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        661,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_406.live(), a_405);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_407, Message);
                    rt::temp!(t_410, basic_string<i8>);
                    rt::temp!(t_409, AssertHelper);
                    Message::ctor(t_407.p());
                    let a_408 = t_407.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_409.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        662,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_410.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_410.live()
                        }),
                    );
                    AssertHelper::op_assign(t_409.live(), a_408);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::Size(bytecode::kDebugger, operand_scale::kSingle));
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kReturn,
            );
            let _gtest_ar_111 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_411, Message);
                    rt::temp!(t_413, AssertHelper);
                    Message::ctor(t_411.p());
                    let a_412 = t_411.live() as *const Message;
                    AssertHelper::ctor(
                        t_413.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_413.live(), a_412);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
            );
            let _gtest_ar_112 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_414, Message);
                    rt::temp!(t_416, AssertHelper);
                    Message::ctor(t_414.p());
                    let a_415 = t_414.live() as *const Message;
                    AssertHelper::ctor(
                        t_416.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        667,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_416.live(), a_415);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_113 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_417, Message);
                    rt::temp!(t_419, AssertHelper);
                    Message::ctor(t_417.p());
                    let a_418 = t_417.live() as *const Message;
                    AssertHelper::ctor(
                        t_419.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        668,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_419.live(), a_418);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_114 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_420, Message);
                    rt::temp!(t_422, AssertHelper);
                    Message::ctor(t_420.p());
                    let a_421 = t_420.live() as *const Message;
                    AssertHelper::ctor(
                        t_422.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_422.live(), a_421);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_423, Message);
                    rt::temp!(t_426, basic_string<i8>);
                    rt::temp!(t_425, AssertHelper);
                    Message::ctor(t_423.p());
                    let a_424 = t_423.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_425.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        670,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_426.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_426.live()
                        }),
                    );
                    AssertHelper::op_assign(t_425.live(), a_424);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_inc(iterator);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(!BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_427, Message);
                    rt::temp!(t_430, basic_string<i8>);
                    rt::temp!(t_429, AssertHelper);
                    Message::ctor(t_427.p());
                    let a_428 = t_427.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_429.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        672,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_430.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_430.live()
                        }),
                    );
                    AssertHelper::op_assign(t_429.live(), a_428);
                }
                return;
            }
        }
    }
}

pub static BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_test_info_() {
    *BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_da9d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeArrayRandomIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratesBytecodeArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    422,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayRandomIteratorTest(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                422,
            ),
            unique_ptr_da9d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test>,
                >(TestFactoryImpl::<
                    BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test,
                >::internal_new_58840());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTest_IteratesBytecodeArray_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::dtor(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test {
    pub base: BytecodeArrayRandomIteratorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test),
    pub Setup: unsafe fn(
        *mut BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_vtable {
        destroy: BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::ctor(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec, FeedbackVectorSpec);
        FeedbackVectorSpec::ctor(
            feedback_spec,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        rt::local!(builder, BytecodeArrayBuilder);
        BytecodeArrayBuilder::ctor(
            builder,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            3,
            17,
            feedback_spec,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
        let _builder = rt::guard(builder);
        rt::local!(ast_factory, AstValueFactory);
        AstValueFactory::ctor(
            ast_factory,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Isolate::ast_string_constants(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
            HashSeed::new_Isolate_ptr(WithInternalIsolateMixin::<TestWithIsolate>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(this as *const WithInternalIsolateMixin<TestWithIsolate>)),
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
        let feedback_slot = FeedbackVectorSpec::AddLoadICSlot(feedback_spec).ToInt() as u32;
        BytecodeArrayBuilder::Return(BytecodeArrayBuilder::Debugger(BytecodeArrayBuilder::CallRuntime_Register(BytecodeArrayBuilder::ForInPrepare(BytecodeArrayBuilder::CallRuntimeForPair(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadNamedProperty(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::BinaryOperation(BytecodeArrayBuilder::LoadAccumulatorWithRegister(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral_Tagged_Smi(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(BytecodeArrayBuilder::StoreAccumulatorInRegister(BytecodeArrayBuilder::LoadLiteral(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), Token::kAdd, reg_0, kFeedbackIsEmbedded), reg_16), reg_16, name, feedback_slot as i32), Token::kAdd, reg_0, kFeedbackIsEmbedded), param), Runtime::kLoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), Runtime::kLoadIC_Miss, reg_0)));
        // Test iterator sees the expected output from the builder.
        AstValueFactory::Internalize_Isolate(
            ast_factory,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        let bytecodeArray = BytecodeArrayBuilder::ToBytecodeArray_Isolate(
            builder,
            WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                this as *const WithInternalIsolateMixin<TestWithIsolate>,
            ),
        );
        rt::local!(iterator, BytecodeArrayRandomIterator);
        BytecodeArrayRandomIterator::ctor(
            iterator,
            bytecodeArray,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _iterator = rt::guard(iterator);
        let kPrefixByteSize: i32 = 1;
        let mut offset = BytecodeArray::length(bytecodeArray.internal_op_arrow_const_e867b().op_arrow());
        BytecodeArrayRandomIterator::GoToEnd(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kReturn, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kReturn,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        728,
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
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        730,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        731,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        732,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kDebugger, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kDebugger".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kDebugger,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"19".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &19,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        737,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        738,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        739,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        740,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kCallRuntime, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntime".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kCallRuntime,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"18".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &18,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        745,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        747,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FunctionId_FunctionId(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadIC_Miss".as_ptr(),
                &BytecodeArrayIterator::GetRuntimeIdOperand(iterator as *const BytecodeArrayIterator, 0),
                &Runtime::kLoadIC_Miss,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_45, Message);
                    rt::temp!(t_47, AssertHelper);
                    Message::ctor(t_45.p());
                    let a_46 = t_45.live() as *const Message;
                    AssertHelper::ctor(
                        t_47.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        748,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 1).index(),
                &reg_0.index(),
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        749,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterCountOperand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_51, Message);
                    rt::temp!(t_53, AssertHelper);
                    Message::ctor(t_51.p());
                    let a_52 = t_51.live() as *const Message;
                    AssertHelper::ctor(
                        t_53.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_53.live(), a_52);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_54, Message);
                    rt::temp!(t_57, basic_string<i8>);
                    rt::temp!(t_56, AssertHelper);
                    Message::ctor(t_54.p());
                    let a_55 = t_54.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_56.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        751,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_57.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_57.live()
                        }),
                    );
                    AssertHelper::op_assign(t_56.live(), a_55);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kForInPrepare, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kForInPrepare".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kForInPrepare,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_58, Message);
                    rt::temp!(t_60, AssertHelper);
                    Message::ctor(t_58.p());
                    let a_59 = t_58.live() as *const Message;
                    AssertHelper::ctor(
                        t_60.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_60.live(), a_59);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"17".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &17,
            );
            let _gtest_ar_17 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_61, Message);
                    rt::temp!(t_63, AssertHelper);
                    Message::ctor(t_61.p());
                    let a_62 = t_61.live() as *const Message;
                    AssertHelper::ctor(
                        t_63.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        756,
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
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_18 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_64, Message);
                    rt::temp!(t_66, AssertHelper);
                    Message::ctor(t_64.p());
                    let a_65 = t_64.live() as *const Message;
                    AssertHelper::ctor(
                        t_66.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        757,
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
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_19 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_67, Message);
                    rt::temp!(t_69, AssertHelper);
                    Message::ctor(t_67.p());
                    let a_68 = t_67.live() as *const Message;
                    AssertHelper::ctor(
                        t_69.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        758,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_69.live(), a_68);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_20 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_70, Message);
                    rt::temp!(t_72, AssertHelper);
                    Message::ctor(t_70.p());
                    let a_71 = t_70.live() as *const Message;
                    AssertHelper::ctor(
                        t_72.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        759,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_72.live(), a_71);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"3u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &3,
            );
            let _gtest_ar_21 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_73, Message);
                    rt::temp!(t_75, AssertHelper);
                    Message::ctor(t_73.p());
                    let a_74 = t_73.live() as *const Message;
                    AssertHelper::ctor(
                        t_75.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        760,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_75.live(), a_74);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(1)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator as *const BytecodeArrayIterator, 1),
                &raw const feedback_slot,
            );
            let _gtest_ar_22 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_76, Message);
                    rt::temp!(t_78, AssertHelper);
                    Message::ctor(t_76.p());
                    let a_77 = t_76.live() as *const Message;
                    AssertHelper::ctor(
                        t_78.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        761,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_78.live(), a_77);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_79, Message);
                    rt::temp!(t_82, basic_string<i8>);
                    rt::temp!(t_81, AssertHelper);
                    Message::ctor(t_79.p());
                    let a_80 = t_79.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_81.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        762,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_82.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_82.live()
                        }),
                    );
                    AssertHelper::op_assign(t_81.live(), a_80);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kCallRuntimeForPair, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kCallRuntimeForPair,
            );
            let _gtest_ar_23 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_83, Message);
                    rt::temp!(t_85, AssertHelper);
                    Message::ctor(t_83.p());
                    let a_84 = t_83.live() as *const Message;
                    AssertHelper::ctor(
                        t_85.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        767,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_85.live(), a_84);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"16".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &16,
            );
            let _gtest_ar_24 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_86, Message);
                    rt::temp!(t_88, AssertHelper);
                    Message::ctor(t_86.p());
                    let a_87 = t_86.live() as *const Message;
                    AssertHelper::ctor(
                        t_88.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        768,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_88.live(), a_87);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_25 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_89, Message);
                    rt::temp!(t_91, AssertHelper);
                    Message::ctor(t_89.p());
                    let a_90 = t_89.live() as *const Message;
                    AssertHelper::ctor(
                        t_91.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        769,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_91.live(), a_90);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_26 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_92, Message);
                    rt::temp!(t_94, AssertHelper);
                    Message::ctor(t_92.p());
                    let a_93 = t_92.live() as *const Message;
                    AssertHelper::ctor(
                        t_94.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        770,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_94.live(), a_93);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_FunctionId_FunctionId(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadLookupSlotForCall".as_ptr(),
                &BytecodeArrayIterator::GetRuntimeIdOperand(iterator as *const BytecodeArrayIterator, 0),
                &Runtime::kLoadLookupSlotForCall,
            );
            let _gtest_ar_27 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_95, Message);
                    rt::temp!(t_97, AssertHelper);
                    Message::ctor(t_95.p());
                    let a_96 = t_95.live() as *const Message;
                    AssertHelper::ctor(
                        t_97.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_97.live(), a_96);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 1).index(),
                &param.index(),
            );
            let _gtest_ar_28 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_98, Message);
                    rt::temp!(t_100, AssertHelper);
                    Message::ctor(t_98.p());
                    let a_99 = t_98.live() as *const Message;
                    AssertHelper::ctor(
                        t_100.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        772,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_100.live(), a_99);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(1)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 1),
                &1,
            );
            let _gtest_ar_29 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_101, Message);
                    rt::temp!(t_103, AssertHelper);
                    Message::ctor(t_101.p());
                    let a_102 = t_101.live() as *const Message;
                    AssertHelper::ctor(
                        t_103.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        773,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_103.live(), a_102);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterCountOperand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
            let _gtest_ar_30 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_104, Message);
                    rt::temp!(t_106, AssertHelper);
                    Message::ctor(t_104.p());
                    let a_105 = t_104.live() as *const Message;
                    AssertHelper::ctor(
                        t_106.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        774,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_106.live(), a_105);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(3).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 3).index(),
                &reg_0.index(),
            );
            let _gtest_ar_31 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_107, Message);
                    rt::temp!(t_109, AssertHelper);
                    Message::ctor(t_107.p());
                    let a_108 = t_107.live() as *const Message;
                    AssertHelper::ctor(
                        t_109.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        775,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_109.live(), a_108);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(3)".as_ptr(),
                c"2u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 3),
                &2,
            );
            let _gtest_ar_32 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_110, Message);
                    rt::temp!(t_112, AssertHelper);
                    Message::ctor(t_110.p());
                    let a_111 = t_110.live() as *const Message;
                    AssertHelper::ctor(
                        t_112.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_112.live(), a_111);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_113, Message);
                    rt::temp!(t_116, basic_string<i8>);
                    rt::temp!(t_115, AssertHelper);
                    Message::ctor(t_113.p());
                    let a_114 = t_113.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_115.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        777,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_116.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_116.live()
                        }),
                    );
                    AssertHelper::op_assign(t_115.live(), a_114);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar,
            );
            let _gtest_ar_33 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_117, Message);
                    rt::temp!(t_119, AssertHelper);
                    Message::ctor(t_117.p());
                    let a_118 = t_117.live() as *const Message;
                    AssertHelper::ctor(
                        t_119.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        781,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_119.live(), a_118);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"15".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &15,
            );
            let _gtest_ar_34 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_120, Message);
                    rt::temp!(t_122, AssertHelper);
                    Message::ctor(t_120.p());
                    let a_121 = t_120.live() as *const Message;
                    AssertHelper::ctor(
                        t_122.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        782,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_122.live(), a_121);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_35 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_123, Message);
                    rt::temp!(t_125, AssertHelper);
                    Message::ctor(t_123.p());
                    let a_124 = t_123.live() as *const Message;
                    AssertHelper::ctor(
                        t_125.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        783,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_125.live(), a_124);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_36 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_126, Message);
                    rt::temp!(t_128, AssertHelper);
                    Message::ctor(t_126.p());
                    let a_127 = t_126.live() as *const Message;
                    AssertHelper::ctor(
                        t_128.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        784,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_128.live(), a_127);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &param.index(),
            );
            let _gtest_ar_37 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_129, Message);
                    rt::temp!(t_131, AssertHelper);
                    Message::ctor(t_129.p());
                    let a_130 = t_129.live() as *const Message;
                    AssertHelper::ctor(
                        t_131.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        785,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_131.live(), a_130);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_38 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_132, Message);
                    rt::temp!(t_134, AssertHelper);
                    Message::ctor(t_132.p());
                    let a_133 = t_132.live() as *const Message;
                    AssertHelper::ctor(
                        t_134.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        786,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_134.live(), a_133);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_135, Message);
                    rt::temp!(t_138, basic_string<i8>);
                    rt::temp!(t_137, AssertHelper);
                    Message::ctor(t_135.p());
                    let a_136 = t_135.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_137.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        787,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_138.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_138.live()
                        }),
                    );
                    AssertHelper::op_assign(t_137.live(), a_136);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kAdd,
            );
            let _gtest_ar_39 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_139, Message);
                    rt::temp!(t_141, AssertHelper);
                    Message::ctor(t_139.p());
                    let a_140 = t_139.live() as *const Message;
                    AssertHelper::ctor(
                        t_141.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        791,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_141.live(), a_140);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"14".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &14,
            );
            let _gtest_ar_40 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_142, Message);
                    rt::temp!(t_144, AssertHelper);
                    Message::ctor(t_142.p());
                    let a_143 = t_142.live() as *const Message;
                    AssertHelper::ctor(
                        t_144.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        792,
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
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_41 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_145, Message);
                    rt::temp!(t_147, AssertHelper);
                    Message::ctor(t_145.p());
                    let a_146 = t_145.live() as *const Message;
                    AssertHelper::ctor(
                        t_147.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        793,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_147.live(), a_146);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_42 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_148, Message);
                    rt::temp!(t_150, AssertHelper);
                    Message::ctor(t_148.p());
                    let a_149 = t_148.live() as *const Message;
                    AssertHelper::ctor(
                        t_150.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        794,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_150.live(), a_149);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_43 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_151, Message);
                    rt::temp!(t_153, AssertHelper);
                    Message::ctor(t_151.p());
                    let a_152 = t_151.live() as *const Message;
                    AssertHelper::ctor(
                        t_153.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        795,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_153.live(), a_152);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_44 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_154, Message);
                    rt::temp!(t_156, AssertHelper);
                    Message::ctor(t_154.p());
                    let a_155 = t_154.live() as *const Message;
                    AssertHelper::ctor(
                        t_156.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_156.live(), a_155);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_157, Message);
                    rt::temp!(t_160, basic_string<i8>);
                    rt::temp!(t_159, AssertHelper);
                    Message::ctor(t_157.p());
                    let a_158 = t_157.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_159.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        797,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_160.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_160.live()
                        }),
                    );
                    AssertHelper::op_assign(t_159.live(), a_158);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kGetNamedProperty, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kGetNamedProperty,
            );
            let _gtest_ar_45 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_161, Message);
                    rt::temp!(t_163, AssertHelper);
                    Message::ctor(t_161.p());
                    let a_162 = t_161.live() as *const Message;
                    AssertHelper::ctor(
                        t_163.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_163.live(), a_162);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"13".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &13,
            );
            let _gtest_ar_46 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_164, Message);
                    rt::temp!(t_166, AssertHelper);
                    Message::ctor(t_164.p());
                    let a_165 = t_164.live() as *const Message;
                    AssertHelper::ctor(
                        t_166.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        802,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_166.live(), a_165);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_47 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_167, Message);
                    rt::temp!(t_169, AssertHelper);
                    Message::ctor(t_167.p());
                    let a_168 = t_167.live() as *const Message;
                    AssertHelper::ctor(
                        t_169.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        803,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_169.live(), a_168);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_48 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_170, Message);
                    rt::temp!(t_172, AssertHelper);
                    Message::ctor(t_170.p());
                    let a_171 = t_170.live() as *const Message;
                    AssertHelper::ctor(
                        t_172.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_172.live(), a_171);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_49 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_173, Message);
                    rt::temp!(t_175, AssertHelper);
                    Message::ctor(t_173.p());
                    let a_174 = t_173.live() as *const Message;
                    AssertHelper::ctor(
                        t_175.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        805,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_175.live(), a_174);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetConstantPoolIndexOperand(1)".as_ptr(),
                c"name_index".as_ptr(),
                &BytecodeArrayIterator::GetConstantPoolIndexOperand(iterator as *const BytecodeArrayIterator, 1),
                &raw const name_index,
            );
            let _gtest_ar_50 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_176, Message);
                    rt::temp!(t_178, AssertHelper);
                    Message::ctor(t_176.p());
                    let a_177 = t_176.live() as *const Message;
                    AssertHelper::ctor(
                        t_178.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        806,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_178.live(), a_177);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(2)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::GetFeedbackSlotOperand(iterator as *const BytecodeArrayIterator, 2),
                &raw const feedback_slot,
            );
            let _gtest_ar_51 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_179, Message);
                    rt::temp!(t_181, AssertHelper);
                    Message::ctor(t_179.p());
                    let a_180 = t_179.live() as *const Message;
                    AssertHelper::ctor(
                        t_181.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        807,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_181.live(), a_180);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_182, Message);
                    rt::temp!(t_185, basic_string<i8>);
                    rt::temp!(t_184, AssertHelper);
                    Message::ctor(t_182.p());
                    let a_183 = t_182.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_184.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        808,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_185.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_185.live()
                        }),
                    );
                    AssertHelper::op_assign(t_184.live(), a_183);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar,
            );
            let _gtest_ar_52 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_186, Message);
                    rt::temp!(t_188, AssertHelper);
                    Message::ctor(t_186.p());
                    let a_187 = t_186.live() as *const Message;
                    AssertHelper::ctor(
                        t_188.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_188.live(), a_187);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"12".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &12,
            );
            let _gtest_ar_53 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_189, Message);
                    rt::temp!(t_191, AssertHelper);
                    Message::ctor(t_189.p());
                    let a_190 = t_189.live() as *const Message;
                    AssertHelper::ctor(
                        t_191.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        813,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_191.live(), a_190);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_54 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_192, Message);
                    rt::temp!(t_194, AssertHelper);
                    Message::ctor(t_192.p());
                    let a_193 = t_192.live() as *const Message;
                    AssertHelper::ctor(
                        t_194.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_194.live(), a_193);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_55 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_195, Message);
                    rt::temp!(t_197, AssertHelper);
                    Message::ctor(t_195.p());
                    let a_196 = t_195.live() as *const Message;
                    AssertHelper::ctor(
                        t_197.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_197.live(), a_196);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_56 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_198, Message);
                    rt::temp!(t_200, AssertHelper);
                    Message::ctor(t_198.p());
                    let a_199 = t_198.live() as *const Message;
                    AssertHelper::ctor(
                        t_200.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        816,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_200.live(), a_199);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_57 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_201, Message);
                    rt::temp!(t_203, AssertHelper);
                    Message::ctor(t_201.p());
                    let a_202 = t_201.live() as *const Message;
                    AssertHelper::ctor(
                        t_203.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        817,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_203.live(), a_202);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_204, Message);
                    rt::temp!(t_207, basic_string<i8>);
                    rt::temp!(t_206, AssertHelper);
                    Message::ctor(t_204.p());
                    let a_205 = t_204.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_206.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        818,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_207.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_207.live()
                        }),
                    );
                    AssertHelper::op_assign(t_206.live(), a_205);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kAdd, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kAdd,
            );
            let _gtest_ar_58 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_208, Message);
                    rt::temp!(t_210, AssertHelper);
                    Message::ctor(t_208.p());
                    let a_209 = t_208.live() as *const Message;
                    AssertHelper::ctor(
                        t_210.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        822,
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
                c"iterator.current_index()".as_ptr(),
                c"11".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &11,
            );
            let _gtest_ar_59 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_211, Message);
                    rt::temp!(t_213, AssertHelper);
                    Message::ctor(t_211.p());
                    let a_212 = t_211.live() as *const Message;
                    AssertHelper::ctor(
                        t_213.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        823,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_213.live(), a_212);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_60 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_214, Message);
                    rt::temp!(t_216, AssertHelper);
                    Message::ctor(t_214.p());
                    let a_215 = t_214.live() as *const Message;
                    AssertHelper::ctor(
                        t_216.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        824,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_216.live(), a_215);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_61 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_217, Message);
                    rt::temp!(t_219, AssertHelper);
                    Message::ctor(t_217.p());
                    let a_218 = t_217.live() as *const Message;
                    AssertHelper::ctor(
                        t_219.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        825,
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
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_62 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_220, Message);
                    rt::temp!(t_222, AssertHelper);
                    Message::ctor(t_220.p());
                    let a_221 = t_220.live() as *const Message;
                    AssertHelper::ctor(
                        t_222.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        826,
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
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_63 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_223, Message);
                    rt::temp!(t_225, AssertHelper);
                    Message::ctor(t_223.p());
                    let a_224 = t_223.live() as *const Message;
                    AssertHelper::ctor(
                        t_225.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        827,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_225.live(), a_224);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_226, Message);
                    rt::temp!(t_229, basic_string<i8>);
                    rt::temp!(t_228, AssertHelper);
                    Message::ctor(t_226.p());
                    let a_227 = t_226.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_228.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_229.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_229.live()
                        }),
                    );
                    AssertHelper::op_assign(t_228.live(), a_227);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kLdar, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdar,
            );
            let _gtest_ar_64 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_230, Message);
                    rt::temp!(t_232, AssertHelper);
                    Message::ctor(t_230.p());
                    let a_231 = t_230.live() as *const Message;
                    AssertHelper::ctor(
                        t_232.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        832,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_232.live(), a_231);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"10".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &10,
            );
            let _gtest_ar_65 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_233, Message);
                    rt::temp!(t_235, AssertHelper);
                    Message::ctor(t_233.p());
                    let a_234 = t_233.live() as *const Message;
                    AssertHelper::ctor(
                        t_235.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_235.live(), a_234);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_66 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_236, Message);
                    rt::temp!(t_238, AssertHelper);
                    Message::ctor(t_236.p());
                    let a_237 = t_236.live() as *const Message;
                    AssertHelper::ctor(
                        t_238.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        834,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_238.live(), a_237);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_67 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_239, Message);
                    rt::temp!(t_241, AssertHelper);
                    Message::ctor(t_239.p());
                    let a_240 = t_239.live() as *const Message;
                    AssertHelper::ctor(
                        t_241.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        835,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_241.live(), a_240);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
            let _gtest_ar_68 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_242, Message);
                    rt::temp!(t_244, AssertHelper);
                    Message::ctor(t_242.p());
                    let a_243 = t_242.live() as *const Message;
                    AssertHelper::ctor(
                        t_244.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        836,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_244.live(), a_243);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_245, Message);
                    rt::temp!(t_248, basic_string<i8>);
                    rt::temp!(t_247, AssertHelper);
                    Message::ctor(t_245.p());
                    let a_246 = t_245.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_247.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        837,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_248.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_248.live()
                        }),
                    );
                    AssertHelper::op_assign(t_247.live(), a_246);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar,
            );
            let _gtest_ar_69 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_249, Message);
                    rt::temp!(t_251, AssertHelper);
                    Message::ctor(t_249.p());
                    let a_250 = t_249.live() as *const Message;
                    AssertHelper::ctor(
                        t_251.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        841,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_251.live(), a_250);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"9".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &9,
            );
            let _gtest_ar_70 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_252, Message);
                    rt::temp!(t_254, AssertHelper);
                    Message::ctor(t_252.p());
                    let a_253 = t_252.live() as *const Message;
                    AssertHelper::ctor(
                        t_254.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        842,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_254.live(), a_253);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_71 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_255, Message);
                    rt::temp!(t_257, AssertHelper);
                    Message::ctor(t_255.p());
                    let a_256 = t_255.live() as *const Message;
                    AssertHelper::ctor(
                        t_257.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        843,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_257.live(), a_256);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_72 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_258, Message);
                    rt::temp!(t_260, AssertHelper);
                    Message::ctor(t_258.p());
                    let a_259 = t_258.live() as *const Message;
                    AssertHelper::ctor(
                        t_260.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_260.live(), a_259);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
            let _gtest_ar_73 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_261, Message);
                    rt::temp!(t_263, AssertHelper);
                    Message::ctor(t_261.p());
                    let a_262 = t_261.live() as *const Message;
                    AssertHelper::ctor(
                        t_263.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        845,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_263.live(), a_262);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::GetRegisterOperandRange(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
            let _gtest_ar_74 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_264, Message);
                    rt::temp!(t_266, AssertHelper);
                    Message::ctor(t_264.p());
                    let a_265 = t_264.live() as *const Message;
                    AssertHelper::ctor(
                        t_266.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_266.live(), a_265);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_267, Message);
                    rt::temp!(t_270, basic_string<i8>);
                    rt::temp!(t_269, AssertHelper);
                    Message::ctor(t_267.p());
                    let a_268 = t_267.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_269.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        847,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_270.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_270.live()
                        }),
                    );
                    AssertHelper::op_assign(t_269.live(), a_268);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset
            .wrapping_sub(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kQuadruple).wrapping_add(kPrefixByteSize));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaSmi,
            );
            let _gtest_ar_75 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_271, Message);
                    rt::temp!(t_273, AssertHelper);
                    Message::ctor(t_271.p());
                    let a_272 = t_271.live() as *const Message;
                    AssertHelper::ctor(
                        t_273.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        852,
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
                c"iterator.current_index()".as_ptr(),
                c"8".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &8,
            );
            let _gtest_ar_76 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_274, Message);
                    rt::temp!(t_276, AssertHelper);
                    Message::ctor(t_274.p());
                    let a_275 = t_274.live() as *const Message;
                    AssertHelper::ctor(
                        t_276.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        853,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_276.live(), a_275);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_77 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_277, Message);
                    rt::temp!(t_279, AssertHelper);
                    Message::ctor(t_277.p());
                    let a_278 = t_277.live() as *const Message;
                    AssertHelper::ctor(
                        t_279.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_279.live(), a_278);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kQuadruple".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kQuadruple,
            );
            let _gtest_ar_78 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_280, Message);
                    rt::temp!(t_282, AssertHelper);
                    Message::ctor(t_280.p());
                    let a_281 = t_280.live() as *const Message;
                    AssertHelper::ctor(
                        t_282.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        855,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_282.live(), a_281);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Smi(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_1".as_ptr(),
                &Smi::FromInt(BytecodeArrayIterator::GetImmediateOperand(iterator as *const BytecodeArrayIterator, 0)),
                &raw const smi_1,
            );
            let _gtest_ar_79 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_283, Message);
                    rt::temp!(t_285, AssertHelper);
                    Message::ctor(t_283.p());
                    let a_284 = t_283.live() as *const Message;
                    AssertHelper::ctor(
                        t_285.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        856,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_285.live(), a_284);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_286, Message);
                    rt::temp!(t_289, basic_string<i8>);
                    rt::temp!(t_288, AssertHelper);
                    Message::ctor(t_286.p());
                    let a_287 = t_286.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_288.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        857,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_289.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_289.live()
                        }),
                    );
                    AssertHelper::op_assign(t_288.live(), a_287);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_80 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_290, Message);
                    rt::temp!(t_292, AssertHelper);
                    Message::ctor(t_290.p());
                    let a_291 = t_290.live() as *const Message;
                    AssertHelper::ctor(
                        t_292.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        861,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_292.live(), a_291);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"7".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &7,
            );
            let _gtest_ar_81 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_293, Message);
                    rt::temp!(t_295, AssertHelper);
                    Message::ctor(t_293.p());
                    let a_294 = t_293.live() as *const Message;
                    AssertHelper::ctor(
                        t_295.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        862,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_295.live(), a_294);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_82 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_296, Message);
                    rt::temp!(t_298, AssertHelper);
                    Message::ctor(t_296.p());
                    let a_297 = t_296.live() as *const Message;
                    AssertHelper::ctor(
                        t_298.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        863,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_298.live(), a_297);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_83 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_299, Message);
                    rt::temp!(t_301, AssertHelper);
                    Message::ctor(t_299.p());
                    let a_300 = t_299.live() as *const Message;
                    AssertHelper::ctor(
                        t_301.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        864,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_301.live(), a_300);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_302, Message);
                    rt::temp!(t_305, basic_string<i8>);
                    rt::temp!(t_304, AssertHelper);
                    Message::ctor(t_302.p());
                    let a_303 = t_302.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_304.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        865,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_305.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_305.live()
                        }),
                    );
                    AssertHelper::op_assign(t_304.live(), a_303);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kLdaSmi, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaSmi,
            );
            let _gtest_ar_84 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_306, Message);
                    rt::temp!(t_308, AssertHelper);
                    Message::ctor(t_306.p());
                    let a_307 = t_306.live() as *const Message;
                    AssertHelper::ctor(
                        t_308.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        869,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_308.live(), a_307);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"6".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &6,
            );
            let _gtest_ar_85 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_309, Message);
                    rt::temp!(t_311, AssertHelper);
                    Message::ctor(t_309.p());
                    let a_310 = t_309.live() as *const Message;
                    AssertHelper::ctor(
                        t_311.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_311.live(), a_310);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_86 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_312, Message);
                    rt::temp!(t_314, AssertHelper);
                    Message::ctor(t_312.p());
                    let a_313 = t_312.live() as *const Message;
                    AssertHelper::ctor(
                        t_314.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_314.live(), a_313);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_87 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_315, Message);
                    rt::temp!(t_317, AssertHelper);
                    Message::ctor(t_315.p());
                    let a_316 = t_315.live() as *const Message;
                    AssertHelper::ctor(
                        t_317.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        872,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_317.live(), a_316);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Tagged_Smi_Tagged_Smi(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_0".as_ptr(),
                &Smi::FromInt(BytecodeArrayIterator::GetImmediateOperand(iterator as *const BytecodeArrayIterator, 0)),
                &raw const smi_0,
            );
            let _gtest_ar_88 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_318, Message);
                    rt::temp!(t_320, AssertHelper);
                    Message::ctor(t_318.p());
                    let a_319 = t_318.live() as *const Message;
                    AssertHelper::ctor(
                        t_320.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        873,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_320.live(), a_319);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_321, Message);
                    rt::temp!(t_324, basic_string<i8>);
                    rt::temp!(t_323, AssertHelper);
                    Message::ctor(t_321.p());
                    let a_322 = t_321.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_323.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        874,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_324.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_324.live()
                        }),
                    );
                    AssertHelper::op_assign(t_323.live(), a_322);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_89 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_325, Message);
                    rt::temp!(t_327, AssertHelper);
                    Message::ctor(t_325.p());
                    let a_326 = t_325.live() as *const Message;
                    AssertHelper::ctor(
                        t_327.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        878,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_327.live(), a_326);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"5".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &5,
            );
            let _gtest_ar_90 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_328, Message);
                    rt::temp!(t_330, AssertHelper);
                    Message::ctor(t_328.p());
                    let a_329 = t_328.live() as *const Message;
                    AssertHelper::ctor(
                        t_330.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        879,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_330.live(), a_329);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_91 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_331, Message);
                    rt::temp!(t_333, AssertHelper);
                    Message::ctor(t_331.p());
                    let a_332 = t_331.live() as *const Message;
                    AssertHelper::ctor(
                        t_333.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        880,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_333.live(), a_332);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_92 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_334, Message);
                    rt::temp!(t_336, AssertHelper);
                    Message::ctor(t_334.p());
                    let a_335 = t_334.live() as *const Message;
                    AssertHelper::ctor(
                        t_336.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        881,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_336.live(), a_335);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_337, Message);
                    rt::temp!(t_340, basic_string<i8>);
                    rt::temp!(t_339, AssertHelper);
                    Message::ctor(t_337.p());
                    let a_338 = t_337.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_339.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        882,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_340.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_340.live()
                        }),
                    );
                    AssertHelper::op_assign(t_339.live(), a_338);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kLdaZero, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaZero".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaZero,
            );
            let _gtest_ar_93 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_341, Message);
                    rt::temp!(t_343, AssertHelper);
                    Message::ctor(t_341.p());
                    let a_342 = t_341.live() as *const Message;
                    AssertHelper::ctor(
                        t_343.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        886,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_343.live(), a_342);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"4".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &4,
            );
            let _gtest_ar_94 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_344, Message);
                    rt::temp!(t_346, AssertHelper);
                    Message::ctor(t_344.p());
                    let a_345 = t_344.live() as *const Message;
                    AssertHelper::ctor(
                        t_346.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        887,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_346.live(), a_345);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_95 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_347, Message);
                    rt::temp!(t_349, AssertHelper);
                    Message::ctor(t_347.p());
                    let a_348 = t_347.live() as *const Message;
                    AssertHelper::ctor(
                        t_349.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        888,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_349.live(), a_348);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_96 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_350, Message);
                    rt::temp!(t_352, AssertHelper);
                    Message::ctor(t_350.p());
                    let a_351 = t_350.live() as *const Message;
                    AssertHelper::ctor(
                        t_352.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        889,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_352.live(), a_351);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_353, Message);
                    rt::temp!(t_356, basic_string<i8>);
                    rt::temp!(t_355, AssertHelper);
                    Message::ctor(t_353.p());
                    let a_354 = t_353.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_355.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        890,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_356.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_356.live()
                        }),
                    );
                    AssertHelper::op_assign(t_355.live(), a_354);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_97 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_357, Message);
                    rt::temp!(t_359, AssertHelper);
                    Message::ctor(t_357.p());
                    let a_358 = t_357.live() as *const Message;
                    AssertHelper::ctor(
                        t_359.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        894,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_359.live(), a_358);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"3".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &3,
            );
            let _gtest_ar_98 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_360, Message);
                    rt::temp!(t_362, AssertHelper);
                    Message::ctor(t_360.p());
                    let a_361 = t_360.live() as *const Message;
                    AssertHelper::ctor(
                        t_362.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        895,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_362.live(), a_361);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_99 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_363, Message);
                    rt::temp!(t_365, AssertHelper);
                    Message::ctor(t_363.p());
                    let a_364 = t_363.live() as *const Message;
                    AssertHelper::ctor(
                        t_365.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        896,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_365.live(), a_364);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_100 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_366, Message);
                    rt::temp!(t_368, AssertHelper);
                    Message::ctor(t_366.p());
                    let a_367 = t_366.live() as *const Message;
                    AssertHelper::ctor(
                        t_368.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        897,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_368.live(), a_367);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_369, Message);
                    rt::temp!(t_372, basic_string<i8>);
                    rt::temp!(t_371, AssertHelper);
                    Message::ctor(t_369.p());
                    let a_370 = t_369.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_371.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        898,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_372.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_372.live()
                        }),
                    );
                    AssertHelper::op_assign(t_371.live(), a_370);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaConstant,
            );
            let _gtest_ar_101 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_373, Message);
                    rt::temp!(t_375, AssertHelper);
                    Message::ctor(t_373.p());
                    let a_374 = t_373.live() as *const Message;
                    AssertHelper::ctor(
                        t_375.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        902,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_375.live(), a_374);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"2".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &2,
            );
            let _gtest_ar_102 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_376, Message);
                    rt::temp!(t_378, AssertHelper);
                    Message::ctor(t_376.p());
                    let a_377 = t_376.live() as *const Message;
                    AssertHelper::ctor(
                        t_378.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        903,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_378.live(), a_377);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_103 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_379, Message);
                    rt::temp!(t_381, AssertHelper);
                    Message::ctor(t_379.p());
                    let a_380 = t_379.live() as *const Message;
                    AssertHelper::ctor(
                        t_381.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        904,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_381.live(), a_380);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_104 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_382, Message);
                    rt::temp!(t_384, AssertHelper);
                    Message::ctor(t_382.p());
                    let a_383 = t_382.live() as *const Message;
                    AssertHelper::ctor(
                        t_384.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        905,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_384.live(), a_383);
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
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<TestWithIsolate>,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_1,
            );
            let _gtest_ar_105 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_385, Message);
                    rt::temp!(t_387, AssertHelper);
                    Message::ctor(t_385.p());
                    let a_386 = t_385.live() as *const Message;
                    AssertHelper::ctor(
                        t_387.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        907,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_387.live(), a_386);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_388, Message);
                    rt::temp!(t_391, basic_string<i8>);
                    rt::temp!(t_390, AssertHelper);
                    Message::ctor(t_388.p());
                    let a_389 = t_388.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_390.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        908,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_391.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_391.live()
                        }),
                    );
                    AssertHelper::op_assign(t_390.live(), a_389);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kStar0, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kStar0,
            );
            let _gtest_ar_106 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_392, Message);
                    rt::temp!(t_394, AssertHelper);
                    Message::ctor(t_392.p());
                    let a_393 = t_392.live() as *const Message;
                    AssertHelper::ctor(
                        t_394.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        912,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_394.live(), a_393);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"1".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &1,
            );
            let _gtest_ar_107 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_395, Message);
                    rt::temp!(t_397, AssertHelper);
                    Message::ctor(t_395.p());
                    let a_396 = t_395.live() as *const Message;
                    AssertHelper::ctor(
                        t_397.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        913,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_397.live(), a_396);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_108 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_398, Message);
                    rt::temp!(t_400, AssertHelper);
                    Message::ctor(t_398.p());
                    let a_399 = t_398.live() as *const Message;
                    AssertHelper::ctor(
                        t_400.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        914,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_400.live(), a_399);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_109 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_401, Message);
                    rt::temp!(t_403, AssertHelper);
                    Message::ctor(t_401.p());
                    let a_402 = t_401.live() as *const Message;
                    AssertHelper::ctor(
                        t_403.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        915,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_403.live(), a_402);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_404, Message);
                    rt::temp!(t_407, basic_string<i8>);
                    rt::temp!(t_406, AssertHelper);
                    Message::ctor(t_404.p());
                    let a_405 = t_404.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_406.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_407.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_407.live()
                        }),
                    );
                    AssertHelper::op_assign(t_406.live(), a_405);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::Size(bytecode::kLdaConstant, operand_scale::kSingle));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_Bytecode_Bytecode(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &bytecode::kLdaConstant,
            );
            let _gtest_ar_110 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_408, Message);
                    rt::temp!(t_410, AssertHelper);
                    Message::ctor(t_408.p());
                    let a_409 = t_408.live() as *const Message;
                    AssertHelper::ctor(
                        t_410.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        920,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_410.live(), a_409);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &0,
            );
            let _gtest_ar_111 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_411, Message);
                    rt::temp!(t_413, AssertHelper);
                    Message::ctor(t_411.p());
                    let a_412 = t_411.live() as *const Message;
                    AssertHelper::ctor(
                        t_413.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        921,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_413.live(), a_412);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
            let _gtest_ar_112 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_414, Message);
                    rt::temp!(t_416, AssertHelper);
                    Message::ctor(t_414.p());
                    let a_415 = t_414.live() as *const Message;
                    AssertHelper::ctor(
                        t_416.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        922,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_416.live(), a_415);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_OperandScale_OperandScale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::kSingle,
            );
            let _gtest_ar_113 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_417, Message);
                    rt::temp!(t_419, AssertHelper);
                    Message::ctor(t_417.p());
                    let a_418 = t_417.live() as *const Message;
                    AssertHelper::ctor(
                        t_419.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        923,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_419.live(), a_418);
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
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<TestWithIsolate>::isolate::<WithDefaultPlatformMixin<Test>, 0>(
                            this as *const WithInternalIsolateMixin<TestWithIsolate>,
                        ),
                    )
                    .internal_op_deref_const_2e33d(),
                ),
                &raw const heap_num_0,
            );
            let _gtest_ar_114 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_420, Message);
                    rt::temp!(t_422, AssertHelper);
                    Message::ctor(t_420.p());
                    let a_421 = t_420.live() as *const Message;
                    AssertHelper::ctor(
                        t_422.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        925,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_422.live(), a_421);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: true,
            };
            let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_423, Message);
                    rt::temp!(t_426, basic_string<i8>);
                    rt::temp!(t_425, AssertHelper);
                    Message::ctor(t_423.p());
                    let a_424 = t_423.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_425.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        926,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_426.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_426.live()
                        }),
                    );
                    AssertHelper::op_assign(t_425.live(), a_424);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::op_dec(iterator);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BytecodeArrayRandomIterator::IsValid(iterator)),
                expected_result: false,
            };
            let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_427, Message);
                    rt::temp!(t_430, basic_string<i8>);
                    rt::temp!(t_429, AssertHelper);
                    Message::ctor(t_427.p());
                    let a_428 = t_427.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_429.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size_: 75,
                            _of: std::marker::PhantomData,
                        },
                        928,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_430.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_430.live()
                        }),
                    );
                    AssertHelper::op_assign(t_429.live(), a_428);
                }
                return;
            }
        }
    }
}

pub static BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_test_info_() {
    *BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_afcd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytecodeArrayRandomIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IteratesBytecodeArrayBackwards".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    675,
                );
                t_2.live()
            },
            GetTypeId_BytecodeArrayRandomIteratorTest(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                675,
            ),
            unique_ptr_afcd::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test>,
                >(TestFactoryImpl::<
                    BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test,
                >::internal_new_3dafd());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTest_IteratesBytecodeArrayBackwards_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::dtor(this as *mut BytecodeArrayRandomIteratorTest);
    }
}
