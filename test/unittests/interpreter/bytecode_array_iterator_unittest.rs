// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-iterator-unittest.cc

use crate::lib::memory::{UniquePtrBytecodeArrayIteratorTestIteratesBytecodeArrayTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::base::logging::check;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::{FEEDBACK_IS_EMBEDDED, TypeofMode};
use crate::src::execution::isolate::Isolate;
use crate::src::heap::factory::Factory;
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::interpreter::bytecode_array_iterator::BytecodeArrayIterator;
use crate::src::interpreter::bytecode_operands::operand_scale;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecodes::{Bytecode, Bytecodes};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::feedback_vector::FeedbackVectorSpec;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::parsing::token::TokenValue;
use crate::src::runtime::runtime::FunctionId;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_array_iterator_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl BytecodeArrayIteratorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) = &raw const BYTECODE_ARRAY_ITERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub delete: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub set_up: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub test_body: unsafe fn(*mut BytecodeArrayIteratorTest),
    pub setup: unsafe fn(*mut BytecodeArrayIteratorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_ITERATOR_TEST_VTABLE: rt::Const<(rt::VTable<BytecodeArrayIteratorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeArrayIteratorTestVtable {
            destroy: BytecodeArrayIteratorTest::destroy,
            delete: |p0| unsafe {
                BytecodeArrayIteratorTest::destroy(p0);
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
pub struct BytecodeArrayIteratorTestIteratesBytecodeArrayTest {
    pub base: BytecodeArrayIteratorTest,
}

impl BytecodeArrayIteratorTestIteratesBytecodeArrayTest {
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
        let load_feedback_slot = FeedbackVectorSpec::add_load_ic_slot(feedback_spec).to_int() as u32;
        let forin_feedback_slot = FeedbackVectorSpec::add_for_in_slot(feedback_spec).to_int() as u32;
        let load_global_feedback_slot =
            FeedbackVectorSpec::add_load_global_ic_slot(feedback_spec, TypeofMode::NotInside).to_int() as u32;
        BytecodeArrayBuilder::return_(BytecodeArrayBuilder::load_global(BytecodeArrayBuilder::debugger(BytecodeArrayBuilder::call_runtime_with_arg(BytecodeArrayBuilder::for_in_prepare(BytecodeArrayBuilder::call_runtime_for_pair_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_named_property(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::binary_operation(BytecodeArrayBuilder::load_accumulator_with_register(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(BytecodeArrayBuilder::store_accumulator_in_register(BytecodeArrayBuilder::load_literal_f64(builder, heap_num_0), reg_0), heap_num_1), reg_0), zero), reg_0), smi_0), reg_0), smi_1), reg_16), reg_0), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), reg_16), reg_16, name, load_feedback_slot as i32), TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED), param), FunctionId::LoadLookupSlotForCall, param, pair), triple, forin_feedback_slot as i32), FunctionId::LoadIC_Miss, reg_0)), name, load_global_feedback_slot as i32, TypeofMode::NotInside));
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
            iterator = BytecodeArrayIterator::construct(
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
                0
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
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        79,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        80,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        81,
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
                        iterator,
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        88,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        89,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaConstant".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        95,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        96,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        97,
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
                        iterator,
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        104,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        105,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaZero".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        111,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        112,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        118,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        119,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        125,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        126,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        127,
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
                &Smi::from_int(BytecodeArrayIterator::get_immediate_operand(iterator, 0)),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar0".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        133,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        134,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        135,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaSmi".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        140,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        141,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        142,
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
                &Smi::from_int(BytecodeArrayIterator::get_immediate_operand(iterator, 0)),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset
            .wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        149,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        150,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        151,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        152,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        158,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        159,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        160,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        166,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        167,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        168,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        169,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        170,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        175,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        176,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        177,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        178,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kGetNamedProperty".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_4!(
            a,
            &BytecodeArrayIterator::current_offset(iterator),
            &raw const offset,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_operand_scale(
                &raw mut gtest_ar,
                c"iterator.current_operand_scale()".as_ptr(),
                c"OperandScale::kSingle".as_ptr(),
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        186,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        187,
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
                &BytecodeArrayIterator::get_constant_pool_index_operand(iterator, 1),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        188,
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
                c"load_feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator, 2),
                &raw const load_feedback_slot,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kAdd".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        194,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        195,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        196,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        197,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kStar".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        203,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        204,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        205,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        206,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntimeForPair".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        212,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        213,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        214,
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
                &BytecodeArrayIterator::get_runtime_id_operand(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        215,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 1).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        216,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 1),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        217,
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
                &BytecodeArrayIterator::get_register_count_operand(iterator, 2),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        218,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 3).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        219,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 3),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntimeForPair, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kForInPrepare".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        226,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        227,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        228,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 0).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        229,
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
                &BytecodeArrayIterator::get_register_operand_range(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        230,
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
                c"forin_feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator, 1),
                &raw const forin_feedback_slot,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::ForInPrepare, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kCallRuntime".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        236,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        237,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        238,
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
                &BytecodeArrayIterator::get_runtime_id_operand(iterator, 0),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        239,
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
                &BytecodeArrayIterator::get_register_operand(iterator, 1).index(),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        240,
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
                &BytecodeArrayIterator::get_register_count_operand(iterator, 2),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntime, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kDebugger".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        246,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        247,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Debugger, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kLdaGlobal".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
                &Bytecode::LdaGlobal,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        253,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        254,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        255,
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
                c"iterator.current_bytecode_size()".as_ptr(),
                c"3".as_ptr(),
                &BytecodeArrayIterator::current_bytecode_size(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        256,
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
                c"load_global_feedback_slot".as_ptr(),
                &BytecodeArrayIterator::get_feedback_slot_operand(iterator, 1),
                &raw const load_global_feedback_slot,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        257,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaGlobal, operand_scale::SINGLE));
        BytecodeArrayIterator::advance(iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<Bytecode, Bytecode>(
                &raw mut gtest_ar,
                c"iterator.current_bytecode()".as_ptr(),
                c"Bytecode::kReturn".as_ptr(),
                &BytecodeArrayIterator::current_bytecode(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        261,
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
                &BytecodeArrayIterator::current_offset(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        262,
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
                &BytecodeArrayIterator::current_operand_scale(iterator),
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
                        c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        check!(!BytecodeArrayIterator::done(iterator), c"!iterator.done()");
        BytecodeArrayIterator::advance(iterator);
        check!(BytecodeArrayIterator::done(iterator), c"iterator.done()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayIteratorTestIteratesBytecodeArrayTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"BytecodeArrayIteratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    26,
                );
                t_2.live()
            },
            get_type_id_bytecode_array_iterator_test(),
            SuiteApiResolver::<BytecodeArrayIteratorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                26,
            ),
            SuiteApiResolver::<BytecodeArrayIteratorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".as_ptr(),
                26,
            ),
            UniquePtrBytecodeArrayIteratorTestIteratesBytecodeArrayTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayIteratorTestIteratesBytecodeArrayTest>>(TestFactoryImplVtable::<BytecodeArrayIteratorTestIteratesBytecodeArrayTest>::new_bytecode_array_iterator_test_iterates_bytecode_array_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayIteratorTestIteratesBytecodeArrayTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayIteratorTest::construct(this as *mut BytecodeArrayIteratorTest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayIteratorTest::destroy(this as *mut BytecodeArrayIteratorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTestIteratesBytecodeArrayTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayIteratorTestIteratesBytecodeArrayTest),
    pub delete: unsafe fn(*mut BytecodeArrayIteratorTestIteratesBytecodeArrayTest),
    pub set_up: unsafe fn(*mut BytecodeArrayIteratorTestIteratesBytecodeArrayTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayIteratorTestIteratesBytecodeArrayTest),
    pub test_body: unsafe fn(*mut BytecodeArrayIteratorTestIteratesBytecodeArrayTest),
    pub setup: unsafe fn(*mut BytecodeArrayIteratorTestIteratesBytecodeArrayTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayIteratorTestIteratesBytecodeArrayTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayIteratorTestIteratesBytecodeArrayTestVtable {
        destroy: BytecodeArrayIteratorTestIteratesBytecodeArrayTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayIteratorTestIteratesBytecodeArrayTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayIteratorTestIteratesBytecodeArrayTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
