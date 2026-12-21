// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-iterator-unittest.cc

use std::ptr;
use crate::lib::memory::{UniquePtrBytecodeArrayIteratorTestIteratesBytecodeArrayTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::base::logging::check;
use crate::src::codegen::source_position_table::RecordingMode;
use crate::src::common::globals::{FEEDBACK_IS_EMBEDDED, TypeofMode};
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
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_3, expect_eq_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayIteratorTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(BytecodeArrayIteratorTest, base: TestWithIsolateAndZone);

impl BytecodeArrayIteratorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ARRAY_ITERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: BytecodeArrayIteratorTestVtable {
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
pub struct BytecodeArrayIteratorTestIteratesBytecodeArrayTest {
    pub base: BytecodeArrayIteratorTest,
}

rt::derives!(BytecodeArrayIteratorTestIteratesBytecodeArrayTest, base: BytecodeArrayIteratorTest);

impl BytecodeArrayIteratorTestIteratesBytecodeArrayTest {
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
        let load_feedback_slot = feedback_spec.add_load_ic_slot().to_int() as u32;
        let forin_feedback_slot = feedback_spec.add_for_in_slot().to_int() as u32;
        let load_global_feedback_slot = feedback_spec.add_load_global_ic_slot(TypeofMode::NotInside).to_int() as u32;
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
            .load_named_property(reg_16, name, load_feedback_slot as i32)
            .binary_operation(TokenValue::Add, reg_0, FEEDBACK_IS_EMBEDDED)
            .store_accumulator_in_register(param)
            .call_runtime_for_pair_register(FunctionId::LoadLookupSlotForCall, param, pair)
            .for_in_prepare(triple, forin_feedback_slot as i32)
            .call_runtime_with_arg(FunctionId::LoadIC_Miss, reg_0)
            .debugger()
            .load_global(name, load_global_feedback_slot as i32, TypeofMode::NotInside)
            .return_();
        // Test iterator sees the expected output from the builder.
        ast_factory.internalize(InternalTestWithIsolate::isolate(self));
        rt::object!(
            iterator =
                BytecodeArrayIterator::construct(builder.to_bytecode_array(InternalTestWithIsolate::isolate(self)), 0)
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
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            79
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            80
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            81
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
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            83
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            88
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            89
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            90
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaConstant),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaConstant",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            95
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            96
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            97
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
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            99
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaConstant, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            104
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            105
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            106
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaZero),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaZero",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            111
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            112
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            113
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaZero, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            118
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            119
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            120
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaSmi),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaSmi",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            125
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            126
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            127
        );
        expect_eq!(
            Ptr::to(&mut Smi::from_int(iterator.get_immediate_operand(0))),
            smi_0.p(),
            TaggedSmi,
            TaggedSmi,
            c"Smi::FromInt(iterator.GetImmediateOperand(0))",
            c"smi_0",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            128
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star0),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar0",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            133
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            134
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            135
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star0, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaSmi),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaSmi",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            140
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            141
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::QUADRUPLE),
            c"OperandScale::kQuadruple",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            142
        );
        expect_eq!(
            Ptr::to(&mut Smi::from_int(iterator.get_immediate_operand(0))),
            smi_1.p(),
            TaggedSmi,
            TaggedSmi,
            c"Smi::FromInt(iterator.GetImmediateOperand(0))",
            c"smi_1",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            143
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset
            .wrapping_add(Bytecodes::size(Bytecode::LdaSmi, operand_scale::QUADRUPLE).wrapping_add(prefix_byte_size));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            149
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            150
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            151
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            152
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            153
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Ldar),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdar",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            158
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            159
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            160
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            161
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Ldar, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Add),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kAdd",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            166
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            167
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            168
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            169
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            170
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            175
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            176
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            177
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            178
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            179
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::GetNamedProperty),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kGetNamedProperty",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            184
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            185
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            186
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_16.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_16.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            187
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_constant_pool_index_operand(1)),
            name_index.p(),
            c"iterator.GetConstantPoolIndexOperand(1)",
            c"name_index",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            188
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(2)),
            load_feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(2)",
            c"load_feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            189
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::GetNamedProperty, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Add),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kAdd",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            194
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            195
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            196
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            197
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            198
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Add, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Star),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kStar",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            203
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            204
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            205
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            206
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(0)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            207
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Star, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::CallRuntimeForPair),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kCallRuntimeForPair",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            212
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            213
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            214
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_runtime_id_operand(0)),
            Ptr::to(&mut FunctionId::LoadLookupSlotForCall),
            FunctionId,
            FunctionId,
            c"iterator.GetRuntimeIdOperand(0)",
            c"Runtime::kLoadLookupSlotForCall",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            215
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(1).index()),
            Ptr::to(&mut param.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(1).index()",
            c"param.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            216
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(1)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterOperandRange(1)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            217
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_count_operand(2)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterCountOperand(2)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            218
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(3).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(3).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            219
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(3)),
            Ptr::to(&mut 2),
            c"iterator.GetRegisterOperandRange(3)",
            c"2u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            220
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntimeForPair, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::ForInPrepare),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kForInPrepare",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            226
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            227
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            228
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(0).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(0).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            229
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_operand_range(0)),
            Ptr::to(&mut 3),
            c"iterator.GetRegisterOperandRange(0)",
            c"3u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            230
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(1)),
            forin_feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(1)",
            c"forin_feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            231
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::ForInPrepare, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::CallRuntime),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kCallRuntime",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            236
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            237
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            238
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_runtime_id_operand(0)),
            Ptr::to(&mut FunctionId::LoadIC_Miss),
            FunctionId,
            FunctionId,
            c"iterator.GetRuntimeIdOperand(0)",
            c"Runtime::kLoadIC_Miss",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            239
        );
        expect_eq!(
            Ptr::to(&mut iterator.get_register_operand(1).index()),
            Ptr::to(&mut reg_0.index()),
            i32,
            i32,
            c"iterator.GetRegisterOperand(1).index()",
            c"reg_0.index()",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            240
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_register_count_operand(2)),
            Ptr::to(&mut 1),
            c"iterator.GetRegisterCountOperand(2)",
            c"1u",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            241
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::CallRuntime, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Debugger),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kDebugger",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            246
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            247
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            248
        );
        check!(!iterator.done(), c"!iterator.done()");
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::Debugger, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::LdaGlobal),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kLdaGlobal",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            253
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            254
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            255
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode_size()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"iterator.current_bytecode_size()",
            c"3",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            256
        );
        expect_eq_3!(
            Ptr::to(&mut iterator.get_feedback_slot_operand(1)),
            load_global_feedback_slot.p(),
            c"iterator.GetFeedbackSlotOperand(1)",
            c"load_global_feedback_slot",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            257
        );
        offset = offset.wrapping_add(Bytecodes::size(Bytecode::LdaGlobal, operand_scale::SINGLE));
        iterator.advance();
        expect_eq!(
            Ptr::to(&mut iterator.current_bytecode()),
            Ptr::to(&mut Bytecode::Return),
            Bytecode,
            Bytecode,
            c"iterator.current_bytecode()",
            c"Bytecode::kReturn",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            261
        );
        expect_eq!(
            Ptr::to(&mut iterator.current_offset()),
            offset.p(),
            i32,
            i32,
            c"iterator.current_offset()",
            c"offset",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            262
        );
        expect_eq_4!(
            Ptr::to(&mut iterator.current_operand_scale()),
            Ptr::to(&mut operand_scale::SINGLE),
            c"OperandScale::kSingle",
            c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc",
            263
        );
        check!(!iterator.done(), c"!iterator.done()");
        iterator.advance();
        check!(iterator.done(), c"iterator.done()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayIteratorTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratesBytecodeArray".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 26)).0), get_type_id_bytecode_array_iterator_test(), SuiteApiResolver::<BytecodeArrayIteratorTest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".p(), 26), SuiteApiResolver::<BytecodeArrayIteratorTest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-iterator-unittest.cc".p(), 26), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayIteratorTestIteratesBytecodeArrayTest>(TestFactoryImpl::<BytecodeArrayIteratorTestIteratesBytecodeArrayTest>::new_bytecode_array_iterator_test_iterates_bytecode_array_test())).0).release().cast())
    };
}

impl BytecodeArrayIteratorTestIteratesBytecodeArrayTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayIteratorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_ITERATOR_TEST_ITERATES_BYTECODE_ARRAY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayIteratorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: BytecodeArrayIteratorTestIteratesBytecodeArrayTestVtable {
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
