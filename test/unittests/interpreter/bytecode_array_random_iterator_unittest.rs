// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBytecodeArrayRandomIteratorTestAccessesFirstTest,
    UniquePtrBytecodeArrayRandomIteratorTestAccessesLastTest,
    UniquePtrBytecodeArrayRandomIteratorTestInvalidAfterEndTest,
    UniquePtrBytecodeArrayRandomIteratorTestInvalidBeforeStartTest,
    UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest,
    UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest,
    UniquePtrBytecodeArrayRandomIteratorTestRandomAccessValidTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::FEEDBACK_IS_EMBEDDED;
use crate::src::interpreter::bytecode_array_builder::BytecodeArrayBuilder;
use crate::src::interpreter::bytecode_array_random_iterator::BytecodeArrayRandomIterator;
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
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_array_random_iterator_test;
use crate::test_::unittests::interpreter::bytecode_utils::BytecodeUtils;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_false_2, assert_true, assert_true_2, expect_eq, expect_eq_3,
    expect_eq_4, expect_false, expect_false_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeArrayRandomIteratorTest, base: TestWithIsolateAndZone);

impl BytecodeArrayRandomIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: BytecodeArrayRandomIteratorTestVtable {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayRandomIteratorTestInvalidBeforeStartTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

rt::derives!(BytecodeArrayRandomIteratorTestInvalidBeforeStartTest, base: BytecodeArrayRandomIteratorTest);

impl BytecodeArrayRandomIteratorTestInvalidBeforeStartTest {
    pub unsafe fn test_body(&self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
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
        let name = ast_factory.get_one_byte_string_str(c"abc".p());
        let feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        builder
            .load_literal_f64(heap_num_0)
            .store_accumulator_in_register(reg_0)
            .load_literal_f64(heap_num_1)
            .store_accumulator_in_register(reg_0)
            .load_literal(zero)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_0)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_1)
            .store_accumulator_in_register(reg_1)
            .load_accumulator_with_register(reg_0)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg_1)
            .load_named_property(reg_1, name, feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .return_();
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        let bytecode_array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayRandomIterator::construct(bytecode_array, self.zone()));
        iterator.go_to_start();
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            73
        );
        iterator.dec();
        assert_false_2!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            75
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayRandomIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidBeforeStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_bytecode_array_random_iterator_test(), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 26), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayRandomIteratorTestInvalidBeforeStartTest>(TestFactoryImpl::<BytecodeArrayRandomIteratorTestInvalidBeforeStartTest>::new_bytecode_array_random_iterator_test_invalid_before_start_test())).0).release().cast())
    };
}

impl BytecodeArrayRandomIteratorTestInvalidBeforeStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayRandomIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_BEFORE_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayRandomIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayRandomIteratorTestInvalidBeforeStartTestVtable {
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
pub struct BytecodeArrayRandomIteratorTestInvalidAfterEndTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

rt::derives!(BytecodeArrayRandomIteratorTestInvalidAfterEndTest, base: BytecodeArrayRandomIteratorTest);

impl BytecodeArrayRandomIteratorTestInvalidAfterEndTest {
    pub unsafe fn test_body(&self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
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
        let name = ast_factory.get_one_byte_string_str(c"abc".p());
        let feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        builder
            .load_literal_f64(heap_num_0)
            .store_accumulator_in_register(reg_0)
            .load_literal_f64(heap_num_1)
            .store_accumulator_in_register(reg_0)
            .load_literal(zero)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_0)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_1)
            .store_accumulator_in_register(reg_1)
            .load_accumulator_with_register(reg_0)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg_1)
            .load_named_property(reg_1, name, feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .return_();
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        let bytecode_array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayRandomIterator::construct(bytecode_array, self.zone()));
        iterator.go_to_end();
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            125
        );
        iterator.inc();
        assert_false_2!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            127
        );
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_AFTER_END_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_invalid_after_end_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_AFTER_END_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayRandomIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidAfterEnd".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_type_id_bytecode_array_random_iterator_test(), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 78), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayRandomIteratorTestInvalidAfterEndTest>(TestFactoryImpl::<BytecodeArrayRandomIteratorTestInvalidAfterEndTest>::new_bytecode_array_random_iterator_test_invalid_after_end_test())).0).release().cast())
    };
}

impl BytecodeArrayRandomIteratorTestInvalidAfterEndTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayRandomIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_INVALID_AFTER_END_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayRandomIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayRandomIteratorTestInvalidAfterEndTestVtable {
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
pub struct BytecodeArrayRandomIteratorTestAccessesFirstTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

rt::derives!(BytecodeArrayRandomIteratorTestAccessesFirstTest, base: BytecodeArrayRandomIteratorTest);

impl BytecodeArrayRandomIteratorTestAccessesFirstTest {
    pub unsafe fn test_body(&self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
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
        let name = ast_factory.get_one_byte_string_str(c"abc".p());
        let feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        builder
            .load_literal_f64(heap_num_0)
            .store_accumulator_in_register(reg_0)
            .load_literal_f64(heap_num_1)
            .store_accumulator_in_register(reg_0)
            .load_literal(zero)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_0)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_1)
            .store_accumulator_in_register(reg_1)
            .load_accumulator_with_register(reg_0)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg_1)
            .load_named_property(reg_1, name, feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .return_();
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        let bytecode_array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayRandomIterator::construct(bytecode_array, self.zone()));
        iterator.go_to_start();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaConstant),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaConstant",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            178
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iterator.current_index()",
            c"0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            179
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iterator.current_offset()",
            c"0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            180
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            181
        );
        expect_eq!(
            Ptr::to(&mut Object::number_value_object(
                iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object()
            )),
            heap_num_0.p(),
            f64,
            f64,
            c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))",
            c"heap_num_0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            183
        );
        assert_true_2!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            184
        );
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_FIRST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_accesses_first_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_FIRST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayRandomIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessesFirst".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 130)).0), get_type_id_bytecode_array_random_iterator_test(), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 130), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 130), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayRandomIteratorTestAccessesFirstTest>(TestFactoryImpl::<BytecodeArrayRandomIteratorTestAccessesFirstTest>::new_bytecode_array_random_iterator_test_accesses_first_test())).0).release().cast())
    };
}

impl BytecodeArrayRandomIteratorTestAccessesFirstTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayRandomIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_FIRST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayRandomIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayRandomIteratorTestAccessesFirstTestVtable {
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
pub struct BytecodeArrayRandomIteratorTestAccessesLastTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

rt::derives!(BytecodeArrayRandomIteratorTestAccessesLastTest, base: BytecodeArrayRandomIteratorTest);

impl BytecodeArrayRandomIteratorTestAccessesLastTest {
    pub unsafe fn test_body(&self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                3,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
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
        let name = ast_factory.get_one_byte_string_str(c"abc".p());
        let feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        builder
            .load_literal_f64(heap_num_0)
            .store_accumulator_in_register(reg_0)
            .load_literal_f64(heap_num_1)
            .store_accumulator_in_register(reg_0)
            .load_literal(zero)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_0)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_1)
            .store_accumulator_in_register(reg_1)
            .load_accumulator_with_register(reg_0)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg_1)
            .load_named_property(reg_1, name, feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .return_();
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        let bytecode_array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayRandomIterator::construct(bytecode_array, self.zone()));
        iterator.go_to_end();
        let offset = bytecode_array.length().wrapping_sub(Bytecodes::size(Bytecode::Return, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Return),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kReturn",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            237
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"iterator.current_index()",
            c"20",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            238
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            239
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            240
        );
        assert_true_2!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            241
        );
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_LAST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_accesses_last_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_LAST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayRandomIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AccessesLast".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 187)).0), get_type_id_bytecode_array_random_iterator_test(), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 187), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayRandomIteratorTestAccessesLastTest>(TestFactoryImpl::<BytecodeArrayRandomIteratorTestAccessesLastTest>::new_bytecode_array_random_iterator_test_accesses_last_test())).0).release().cast())
    };
}

impl BytecodeArrayRandomIteratorTestAccessesLastTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayRandomIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ACCESSES_LAST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayRandomIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayRandomIteratorTestAccessesLastTestVtable {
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
pub struct BytecodeArrayRandomIteratorTestRandomAccessValidTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

rt::derives!(BytecodeArrayRandomIteratorTestRandomAccessValidTest, base: BytecodeArrayRandomIteratorTest);

impl BytecodeArrayRandomIteratorTestRandomAccessValidTest {
    pub unsafe fn test_body(&self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                17,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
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
        let name = ast_factory.get_one_byte_string_str(c"abc".p());
        let name_index: u32 = 2;
        let feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        builder
            .load_literal_f64(heap_num_0)
            .store_accumulator_in_register(reg_0)
            .load_literal_f64(heap_num_1)
            .store_accumulator_in_register(reg_0)
            .load_literal(zero)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_0)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_1)
            .store_accumulator_in_register(reg_16)
            .load_accumulator_with_register(reg_0)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg_16)
            .load_named_property(reg_16, name, feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .return_();
        // Test iterator sees the expected output from the builder.
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                builder.to_bytecode_array(InternalTestWithIsolate::isolate(self)),
                self.zone()
            )
        );
        let prefix_byte_size: i32 = 1;
        iterator.go_to_index(11);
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
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Add),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kAdd",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            308
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"iterator.current_index()",
            c"11",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            309
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            310
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            311
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            312
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            313
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            314
        );
        iterator.go_to_index(2);
        offset = Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE);
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaConstant),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaConstant",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            320
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"iterator.current_index()",
            c"2",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            321
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            322
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            323
        );
        expect_eq!(
            Ptr::to(&mut Object::number_value_object(
                iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object()
            )),
            heap_num_1.p(),
            f64,
            f64,
            c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))",
            c"heap_num_1",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            325
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            326
        );
        iterator.go_to_index(16);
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
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::CallRuntimeForPair),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kCallRuntimeForPair",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            347
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 16),
            i32,
            i32,
            c"iterator.current_index()",
            c"16",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            348
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            349
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            350
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_runtime_id_operand(0)),
            Ptr::to(&mut FunctionId::LoadLookupSlotForCall),
            FunctionId,
            FunctionId,
            c"iterator.GetRuntimeIdOperand(0)",
            c"Runtime::kLoadLookupSlotForCall",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            351
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(1).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(1).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            352
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(1)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(1)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            353
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_count_operand(2)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterCountOperand(2)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            354
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(3).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(3).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            355
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(3)),
            Ptr::to(&mut 2),
            c"iterator.GetRegisterOperandRange(3)",
            c"2u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            356
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            357
        );
        iterator.sub_assign(3);
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::GetNamedProperty),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kGetNamedProperty",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            364
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 13),
            i32,
            i32,
            c"iterator.current_index()",
            c"13",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            365
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            366
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            367
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            368
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_constant_pool_index_operand(1)),
            name_index.p(),
            c"iterator.GetConstantPoolIndexOperand(1)",
            c"name_index",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            369
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(2)),
            feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(2)",
            c"feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            370
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            371
        );
        iterator.add_assign(2);
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            377
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 15),
            i32,
            i32,
            c"iterator.current_index()",
            c"15",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            378
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            379
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            380
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            381
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            382
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            383
        );
        iterator.go_to_index(20);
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
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Return),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kReturn",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            409
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"iterator.current_index()",
            c"20",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            410
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            411
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            412
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            413
        );
        iterator.go_to_index(22);
        expect_false!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            416
        );
        iterator.go_to_index(-5);
        expect_false_2!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            419
        );
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_RANDOM_ACCESS_VALID_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_random_access_valid_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_RANDOM_ACCESS_VALID_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayRandomIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RandomAccessValid".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_bytecode_array_random_iterator_test(), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 244), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayRandomIteratorTestRandomAccessValidTest>(TestFactoryImpl::<BytecodeArrayRandomIteratorTestRandomAccessValidTest>::new_bytecode_array_random_iterator_test_random_access_valid_test())).0).release().cast())
    };
}

impl BytecodeArrayRandomIteratorTestRandomAccessValidTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayRandomIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_RANDOM_ACCESS_VALID_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayRandomIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayRandomIteratorTestRandomAccessValidTestVtable {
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
pub struct BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

rt::derives!(BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest, base: BytecodeArrayRandomIteratorTest);

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest {
    pub unsafe fn test_body(&self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                17,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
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
        let name = ast_factory.get_one_byte_string_str(c"abc".p());
        let name_index: u32 = 2;
        let feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        builder
            .load_literal_f64(heap_num_0)
            .store_accumulator_in_register(reg_0)
            .load_literal_f64(heap_num_1)
            .store_accumulator_in_register(reg_0)
            .load_literal(zero)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_0)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_1)
            .store_accumulator_in_register(reg_16)
            .load_accumulator_with_register(reg_0)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg_16)
            .load_named_property(reg_16, name, feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .return_();
        // Test iterator sees the expected output from the builder.
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        rt::object!(
            iterator = BytecodeArrayRandomIterator::construct(
                builder.to_bytecode_array(InternalTestWithIsolate::isolate(self)),
                self.zone()
            )
        );
        let prefix_byte_size: i32 = 1;
        let mut offset: i32 = 0;
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaConstant),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaConstant",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            472
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iterator.current_index()",
            c"0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            473
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            474
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            475
        );
        expect_eq!(
            Ptr::to(&mut Object::number_value_object(
                iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object()
            )),
            heap_num_0.p(),
            f64,
            f64,
            c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))",
            c"heap_num_0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            477
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            478
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            482
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"iterator.current_index()",
            c"1",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            483
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            484
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            485
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            486
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaConstant),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaConstant",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            490
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"iterator.current_index()",
            c"2",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            491
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            492
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            493
        );
        expect_eq!(
            Ptr::to(&mut Object::number_value_object(
                iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object()
            )),
            heap_num_1.p(),
            f64,
            f64,
            c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))",
            c"heap_num_1",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            495
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            496
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            500
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"iterator.current_index()",
            c"3",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            501
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            502
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            503
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            504
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaZero),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaZero",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            508
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"iterator.current_index()",
            c"4",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            509
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            510
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            511
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            512
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            516
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"iterator.current_index()",
            c"5",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            517
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            518
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            519
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            520
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaSmi),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaSmi",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            524
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"iterator.current_index()",
            c"6",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            525
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            526
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            527
        );
        expect_eq!(
            Ptr::to(&mut Smi::from_int(iterator.get_immediate_operand(0))),
            smi_0.p(),
            TaggedSmi,
            TaggedSmi,
            c"Smi::FromInt(iterator.GetImmediateOperand(0))",
            c"smi_0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            528
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            529
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            533
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 7),
            i32,
            i32,
            c"iterator.current_index()",
            c"7",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            534
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            535
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            536
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            537
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaSmi),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaSmi",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            541
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 8),
            i32,
            i32,
            c"iterator.current_index()",
            c"8",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            542
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            543
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::QUADRUPLE),
            c"OperandScale::kQuadruple",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            544
        );
        expect_eq!(
            Ptr::to(&mut Smi::from_int(iterator.get_immediate_operand(0))),
            smi_1.p(),
            TaggedSmi,
            TaggedSmi,
            c"Smi::FromInt(iterator.GetImmediateOperand(0))",
            c"smi_1",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            545
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            546
        );
        offset = offset
            .wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            551
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 9),
            i32,
            i32,
            c"iterator.current_index()",
            c"9",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            552
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            553
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            554
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            555
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            556
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            557
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Ldar),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            561
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"iterator.current_index()",
            c"10",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            562
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            563
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            564
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            565
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            566
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Add),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kAdd",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            570
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"iterator.current_index()",
            c"11",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            571
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            572
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            573
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            574
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            575
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            576
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            580
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 12),
            i32,
            i32,
            c"iterator.current_index()",
            c"12",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            581
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            582
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            583
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            584
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            585
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            586
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::GetNamedProperty),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kGetNamedProperty",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            590
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 13),
            i32,
            i32,
            c"iterator.current_index()",
            c"13",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            591
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            592
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            593
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            594
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_constant_pool_index_operand(1)),
            name_index.p(),
            c"iterator.GetConstantPoolIndexOperand(1)",
            c"name_index",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            595
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(2)),
            feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(2)",
            c"feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            596
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            597
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Add),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kAdd",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            601
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 14),
            i32,
            i32,
            c"iterator.current_index()",
            c"14",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            602
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            603
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            604
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            605
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            606
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            607
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            611
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 15),
            i32,
            i32,
            c"iterator.current_index()",
            c"15",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            612
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            613
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            614
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            615
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            616
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            617
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::CallRuntimeForPair),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kCallRuntimeForPair",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            621
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 16),
            i32,
            i32,
            c"iterator.current_index()",
            c"16",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            622
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            623
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            624
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_runtime_id_operand(0)),
            Ptr::to(&mut FunctionId::LoadLookupSlotForCall),
            FunctionId,
            FunctionId,
            c"iterator.GetRuntimeIdOperand(0)",
            c"Runtime::kLoadLookupSlotForCall",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            625
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(1).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(1).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            626
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(1)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(1)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            627
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_count_operand(2)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterCountOperand(2)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            628
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(3).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(3).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            629
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(3)),
            Ptr::to(&mut 2),
            c"iterator.GetRegisterOperandRange(3)",
            c"2u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            630
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            631
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntimeForPair, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::ForInPrepare),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kForInPrepare",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            636
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 17),
            i32,
            i32,
            c"iterator.current_index()",
            c"17",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            637
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            638
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            639
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            640
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 3),
            c"iterator.GetRegisterOperandRange(0)",
            c"3u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            641
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(1)),
            feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(1)",
            c"feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            642
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            643
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::ForInPrepare, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::CallRuntime),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kCallRuntime",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            647
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 18),
            i32,
            i32,
            c"iterator.current_index()",
            c"18",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            648
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            649
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            650
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_runtime_id_operand(0)),
            Ptr::to(&mut FunctionId::LoadIC_Miss),
            FunctionId,
            FunctionId,
            c"iterator.GetRuntimeIdOperand(0)",
            c"Runtime::kLoadIC_Miss",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            651
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(1).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(1).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            652
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_count_operand(2)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterCountOperand(2)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            653
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            654
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntime, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Debugger),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kDebugger",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            658
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 19),
            i32,
            i32,
            c"iterator.current_index()",
            c"19",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            659
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            660
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            661
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            662
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Debugger, operand_scale::SINGLE));
        iterator.inc();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Return),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kReturn",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            666
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"iterator.current_index()",
            c"20",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            667
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            668
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            669
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            670
        );
        iterator.inc();
        assert_true_2!(
            !iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"!iterator.IsValid()",
            672
        );
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_iterates_bytecode_array_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayRandomIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratesBytecodeArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 422)).0), get_type_id_bytecode_array_random_iterator_test(), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 422), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 422), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest>(TestFactoryImpl::<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest>::new_bytecode_array_random_iterator_test_iterates_bytecode_array_test())).0).release().cast())
    };
}

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayRandomIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayRandomIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayTestVtable {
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
pub struct BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest {
    pub base: BytecodeArrayRandomIteratorTest,
}

rt::derives!(BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest, base: BytecodeArrayRandomIteratorTest);

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest {
    pub unsafe fn test_body(&self) {
        // Use a builder to create an array with containing multiple bytecodes
        // with 0, 1 and 2 operands.
        rt::local!(feedback_spec = FeedbackVectorSpec::construct(self.zone()));
        rt::object!(
            builder = BytecodeArrayBuilder::construct_with_zone(
                self.zone(),
                3,
                17,
                feedback_spec,
                RecordingMode::RECORD_SOURCE_POSITIONS
            )
        );
        rt::object!(
            ast_factory = AstValueFactory::construct(
                self.zone(),
                InternalTestWithIsolate::isolate(self).ast_string_constants(),
                HashSeed::from_isolate(InternalTestWithIsolate::isolate(self))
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
        let name = ast_factory.get_one_byte_string_str(c"abc".p());
        let name_index: u32 = 2;
        let feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        builder
            .load_literal_f64(heap_num_0)
            .store_accumulator_in_register(reg_0)
            .load_literal_f64(heap_num_1)
            .store_accumulator_in_register(reg_0)
            .load_literal(zero)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_0)
            .store_accumulator_in_register(reg_0)
            .load_literal(smi_1)
            .store_accumulator_in_register(reg_16)
            .load_accumulator_with_register(reg_0)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(reg_16)
            .load_named_property(reg_16, name, feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .return_();
        // Test iterator sees the expected output from the builder.
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        let bytecode_array = builder.to_bytecode_array(InternalTestWithIsolate::isolate(self));
        rt::object!(iterator = BytecodeArrayRandomIterator::construct(bytecode_array, self.zone()));
        let prefix_byte_size: i32 = 1;
        let mut offset = bytecode_array.length();
        iterator.go_to_end();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Return, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Return),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kReturn",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            728
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 20),
            i32,
            i32,
            c"iterator.current_index()",
            c"20",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            729
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            730
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            731
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            732
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Debugger, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Debugger),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kDebugger",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            736
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 19),
            i32,
            i32,
            c"iterator.current_index()",
            c"19",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            737
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            738
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            739
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            740
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::CallRuntime, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::CallRuntime),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kCallRuntime",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            744
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 18),
            i32,
            i32,
            c"iterator.current_index()",
            c"18",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            745
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            746
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            747
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_runtime_id_operand(0)),
            Ptr::to(&mut FunctionId::LoadIC_Miss),
            FunctionId,
            FunctionId,
            c"iterator.GetRuntimeIdOperand(0)",
            c"Runtime::kLoadIC_Miss",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            748
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(1).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(1).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            749
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_count_operand(2)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterCountOperand(2)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            750
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            751
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::ForInPrepare, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::ForInPrepare),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kForInPrepare",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            755
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 17),
            i32,
            i32,
            c"iterator.current_index()",
            c"17",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            756
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            757
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            758
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            759
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 3),
            c"iterator.GetRegisterOperandRange(0)",
            c"3u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            760
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(1)),
            feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(1)",
            c"feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            761
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            762
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::CallRuntimeForPair, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::CallRuntimeForPair),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kCallRuntimeForPair",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            767
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 16),
            i32,
            i32,
            c"iterator.current_index()",
            c"16",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            768
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            769
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            770
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_runtime_id_operand(0)),
            Ptr::to(&mut FunctionId::LoadLookupSlotForCall),
            FunctionId,
            FunctionId,
            c"iterator.GetRuntimeIdOperand(0)",
            c"Runtime::kLoadLookupSlotForCall",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            771
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(1).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(1).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            772
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(1)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(1)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            773
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_count_operand(2)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterCountOperand(2)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            774
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(3).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(3).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            775
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(3)),
            Ptr::to(&mut 2),
            c"iterator.GetRegisterOperandRange(3)",
            c"2u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            776
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            777
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            781
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 15),
            i32,
            i32,
            c"iterator.current_index()",
            c"15",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            782
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            783
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            784
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            785
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            786
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            787
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Add),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kAdd",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            791
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 14),
            i32,
            i32,
            c"iterator.current_index()",
            c"14",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            792
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            793
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            794
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            795
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            796
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            797
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::GetNamedProperty),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kGetNamedProperty",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            801
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 13),
            i32,
            i32,
            c"iterator.current_index()",
            c"13",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            802
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            803
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            804
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            805
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_constant_pool_index_operand(1)),
            name_index.p(),
            c"iterator.GetConstantPoolIndexOperand(1)",
            c"name_index",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            806
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(2)),
            feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(2)",
            c"feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            807
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            808
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            812
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 12),
            i32,
            i32,
            c"iterator.current_index()",
            c"12",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            813
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            814
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            815
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            816
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            817
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            818
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Add),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kAdd",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            822
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 11),
            i32,
            i32,
            c"iterator.current_index()",
            c"11",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            823
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            824
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            825
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            826
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            827
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            828
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Ldar),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            832
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 10),
            i32,
            i32,
            c"iterator.current_index()",
            c"10",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            833
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            834
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            835
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            836
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            837
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            841
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 9),
            i32,
            i32,
            c"iterator.current_index()",
            c"9",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            842
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            843
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            844
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            845
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            846
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            847
        );
        iterator.dec();
        offset = offset
            .wrapping_sub(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaSmi),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaSmi",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            852
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 8),
            i32,
            i32,
            c"iterator.current_index()",
            c"8",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            853
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            854
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::QUADRUPLE),
            c"OperandScale::kQuadruple",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            855
        );
        expect_eq!(
            Ptr::to(&mut Smi::from_int(iterator.get_immediate_operand(0))),
            smi_1.p(),
            TaggedSmi,
            TaggedSmi,
            c"Smi::FromInt(iterator.GetImmediateOperand(0))",
            c"smi_1",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            856
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            857
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            861
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 7),
            i32,
            i32,
            c"iterator.current_index()",
            c"7",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            862
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            863
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            864
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            865
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaSmi),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaSmi",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            869
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 6),
            i32,
            i32,
            c"iterator.current_index()",
            c"6",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            870
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            871
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            872
        );
        expect_eq!(
            Ptr::to(&mut Smi::from_int(iterator.get_immediate_operand(0))),
            smi_0.p(),
            TaggedSmi,
            TaggedSmi,
            c"Smi::FromInt(iterator.GetImmediateOperand(0))",
            c"smi_0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            873
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            874
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            878
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"iterator.current_index()",
            c"5",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            879
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            880
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            881
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            882
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaZero),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaZero",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            886
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"iterator.current_index()",
            c"4",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            887
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            888
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            889
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            890
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            894
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"iterator.current_index()",
            c"3",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            895
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            896
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            897
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            898
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaConstant),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaConstant",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            902
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"iterator.current_index()",
            c"2",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            903
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            904
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            905
        );
        expect_eq!(
            Ptr::to(&mut Object::number_value_object(
                iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object()
            )),
            heap_num_1.p(),
            f64,
            f64,
            c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))",
            c"heap_num_1",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            907
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            908
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            912
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"iterator.current_index()",
            c"1",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            913
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            914
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            915
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            916
        );
        iterator.dec();
        offset = offset.wrapping_sub(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaConstant),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaConstant",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            920
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_index()),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"iterator.current_index()",
            c"0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            921
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            922
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            923
        );
        expect_eq!(
            Ptr::to(&mut Object::number_value_object(
                iterator.get_constant_for_operand(0, InternalTestWithIsolate::isolate(self)).deref_object()
            )),
            heap_num_0.p(),
            f64,
            f64,
            c"Object::NumberValue(*iterator.GetConstantForOperand(0, isolate()))",
            c"heap_num_0",
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            925
        );
        assert_true!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            926
        );
        iterator.dec();
        assert_false_2!(
            iterator.is_valid(),
            c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc",
            c"iterator.IsValid()",
            928
        );
    }
}

pub static BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_BACKWARDS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_random_iterator_test_iterates_bytecode_array_backwards_test_test_info() {
    *BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_BACKWARDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayRandomIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratesBytecodeArrayBackwards".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 675)).0), get_type_id_bytecode_array_random_iterator_test(), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 675), SuiteApiResolver::<BytecodeArrayRandomIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-random-iterator-unittest.cc".p(), 675), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest>(TestFactoryImpl::<BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest>::new_bytecode_array_random_iterator_test_iterates_bytecode_array_backwards_test())).0).release().cast())
    };
}

impl BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayRandomIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_RANDOM_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_BACKWARDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayRandomIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayRandomIteratorTestIteratesBytecodeArrayBackwardsTestVtable {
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
