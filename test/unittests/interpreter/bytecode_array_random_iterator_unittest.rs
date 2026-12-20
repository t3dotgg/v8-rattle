// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc

use crate::lib::memory::{
    UniquePtrBytecodeArrayRandomIteratorTestAccessesFirstTest,
    UniquePtrBytecodeArrayRandomIteratorTestAccessesLastTest,
    UniquePtrBytecodeArrayRandomIteratorTestInvalidAfterEndTest,
    UniquePtrBytecodeArrayRandomIteratorTestInvalidBeforeStartTest,
    UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest,
    UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest,
    UniquePtrBytecodeArrayRandomIteratorTestRandomAccessValidTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::FEEDBACK_IS_EMBEDDED;
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_array_random_iterator::BytecodeArrayRandomIterator;
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::parsing::token::TokenValue;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_array_random_iterator_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeArrayRandomIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTest),
    pub setup: unsafe fn(*mut BytecodeArrayRandomIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_VTABLE: rt::Const<(rt::VTable<BytecodeArrayRandomIteratorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeArrayRandomIteratorTestVtable {
            destroy: BytecodeArrayRandomIteratorTest::destroy,
            delete: |p0| unsafe {
                BytecodeArrayRandomIteratorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestInvalidBeforeStartTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

impl BytecodeArrayRandomIteratorTestInvalidBeforeStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(
            feedback_spec = FeedbackVectorSpec::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::MAX_VALUE as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::from_int(64);
        let smi_1 = Smi::from_int(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let param = Register::from_parameter_index(2);
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_1), reg_1, name, feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                bytecode_array,
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        BytecodeArrayRandomIterator::go_to_start(iterator);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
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
        rt::temp!(t_4, UniquePtrBytecodeArrayRandomIteratorTestInvalidBeforeStartTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayRandomIteratorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InvalidBeforeStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_array_random_iterator_test(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrBytecodeArrayRandomIteratorTestInvalidBeforeStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayRandomIteratorTestInvalidBeforeStartTest>>(TestFactoryImplVtable::<BytecodeArrayRandomIteratorTestInvalidBeforeStartTest>::new_bytecode_array_random_iterator_test_invalid_before_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTestInvalidBeforeStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::construct(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_BEFORE_START_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::destroy(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestInvalidBeforeStartTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidBeforeStartTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidBeforeStartTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidBeforeStartTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidBeforeStartTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidBeforeStartTest),
    pub setup:
        unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidBeforeStartTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_BEFORE_START_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTestInvalidBeforeStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTestInvalidBeforeStartTestVtable {
        destroy: BytecodeArrayRandomIteratorTestInvalidBeforeStartTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTestInvalidBeforeStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayRandomIteratorTestInvalidBeforeStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestInvalidAfterEndTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

impl BytecodeArrayRandomIteratorTestInvalidAfterEndTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(
            feedback_spec = FeedbackVectorSpec::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::MAX_VALUE as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::from_int(64);
        let smi_1 = Smi::from_int(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let param = Register::from_parameter_index(2);
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_1), reg_1, name, feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                bytecode_array,
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        BytecodeArrayRandomIterator::go_to_end(iterator);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::inc(iterator);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        127,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_AFTER_END_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_invalid_after_end_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_AFTER_END_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayRandomIteratorTestInvalidAfterEndTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayRandomIteratorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"InvalidAfterEnd".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_array_random_iterator_test(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrBytecodeArrayRandomIteratorTestInvalidAfterEndTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayRandomIteratorTestInvalidAfterEndTest>>(TestFactoryImplVtable::<BytecodeArrayRandomIteratorTestInvalidAfterEndTest>::new_bytecode_array_random_iterator_test_invalid_after_end_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTestInvalidAfterEndTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::construct(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_AFTER_END_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::destroy(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestInvalidAfterEndTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidAfterEndTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidAfterEndTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidAfterEndTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidAfterEndTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidAfterEndTest),
    pub setup: unsafe fn(*mut BytecodeArrayRandomIteratorTestInvalidAfterEndTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_AFTER_END_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTestInvalidAfterEndTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTestInvalidAfterEndTestVtable {
        destroy: BytecodeArrayRandomIteratorTestInvalidAfterEndTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTestInvalidAfterEndTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayRandomIteratorTestInvalidAfterEndTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestAccessesFirstTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

impl BytecodeArrayRandomIteratorTestAccessesFirstTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(
            feedback_spec = FeedbackVectorSpec::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::MAX_VALUE as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::from_int(64);
        let smi_1 = Smi::from_int(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let param = Register::from_parameter_index(2);
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_1), reg_1, name, feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                bytecode_array,
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        BytecodeArrayRandomIterator::go_to_start(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaConstant,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_0".as_ptr(),
                &Object::number_value_object(
                    BytecodeArrayIterator::get_constant_for_operand(
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )
                    .deref_object(),
                ),
                &raw const heap_num_0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        183,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        184,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_FIRST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_accesses_first_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_FIRST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayRandomIteratorTestAccessesFirstTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayRandomIteratorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AccessesFirst".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_array_random_iterator_test(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                130,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                130,
            ),
            UniquePtrBytecodeArrayRandomIteratorTestAccessesFirstTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayRandomIteratorTestAccessesFirstTest>>(TestFactoryImplVtable::<BytecodeArrayRandomIteratorTestAccessesFirstTest>::new_bytecode_array_random_iterator_test_accesses_first_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTestAccessesFirstTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::construct(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_FIRST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::destroy(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestAccessesFirstTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesFirstTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesFirstTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesFirstTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesFirstTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesFirstTest),
    pub setup: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesFirstTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_FIRST_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTestAccessesFirstTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTestAccessesFirstTestVtable {
        destroy: BytecodeArrayRandomIteratorTestAccessesFirstTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTestAccessesFirstTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayRandomIteratorTestAccessesFirstTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestAccessesLastTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

impl BytecodeArrayRandomIteratorTestAccessesLastTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(
            feedback_spec = FeedbackVectorSpec::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::MAX_VALUE as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::from_int(64);
        let smi_1 = Smi::from_int(-65536);
        let reg_0 = Register::new(0);
        let reg_1 = Register::new(1);
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let param = Register::from_parameter_index(2);
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"abc".as_ptr());
        let feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_1), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_1), reg_1, name, feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)));
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                bytecode_array,
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        BytecodeArrayRandomIterator::go_to_end(iterator);
        let offset = BytecodeArray::length(bytecode_array.arrow().arrow())
            .wrapping_sub(Bytecodes::size(Bytecode::Return, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Return,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        241,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_LAST_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_accesses_last_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_LAST_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayRandomIteratorTestAccessesLastTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayRandomIteratorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"AccessesLast".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_array_random_iterator_test(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                187,
            ),
            UniquePtrBytecodeArrayRandomIteratorTestAccessesLastTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayRandomIteratorTestAccessesLastTest>>(TestFactoryImplVtable::<BytecodeArrayRandomIteratorTestAccessesLastTest>::new_bytecode_array_random_iterator_test_accesses_last_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTestAccessesLastTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::construct(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_LAST_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::destroy(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestAccessesLastTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesLastTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesLastTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesLastTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesLastTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesLastTest),
    pub setup: unsafe fn(*mut BytecodeArrayRandomIteratorTestAccessesLastTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_LAST_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTestAccessesLastTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTestAccessesLastTestVtable {
        destroy: BytecodeArrayRandomIteratorTestAccessesLastTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTestAccessesLastTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayRandomIteratorTestAccessesLastTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestRandomAccessValidTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

impl BytecodeArrayRandomIteratorTestRandomAccessValidTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(
            feedback_spec = FeedbackVectorSpec::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                3,
                17,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::MAX_VALUE as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::from_int(64);
        let smi_1 = Smi::from_int(-65536);
        let reg_0 = Register::new(0);
        let reg_16 = Register::new(16); // Something not eligible for short Star.
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let param = Register::from_parameter_index(2);
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"abc".as_ptr());
        let name_index: u32 = 2;
        let feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_16), reg_16, name, feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)));
        // Test iterator sees the expected output from the builder.
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    )
                ),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let prefix_byte_size: i32 = 1;
        BytecodeArrayRandomIterator::go_to_index(iterator, 11);
        let mut offset = Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE);
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset
            .wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Add,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        308,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"11".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &11,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        309,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        311,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        312,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        313,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        314,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::go_to_index(iterator, 2);
        offset = Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE);
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaConstant,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"2".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &2,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_1".as_ptr(),
                &Object::number_value_object(
                    BytecodeArrayIterator::get_constant_for_operand(
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )
                    .deref_object(),
                ),
                &raw const heap_num_1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        326,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::go_to_index(iterator, 16);
        offset = Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE);
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset
            .wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::CallRuntimeForPair,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        347,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"16".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &16,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        348,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        350,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<FunctionId, FunctionId>(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadLookupSlotForCall".as_ptr(),
                &BytecodeArrayIterator::get_runtime_id_operand(iterator as *const BytecodeArrayIterator, 0),
                &FunctionId::LoadLookupSlotForCall,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 1).index(),
                &param.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(1)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 1),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        353,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_count_operand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        354,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(3).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 3).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        355,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(3)".as_ptr(),
                c"2u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 3),
                &2,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        356,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        357,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::sub_assign(iterator, 3);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::GetNamedProperty,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        364,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"13".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &13,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        365,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        366,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        367,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        368,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetConstantPoolIndexOperand(1)".as_ptr(),
                c"name_index".as_ptr(),
                &BytecodeArrayIterator::get_constant_pool_index_operand(iterator as *const BytecodeArrayIterator, 1),
                &raw const name_index,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        369,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(2)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator as *const BytecodeArrayIterator, 2),
                &raw const feedback_slot,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        370,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        371,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::add_assign(iterator, 2);
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        377,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"15".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &15,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        378,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        379,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        380,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &param.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        381,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        382,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        383,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::go_to_index(iterator, 20);
        offset = Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE);
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        offset = offset
            .wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntimeForPair, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::ForInPrepare, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntime, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Debugger, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Return,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        409,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        410,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        411,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        412,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        413,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::go_to_index(iterator, 22);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        416,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        BytecodeArrayRandomIterator::go_to_index(iterator, -5);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        419,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_RANDOM_ACCESS_VALID_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_random_access_valid_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_RANDOM_ACCESS_VALID_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayRandomIteratorTestRandomAccessValidTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayRandomIteratorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"RandomAccessValid".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_array_random_iterator_test(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrBytecodeArrayRandomIteratorTestRandomAccessValidTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayRandomIteratorTestRandomAccessValidTest>>(TestFactoryImplVtable::<BytecodeArrayRandomIteratorTestRandomAccessValidTest>::new_bytecode_array_random_iterator_test_random_access_valid_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTestRandomAccessValidTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::construct(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_RANDOM_ACCESS_VALID_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::destroy(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestRandomAccessValidTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTestRandomAccessValidTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTestRandomAccessValidTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTestRandomAccessValidTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTestRandomAccessValidTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTestRandomAccessValidTest),
    pub setup:
        unsafe fn(*mut BytecodeArrayRandomIteratorTestRandomAccessValidTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_RANDOM_ACCESS_VALID_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTestRandomAccessValidTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTestRandomAccessValidTestVtable {
        destroy: BytecodeArrayRandomIteratorTestRandomAccessValidTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTestRandomAccessValidTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayRandomIteratorTestRandomAccessValidTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(
            feedback_spec = FeedbackVectorSpec::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                3,
                17,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::MAX_VALUE as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::from_int(64);
        let smi_1 = Smi::from_int(-65536);
        let reg_0 = Register::new(0);
        let reg_16 = Register::new(16); // Something not eligible for short Star.
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let param = Register::from_parameter_index(2);
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"abc".as_ptr());
        let name_index: u32 = 2;
        let feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_16), reg_16, name, feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)));
        // Test iterator sees the expected output from the builder.
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
                    builder,
                    WithInternalIsolateMixin::<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >::isolate(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >
                    )
                ),
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let prefix_byte_size: i32 = 1;
        let mut offset: i32 = 0;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaConstant,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        472,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        473,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        474,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        475,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_0".as_ptr(),
                &Object::number_value_object(
                    BytecodeArrayIterator::get_constant_for_operand(
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )
                    .deref_object(),
                ),
                &raw const heap_num_0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        477,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        478,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        482,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"1".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        483,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        484,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        485,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        486,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaConstant,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        490,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"2".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &2,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        491,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        492,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        493,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_1".as_ptr(),
                &Object::number_value_object(
                    BytecodeArrayIterator::get_constant_for_operand(
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )
                    .deref_object(),
                ),
                &raw const heap_num_1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        495,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        496,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        500,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"3".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &3,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        501,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        502,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        503,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        504,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaZero".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaZero,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        508,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"4".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &4,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        509,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        511,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        512,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        516,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"5".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &5,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        517,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        518,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        519,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        520,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaSmi,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        524,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"6".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &6,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        525,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        526,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        527,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedSmi, TaggedSmi>(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_0".as_ptr(),
                &Smi::from_int(BytecodeArrayIterator::get_immediate_operand(
                    iterator as *const BytecodeArrayIterator,
                    0,
                )),
                &raw const smi_0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        528,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        529,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        533,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"7".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &7,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        534,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        535,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        536,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        537,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaSmi,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        541,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"8".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &8,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        542,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        543,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kQuadruple".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::QUADRUPLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        544,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedSmi, TaggedSmi>(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_1".as_ptr(),
                &Smi::from_int(BytecodeArrayIterator::get_immediate_operand(
                    iterator as *const BytecodeArrayIterator,
                    0,
                )),
                &raw const smi_1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        545,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        546,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset
            .wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        551,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"9".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &9,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        552,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        553,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        554,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        555,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        556,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        557,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Ldar,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        561,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"10".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &10,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        562,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        563,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        564,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        565,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        566,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Add,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        570,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"11".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &11,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        571,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        572,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        573,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        574,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        575,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        576,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        580,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"12".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &12,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        581,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        582,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        583,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        584,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        585,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        586,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::GetNamedProperty,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        590,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"13".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &13,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        591,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        592,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        593,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        594,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetConstantPoolIndexOperand(1)".as_ptr(),
                c"name_index".as_ptr(),
                &BytecodeArrayIterator::get_constant_pool_index_operand(iterator as *const BytecodeArrayIterator, 1),
                &raw const name_index,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        595,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(2)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator as *const BytecodeArrayIterator, 2),
                &raw const feedback_slot,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        596,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        597,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Add,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        601,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"14".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &14,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        602,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        603,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        604,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        605,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        606,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        607,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        611,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"15".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &15,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        612,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        613,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        614,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &param.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        615,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        616,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        617,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::CallRuntimeForPair,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        621,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"16".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &16,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        622,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        623,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        624,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<FunctionId, FunctionId>(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadLookupSlotForCall".as_ptr(),
                &BytecodeArrayIterator::get_runtime_id_operand(iterator as *const BytecodeArrayIterator, 0),
                &FunctionId::LoadLookupSlotForCall,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        625,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 1).index(),
                &param.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        626,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(1)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 1),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        627,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_count_operand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        628,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(3).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 3).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        629,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(3)".as_ptr(),
                c"2u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 3),
                &2,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        630,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        631,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntimeForPair, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kForInPrepare".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::ForInPrepare,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        636,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"17".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &17,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        637,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        638,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        639,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        640,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"3u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &3,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        641,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(1)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator as *const BytecodeArrayIterator, 1),
                &raw const feedback_slot,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        642,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        643,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::ForInPrepare, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntime".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::CallRuntime,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        647,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"18".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &18,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        649,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        650,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<FunctionId, FunctionId>(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadIC_Miss".as_ptr(),
                &BytecodeArrayIterator::get_runtime_id_operand(iterator as *const BytecodeArrayIterator, 0),
                &FunctionId::LoadIC_Miss,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        651,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 1).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        652,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_count_operand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        653,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        654,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntime, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kDebugger".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Debugger,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        658,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"19".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &19,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        659,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        660,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        661,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        662,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Debugger, operand_scale::SINGLE));
        BytecodeArrayRandomIterator::inc(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Return,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        666,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        667,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        668,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        669,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        670,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::inc(iterator);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        672,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"!iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_iterates_bytecode_array_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayRandomIteratorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"IteratesBytecodeArray".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_array_random_iterator_test(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                422,
            ),
            UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest>>(TestFactoryImplVtable::<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest>::new_bytecode_array_random_iterator_test_iterates_bytecode_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::construct(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::destroy(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest),
    pub setup:
        unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTestVtable {
        destroy: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(
            feedback_spec = FeedbackVectorSpec::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                3,
                17,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
                Isolate::ast_string_constants(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                )),
                HashSeed::from_isolate(WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >
                ))
            )
        );
        let heap_num_0: f64 = 2.718;
        let heap_num_1: f64 = 2.0 * Smi::MAX_VALUE as f64;
        let zero = Smi::zero();
        let smi_0 = Smi::from_int(64);
        let smi_1 = Smi::from_int(-65536);
        let reg_0 = Register::new(0);
        let reg_16 = Register::new(16); // Something not eligible for short Star.
        let pair = BytecodeUtils::new_register_list(0, 2);
        let triple = BytecodeUtils::new_register_list(0, 3);
        let param = Register::from_parameter_index(2);
        let name = AstValueFactory::get_one_byte_string_str(ast_factory, c"abc".as_ptr());
        let name_index: u32 = 2;
        let feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_16), reg_16, name, feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)));
        // Test iterator sees the expected output from the builder.
        AstValueFactory::internalize::<Isolate, Factory>(
            ast_factory,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let bytecode_array = BytecodeArrayBuilder::to_bytecode_array::<Isolate, Factory>(
            builder,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                bytecode_array,
                WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)
            )
        );
        let prefix_byte_size: i32 = 1;
        let mut offset = BytecodeArray::length(bytecode_array.arrow().arrow());
        BytecodeArrayRandomIterator::go_to_end(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Return, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Return,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        728,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"20".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &20,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        729,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        730,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        731,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        732,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Debugger, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kDebugger".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Debugger,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        736,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"19".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &19,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        737,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        738,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        739,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        740,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::CallRuntime, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntime".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::CallRuntime,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        744,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"18".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &18,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        745,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        746,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        747,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<FunctionId, FunctionId>(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadIC_Miss".as_ptr(),
                &BytecodeArrayIterator::get_runtime_id_operand(iterator as *const BytecodeArrayIterator, 0),
                &FunctionId::LoadIC_Miss,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        748,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 1).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        749,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_count_operand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        750,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        751,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::ForInPrepare, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kForInPrepare".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::ForInPrepare,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        755,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"17".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &17,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        756,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        757,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        758,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        759,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"3u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &3,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        760,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(1)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator as *const BytecodeArrayIterator, 1),
                &raw const feedback_slot,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        761,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        762,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::CallRuntimeForPair, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::CallRuntimeForPair,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        767,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"16".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &16,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        768,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        769,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        770,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<FunctionId, FunctionId>(
                &raw mut gtest_ar,
                c"iterator.GetRuntimeIdOperand(0)".as_ptr(),
                c"Runtime::kLoadLookupSlotForCall".as_ptr(),
                &BytecodeArrayIterator::get_runtime_id_operand(iterator as *const BytecodeArrayIterator, 0),
                &FunctionId::LoadLookupSlotForCall,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        771,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(1).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 1).index(),
                &param.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        772,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(1)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 1),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        773,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterCountOperand(2)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_count_operand(iterator as *const BytecodeArrayIterator, 2),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        774,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(3).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 3).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        775,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(3)".as_ptr(),
                c"2u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 3),
                &2,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        776,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        777,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        781,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"15".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &15,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        782,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        783,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        784,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"param.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &param.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        785,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        786,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        787,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Add,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        791,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"14".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &14,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        792,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        793,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        794,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        795,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        796,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        797,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::GetNamedProperty,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        801,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"13".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &13,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        802,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        803,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        804,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        805,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetConstantPoolIndexOperand(1)".as_ptr(),
                c"name_index".as_ptr(),
                &BytecodeArrayIterator::get_constant_pool_index_operand(iterator as *const BytecodeArrayIterator, 1),
                &raw const name_index,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        806,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetFeedbackSlotOperand(2)".as_ptr(),
                c"feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator as *const BytecodeArrayIterator, 2),
                &raw const feedback_slot,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        807,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        808,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        812,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"12".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &12,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        813,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        814,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        815,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        816,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        817,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        818,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Add,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        822,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"11".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &11,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        823,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        824,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        825,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        826,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        827,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        828,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Ldar,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        832,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"10".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &10,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        833,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        834,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        835,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_0.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_0.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        836,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        837,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        841,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"9".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &9,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        842,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        843,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        844,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperand(0).index()".as_ptr(),
                c"reg_16.index()".as_ptr(),
                &BytecodeArrayIterator::get_register_operand(iterator as *const BytecodeArrayIterator, 0).index(),
                &reg_16.index(),
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        845,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"iterator.GetRegisterOperandRange(0)".as_ptr(),
                c"1u".as_ptr(),
                &BytecodeArrayIterator::get_register_operand_range(iterator as *const BytecodeArrayIterator, 0),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        846,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        847,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset
            .wrapping_sub(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaSmi,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        852,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"8".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &8,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        853,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        854,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kQuadruple".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::QUADRUPLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        855,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedSmi, TaggedSmi>(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_1".as_ptr(),
                &Smi::from_int(BytecodeArrayIterator::get_immediate_operand(
                    iterator as *const BytecodeArrayIterator,
                    0,
                )),
                &raw const smi_1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        856,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        857,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        861,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"7".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &7,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        862,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        863,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        864,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        865,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaSmi,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        869,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"6".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &6,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        870,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        871,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        872,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<TaggedSmi, TaggedSmi>(
                &raw mut gtest_ar,
                c"Smi::FromInt(iterator.GetImmediateOperand(0))".as_ptr(),
                c"smi_0".as_ptr(),
                &Smi::from_int(BytecodeArrayIterator::get_immediate_operand(
                    iterator as *const BytecodeArrayIterator,
                    0,
                )),
                &raw const smi_0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        873,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        874,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        878,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"5".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &5,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        879,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        880,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        881,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        882,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaZero".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaZero,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        886,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"4".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &4,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        887,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        888,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        889,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        890,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        894,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"3".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &3,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        895,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        896,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        897,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        898,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaConstant,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        902,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"2".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &2,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        903,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        904,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        905,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_1".as_ptr(),
                &Object::number_value_object(
                    BytecodeArrayIterator::get_constant_for_operand(
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )
                    .deref_object(),
                ),
                &raw const heap_num_1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        907,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        908,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::Star0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        912,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"1".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &1,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        913,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        914,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        915,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator as *const BytecodeArrayIterator),
                &Bytecode::LdaConstant,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        920,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_index()".as_ptr(),
                c"0".as_ptr(),
                &BytecodeArrayRandomIterator::current_index(iterator),
                &0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        921,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"iterator.current_offset()".as_ptr(),
                c"offset".as_ptr(),
                &BytecodeArrayIterator::current_offset(iterator as *const BytecodeArrayIterator),
                &raw const offset,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        922,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator as *const BytecodeArrayIterator),
                &operand_scale::SINGLE,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        923,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<f64, f64>(
                &raw mut gtest_ar,
                c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))".as_ptr(),
                c"heap_num_0".as_ptr(),
                &Object::number_value_object(
                    BytecodeArrayIterator::get_constant_for_operand(
                        iterator as *const BytecodeArrayIterator,
                        0,
                        WithInternalIsolateMixin::<
                            WithIsolateScopeMixinVtable<
                                WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                            >,
                        >::isolate(
                            this as *const WithInternalIsolateMixin<
                                WithIsolateScopeMixinVtable<
                                    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
                                >,
                            >,
                        ),
                    )
                    .deref_object(),
                ),
                &raw const heap_num_0,
            );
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
                        c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                        925,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        926,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        BytecodeArrayRandomIterator::dec(iterator);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BytecodeArrayRandomIterator::is_valid(iterator)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc"
                                .as_ptr(),
                            __size: 75,
                            _of: std::marker::PhantomData,
                        },
                        928,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"iterator.IsValid()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_BACKWARDS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_iterates_bytecode_array_backwards_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_BACKWARDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayRandomIteratorTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"IteratesBytecodeArrayBackwards".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_bytecode_array_random_iterator_test(),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                675,
            ),
            SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".as_ptr(),
                675,
            ),
            UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest>>(TestFactoryImplVtable::<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest>::new_bytecode_array_random_iterator_test_iterates_bytecode_array_backwards_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::construct(this as *mut BytecodeArrayRandomIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_BACKWARDS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayRandomIteratorTest::destroy(this as *mut BytecodeArrayRandomIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest),
    pub delete: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest),
    pub set_up: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest),
    pub test_body: unsafe fn(*mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest),
    pub setup: unsafe fn(
        *mut BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_BACKWARDS_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTestVtable {
        destroy: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
