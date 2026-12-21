// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-writer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrBytecodeArrayWriterUnittestComplexExampleTest,
    UniquePtrBytecodeArrayWriterUnittestDeadcodeEliminationTest,
    UniquePtrBytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest,
    UniquePtrBytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest,
    UniquePtrBytecodeArrayWriterUnittestSimpleExampleTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_gt, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::{
    FunctionEntryFilter, IterationFilter, PositionTableEntry, RecordingMode, SourcePositionTableIterator,
};
use crate::src::common::globals::{RELEASE_STORE, SYSTEM_POINTER_SIZE, kJSArgcReceiverSlots};
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::interpreter::bytecode_array_writer::BytecodeArrayWriter;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_array_writer_unittest;
use crate::test_::unittests::test_utils::{InternalTestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::assert_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

macro_rules! r {
    ($i:expr) => {
        crate::src::interpreter::bytecode_register::Register::new($i).to_operand() as u32
    };
}
pub(crate) use r;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest {
    pub base: TestWithIsolateAndZone,
    pub constant_array_builder: ConstantArrayBuilder,
    pub bytecode_array_writer: BytecodeArrayWriter,
}

rt::derives!(BytecodeArrayWriterUnittest, base: TestWithIsolateAndZone);

impl BytecodeArrayWriterUnittest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ARRAY_WRITER_UNITTEST_VTABLE));
        self.constant_array_builder.construct(self.zone());
        self.bytecode_array_writer.construct(
            self.zone(),
            self.constant_array_builder.p(),
            RecordingMode::RECORD_SOURCE_POSITIONS,
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(BYTECODE_ARRAY_WRITER_UNITTEST_VTABLE));
        self.constant_array_builder.destroy();
        TestWithIsolateAndZone::destroy(self);
    }

    #[inline]
    pub unsafe fn writer(&self) -> Ptr<BytecodeArrayWriter> { self.bytecode_array_writer.p() }

    #[inline]
    pub unsafe fn bytecodes(&self) -> Ptr<ZoneVector<u8>> { self.writer().bytecodes() }

    #[inline]
    pub unsafe fn constant_array_builder(&self) -> Ptr<ConstantArrayBuilder> { self.constant_array_builder.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub set_up: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub tear_down: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub test_body: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub setup: unsafe fn(*mut BytecodeArrayWriterUnittest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_VTABLE: rt::Const<(rt::VTable<BytecodeArrayWriterUnittestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: BytecodeArrayWriterUnittestVtable {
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

impl BytecodeArrayWriterUnittest {
    pub unsafe fn write(&self, bytecode: Bytecode, info: Ptr<BytecodeSourceInfo>) {
        let mut node = BytecodeNode::new(bytecode, Ptr::to(&mut { *info }));
        self.writer().write(node.p());
    }

    pub unsafe fn write_u32(&self, bytecode: Bytecode, operand0: u32, info: Ptr<BytecodeSourceInfo>) {
        rt::local!(node = BytecodeNode::construct(bytecode, operand0, Ptr::to(&mut { *info })));
        self.writer().write(node);
    }

    pub unsafe fn write_u32_u32(
        &self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        info: Ptr<BytecodeSourceInfo>,
    ) {
        rt::local!(node = BytecodeNode::construct_with_operand1(bytecode, operand0, operand1, Ptr::to(&mut { *info })));
        self.writer().write(node);
    }

    pub unsafe fn write_u32_u32_u32(
        &self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        operand2: u32,
        info: Ptr<BytecodeSourceInfo>,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(
                bytecode,
                operand0,
                operand1,
                operand2,
                Ptr::to(&mut { *info })
            )
        );
        self.writer().write(node);
    }

    pub unsafe fn write_u32_u32_u32_u32(
        &self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        operand2: u32,
        operand3: u32,
        info: Ptr<BytecodeSourceInfo>,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                bytecode,
                operand0,
                operand1,
                operand2,
                operand3,
                Ptr::to(&mut { *info })
            )
        );
        self.writer().write(node);
    }

    pub unsafe fn write_jump(&self, bytecode: Bytecode, label: Ptr<BytecodeLabel>, info: Ptr<BytecodeSourceInfo>) {
        rt::local!(node = BytecodeNode::construct(bytecode, 0, Ptr::to(&mut { *info })));
        self.writer().write_jump(node, label);
    }

    pub unsafe fn write_jump_u32(
        &self,
        bytecode: Bytecode,
        label: Ptr<BytecodeLabel>,
        operand1: u32,
        operand2: u32,
        info: Ptr<BytecodeSourceInfo>,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(
                bytecode,
                0,
                operand1,
                operand2,
                Ptr::to(&mut { *info })
            )
        );
        self.writer().write_jump(node, label);
    }

    pub unsafe fn write_jump_loop(
        &self,
        bytecode: Bytecode,
        loop_header: Ptr<BytecodeLoopHeader>,
        depth: i32,
        feedback_index: i32,
        info: Ptr<BytecodeSourceInfo>,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(
                bytecode,
                0,
                depth as u32,
                feedback_index as u32,
                Ptr::to(&mut { *info })
            )
        );
        self.writer().write_jump_loop(node, loop_header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestSimpleExampleTest {
    pub base: BytecodeArrayWriterUnittest,
}

rt::derives!(BytecodeArrayWriterUnittestSimpleExampleTest, base: BytecodeArrayWriterUnittest);

impl BytecodeArrayWriterUnittestSimpleExampleTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.bytecodes().size(), 0, c"bytecodes()->size() == 0u");
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::with_source_position(55, true, true)));
        check_eq!(self.bytecodes().size(), 2, c"bytecodes()->size() == 2u");
        self.write_u32(Bytecode::Star, Register::new(20).to_operand() as u32, Ptr::to(&mut BytecodeSourceInfo::new()));
        check_eq!(self.bytecodes().size(), 4, c"bytecodes()->size() == 4u");
        self.write_u32(Bytecode::Ldar, Register::new(200).to_operand() as u32, Ptr::to(&mut BytecodeSourceInfo::new()));
        check_eq!(self.bytecodes().size(), 8, c"bytecodes()->size() == 8u");
        self.write(Bytecode::Return, Ptr::to(&mut BytecodeSourceInfo::with_source_position(70, true, true)));
        check_eq!(self.bytecodes().size(), 9, c"bytecodes()->size() == 9u");
        check_eq!(
            self.bytecodes().size(),
            rt::len(EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in 0..rt::len(EXPECTED_BYTES.p()) {
            check_eq!(
                *self.bytecodes().at_mut(i),
                *EXPECTED_BYTES.p().cast::<u8>().add(i),
                c"bytecodes()->at(i) == expected_bytes[i]"
            );
        }
        let bytecode_array = <DirectHandle<BytecodeArray>>::from_handle(self.writer().to_bytecode_array_isolate(
            InternalTestWithIsolate::isolate(self),
            201,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::from_handle(InternalTestWithIsolate::factory(self).empty_trusted_byte_array()),
        ));
        bytecode_array.set_source_position_table(
            self.writer().to_source_position_table_isolate(InternalTestWithIsolate::isolate(self)).deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        check_eq!(
            self.bytecodes().size(),
            rt::len(EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        let mut expected_positions: [PositionTableEntry; 2] =
            [PositionTableEntry::with_offset(0, 55, true, true), PositionTableEntry::with_offset(8, 70, true, true)];
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                bytecode_array.source_position_table(),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < arraysize!(expected_positions) {
            let expected = expected_positions.p().cast::<PositionTableEntry>().add(i);
            check_eq!(
                source_iterator.code_offset(),
                expected.code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = source_iterator.source_position().script_offset() as isize == expected.source_position;
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq!(
                source_iterator.is_statement(),
                expected.is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            source_iterator.advance();
            i += 1;
        }
        check!(source_iterator.done(), c"source_iterator.done()");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayWriterUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleExample".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 132)).0), get_type_id_bytecode_array_writer_unittest(), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 132), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 132), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayWriterUnittestSimpleExampleTest>(TestFactoryImpl::<BytecodeArrayWriterUnittestSimpleExampleTest>::new_bytecode_array_writer_unittest_simple_example_test())).0).release().cast())
    };
}

pub static EXPECTED_BYTES: rt::Const<[u8; 9]> = rt::Const::new([
    Bytecode::LdaSmi as u8,
    127,
    Bytecode::Star as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 20) as u8,
    Bytecode::Wide as u8,
    Bytecode::Ldar as u8,
    ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 200) >> (8i32 * 0)) as u8,
    ((UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 200) >> (8i32 * 1)) as u8,
    Bytecode::Return as u8,
]);

impl BytecodeArrayWriterUnittestSimpleExampleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayWriterUnittest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_WRITER_UNITTEST_SIMPLE_EXAMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayWriterUnittest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestSimpleExampleTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittestSimpleExampleTest),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittestSimpleExampleTest),
    pub set_up: unsafe fn(*mut BytecodeArrayWriterUnittestSimpleExampleTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayWriterUnittestSimpleExampleTest),
    pub test_body: unsafe fn(*mut BytecodeArrayWriterUnittestSimpleExampleTest),
    pub setup: unsafe fn(*mut BytecodeArrayWriterUnittestSimpleExampleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_SIMPLE_EXAMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittestSimpleExampleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeArrayWriterUnittestSimpleExampleTestVtable {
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
pub struct BytecodeArrayWriterUnittestComplexExampleTest {
    pub base: BytecodeArrayWriterUnittest,
}

rt::derives!(BytecodeArrayWriterUnittestComplexExampleTest, base: BytecodeArrayWriterUnittest);

impl BytecodeArrayWriterUnittestComplexExampleTest {
    pub unsafe fn test_body(&self) {
        if EXPECTED_POSITIONS_GUARD.begin() {
            *EXPECTED_POSITIONS.start().m() = [
                PositionTableEntry::with_offset(0, 42, true, true),
                PositionTableEntry::with_offset(2, 42, false, true),
                PositionTableEntry::with_offset(5, 68, true, true),
                PositionTableEntry::with_offset(17, 63, true, true),
                PositionTableEntry::with_offset(34, 85, true, true),
                PositionTableEntry::with_offset(42, 85, true, true),
            ];
            EXPECTED_POSITIONS_GUARD.end();
        }
        let mut loop_header = BytecodeLoopHeader::new();
        let mut jump_for_in = BytecodeLabel::new();
        let mut jump_end_1 = BytecodeLabel::new();
        let mut jump_end_2 = BytecodeLabel::new();
        let mut jump_end_3 = BytecodeLabel::new();
        self.constant_array_builder().insert(Smi::zero());
        self.write_u32(
            Bytecode::LdaConstant,
            0,
            Ptr::to(&mut BytecodeSourceInfo::with_source_position(42, true, true)),
        );
        self.write_u32_u32(
            Bytecode::Add,
            r!(1),
            1,
            Ptr::to(&mut BytecodeSourceInfo::with_source_position(42, false, true)),
        );
        self.write_jump(
            Bytecode::JumpIfUndefined,
            jump_end_1.p(),
            Ptr::to(&mut BytecodeSourceInfo::with_source_position(68, true, true)),
        );
        self.write_jump(Bytecode::JumpIfNull, jump_end_2.p(), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::ToObject, r!(3), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32_u32(Bytecode::ForInPrepare, r!(3), 4, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write(Bytecode::LdaZero, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::Star, r!(7), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.writer().bind_loop_header(loop_header.p());
        self.write_jump_u32(
            Bytecode::JumpIfForInDone,
            jump_end_3.p(),
            r!(7),
            r!(6),
            Ptr::to(&mut BytecodeSourceInfo::with_source_position(63, true, true)),
        );
        self.write_u32_u32_u32_u32(
            Bytecode::ForInNext,
            r!(3),
            r!(7),
            r!(4),
            1,
            Ptr::to(&mut BytecodeSourceInfo::new()),
        );
        self.write_jump(Bytecode::JumpIfUndefined, jump_for_in.p(), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::Star, r!(0), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::Ldar, r!(0), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::Star, r!(2), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write(Bytecode::Return, Ptr::to(&mut BytecodeSourceInfo::with_source_position(85, true, true)));
        self.writer().bind_label(jump_for_in.p());
        self.write_u32(Bytecode::ForInStep, r!(7), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_jump_loop(Bytecode::JumpLoop, loop_header.p(), 0, 0, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.writer().bind_label(jump_end_1.p());
        self.writer().bind_label(jump_end_2.p());
        self.writer().bind_label(jump_end_3.p());
        self.write(Bytecode::LdaUndefined, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write(Bytecode::Return, Ptr::to(&mut BytecodeSourceInfo::with_source_position(85, true, true)));
        check_eq!(
            self.bytecodes().size(),
            rt::len(TEST_BODY_EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in 0..rt::len(TEST_BODY_EXPECTED_BYTES.p()) {
            let _cmp = *self.bytecodes().at_mut(i) == *TEST_BODY_EXPECTED_BYTES.p().cast::<u8>().add(i);
            rt::check!(_cmp, v8_fatal, c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])");
        }
        let bytecode_array = <DirectHandle<BytecodeArray>>::from_handle(self.writer().to_bytecode_array_isolate(
            InternalTestWithIsolate::isolate(self),
            8,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::from_handle(InternalTestWithIsolate::factory(self).empty_trusted_byte_array()),
        ));
        bytecode_array.set_source_position_table(
            self.writer().to_source_position_table_isolate(InternalTestWithIsolate::isolate(self)).deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                bytecode_array.source_position_table(),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < rt::len(EXPECTED_POSITIONS.p()) {
            let expected = EXPECTED_POSITIONS.p().cast::<PositionTableEntry>().add(i);
            check_eq!(
                source_iterator.code_offset(),
                expected.code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = source_iterator.source_position().script_offset() as isize == expected.source_position;
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq!(
                source_iterator.is_statement(),
                expected.is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            source_iterator.advance();
            i += 1;
        }
        check!(source_iterator.done(), c"source_iterator.done()");
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_COMPLEX_EXAMPLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_complex_example_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_COMPLEX_EXAMPLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayWriterUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"ComplexExample".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 181)).0), get_type_id_bytecode_array_writer_unittest(), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 181), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 181), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayWriterUnittestComplexExampleTest>(TestFactoryImpl::<BytecodeArrayWriterUnittestComplexExampleTest>::new_bytecode_array_writer_unittest_complex_example_test())).0).release().cast())
    };
}

pub static TEST_BODY_EXPECTED_BYTES: rt::Const<[u8; 43]> = rt::Const::new([
    Bytecode::LdaConstant as u8,
    0,
    Bytecode::Add as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 1) as u8,
    1,
    Bytecode::JumpIfUndefined as u8,
    36,
    Bytecode::JumpIfNull as u8,
    34,
    Bytecode::ToObject as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 3) as u8,
    Bytecode::ForInPrepare as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 3) as u8,
    4,
    Bytecode::LdaZero as u8,
    Bytecode::Star as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 7) as u8,
    Bytecode::JumpIfForInDone as u8,
    24,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 7) as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 6) as u8,
    Bytecode::ForInNext as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 3) as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 7) as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 4) as u8,
    1,
    Bytecode::JumpIfUndefined as u8,
    9,
    Bytecode::Star as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 0) as u8,
    Bytecode::Ldar as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 0) as u8,
    Bytecode::Star as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 2) as u8,
    Bytecode::Return as u8,
    Bytecode::ForInStep as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 7) as u8,
    Bytecode::JumpLoop as u8,
    20,
    0,
    0,
    Bytecode::LdaUndefined as u8,
    Bytecode::Return as u8,
]);

pub static EXPECTED_POSITIONS: rt::Late<[PositionTableEntry; 6]> = rt::Late::zeroed();

pub static EXPECTED_POSITIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BytecodeArrayWriterUnittestComplexExampleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayWriterUnittest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_WRITER_UNITTEST_COMPLEX_EXAMPLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayWriterUnittest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestComplexExampleTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittestComplexExampleTest),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittestComplexExampleTest),
    pub set_up: unsafe fn(*mut BytecodeArrayWriterUnittestComplexExampleTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayWriterUnittestComplexExampleTest),
    pub test_body: unsafe fn(*mut BytecodeArrayWriterUnittestComplexExampleTest),
    pub setup: unsafe fn(*mut BytecodeArrayWriterUnittestComplexExampleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_COMPLEX_EXAMPLE_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittestComplexExampleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeArrayWriterUnittestComplexExampleTestVtable {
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
pub struct BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest {
    pub base: BytecodeArrayWriterUnittest,
}

rt::derives!(BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest, base: BytecodeArrayWriterUnittest);

impl BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest {
    pub unsafe fn test_body(&self) {
        if !V8_FLAGS.ignition_elide_noneffectful_bytecodes.to_value() {
            return;
        }
        if TEST_BODY_EXPECTED_POSITIONS_GUARD.begin() {
            *TEST_BODY_EXPECTED_POSITIONS.start().m() = [
                PositionTableEntry::with_offset(0, 55, true, true),
                PositionTableEntry::with_offset(5, 60, false, true),
                PositionTableEntry::with_offset(7, 70, true, true),
                PositionTableEntry::with_offset(9, 75, true, true),
            ];
            TEST_BODY_EXPECTED_POSITIONS_GUARD.end();
        }
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::with_source_position(55, true, true))); // Should be elided.
        self.write_u32(Bytecode::Ldar, Register::new(20).to_operand() as u32, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::Star, Register::new(20).to_operand() as u32, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::Ldar, Register::new(20).to_operand() as u32, Ptr::to(&mut BytecodeSourceInfo::new())); // Should be elided.
        self.write(Bytecode::CreateMappedArguments, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::with_source_position(60, false, true))); // Not elided due to source info.
        self.write_u32(
            Bytecode::Ldar,
            Register::new(20).to_operand() as u32,
            Ptr::to(&mut BytecodeSourceInfo::with_source_position(70, true, true)),
        );
        self.write(Bytecode::Return, Ptr::to(&mut BytecodeSourceInfo::with_source_position(75, true, true)));
        check_eq!(
            self.bytecodes().size(),
            rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_BODY_EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in
            0..rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_BODY_EXPECTED_BYTES.p())
        {
            let _cmp = *self.bytecodes().at_mut(i)
                == *BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_BODY_EXPECTED_BYTES
                    .p()
                    .cast::<u8>()
                    .add(i);
            rt::check!(_cmp, v8_fatal, c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])");
        }
        let bytecode_array = <DirectHandle<BytecodeArray>>::from_handle(self.writer().to_bytecode_array_isolate(
            InternalTestWithIsolate::isolate(self),
            21,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::from_handle(InternalTestWithIsolate::factory(self).empty_trusted_byte_array()),
        ));
        bytecode_array.set_source_position_table(
            self.writer().to_source_position_table_isolate(InternalTestWithIsolate::isolate(self)).deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                bytecode_array.source_position_table(),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < rt::len(TEST_BODY_EXPECTED_POSITIONS.p()) {
            let expected = TEST_BODY_EXPECTED_POSITIONS.p().cast::<PositionTableEntry>().add(i);
            check_eq!(
                source_iterator.code_offset(),
                expected.code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = source_iterator.source_position().script_offset() as isize == expected.source_position;
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq!(
                source_iterator.is_statement(),
                expected.is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            source_iterator.advance();
            i += 1;
        }
        check!(source_iterator.done(), c"source_iterator.done()");
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_elide_noneffectful_bytecodes_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayWriterUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"ElideNoneffectfulBytecodes".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 264)).0), get_type_id_bytecode_array_writer_unittest(), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 264), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 264), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest>(TestFactoryImpl::<BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest>::new_bytecode_array_writer_unittest_elide_noneffectful_bytecodes_test())).0).release().cast())
    };
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_BODY_EXPECTED_BYTES: rt::Const<
    [u8; 10],
> = rt::Const::new([
    Bytecode::Ldar as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 20) as u8,
    Bytecode::Star as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 20) as u8,
    Bytecode::CreateMappedArguments as u8,
    Bytecode::LdaSmi as u8,
    127,
    Bytecode::Ldar as u8,
    (UnoptimizedFrameConstants::REGISTER_FILE_FROM_FP / SYSTEM_POINTER_SIZE - 20) as u8,
    Bytecode::Return as u8,
]);

pub static TEST_BODY_EXPECTED_POSITIONS: rt::Late<[PositionTableEntry; 4]> = rt::Late::zeroed();

pub static TEST_BODY_EXPECTED_POSITIONS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayWriterUnittest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayWriterUnittest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest),
    pub set_up: unsafe fn(*mut BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest),
    pub test_body: unsafe fn(*mut BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest),
    pub setup:
        unsafe fn(*mut BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTestVtable {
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
pub struct BytecodeArrayWriterUnittestDeadcodeEliminationTest {
    pub base: BytecodeArrayWriterUnittest,
}

rt::derives!(BytecodeArrayWriterUnittestDeadcodeEliminationTest, base: BytecodeArrayWriterUnittest);

impl BytecodeArrayWriterUnittestDeadcodeEliminationTest {
    pub unsafe fn test_body(&self) {
        if BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS_GUARD.begin() {
            *BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS.start().m() = [
                PositionTableEntry::with_offset(0, 55, true, true),
                PositionTableEntry::with_offset(4, 65, true, true),
                PositionTableEntry::with_offset(8, 75, true, true),
            ];
            BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS_GUARD.end();
        }
        let mut after_jump = BytecodeLabel::new();
        let mut after_conditional_jump = BytecodeLabel::new();
        let mut after_return = BytecodeLabel::new();
        let mut after_throw = BytecodeLabel::new();
        let mut after_rethrow = BytecodeLabel::new();
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::with_source_position(55, true, true)));
        self.write_jump(Bytecode::Jump, after_jump.p(), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::new())); // Dead code.
        self.write_jump(Bytecode::JumpIfFalse, after_conditional_jump.p(), Ptr::to(&mut BytecodeSourceInfo::new())); // Dead code.
        self.writer().bind_label(after_jump.p());
        // We would bind the after_conditional_jump label here, but the jump to it is
        // dead.
        check!(!after_conditional_jump.has_referrer_jump(), c"!after_conditional_jump.has_referrer_jump()");
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::with_source_position(65, true, true)));
        self.write_jump(Bytecode::JumpIfFalse, after_return.p(), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write(Bytecode::Return, Ptr::to(&mut BytecodeSourceInfo::with_source_position(75, true, true)));
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::with_source_position(100, true, true))); // Dead code.
        self.writer().bind_label(after_return.p());
        self.write_jump(Bytecode::JumpIfFalse, after_throw.p(), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write(Bytecode::Throw, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::new())); // Dead code.
        self.writer().bind_label(after_throw.p());
        self.write_jump(Bytecode::JumpIfFalse, after_rethrow.p(), Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write(Bytecode::ReThrow, Ptr::to(&mut BytecodeSourceInfo::new()));
        self.write_u32(Bytecode::LdaSmi, 127, Ptr::to(&mut BytecodeSourceInfo::new())); // Dead code.
        self.writer().bind_label(after_rethrow.p());
        self.write(Bytecode::Return, Ptr::to(&mut BytecodeSourceInfo::new()));
        check_eq!(
            self.bytecodes().size(),
            rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in 0..rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_BYTES.p()) {
            let _cmp = *self.bytecodes().at_mut(i)
                == *BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_BYTES
                    .p()
                    .cast::<u8>()
                    .add(i);
            rt::check!(_cmp, v8_fatal, c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])");
        }
        let bytecode_array = <DirectHandle<BytecodeArray>>::from_handle(self.writer().to_bytecode_array_isolate(
            InternalTestWithIsolate::isolate(self),
            0,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::from_handle(InternalTestWithIsolate::factory(self).empty_trusted_byte_array()),
        ));
        bytecode_array.set_source_position_table(
            self.writer().to_source_position_table_isolate(InternalTestWithIsolate::isolate(self)).deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                bytecode_array.source_position_table(),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS.p()) {
            let expected = BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS
                .p()
                .cast::<PositionTableEntry>()
                .add(i);
            check_eq!(
                source_iterator.code_offset(),
                expected.code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = source_iterator.source_position().script_offset() as isize == expected.source_position;
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq!(
                source_iterator.is_statement(),
                expected.is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            source_iterator.advance();
            i += 1;
        }
        check!(source_iterator.done(), c"source_iterator.done()");
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_deadcode_elimination_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayWriterUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"DeadcodeElimination".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 314)).0), get_type_id_bytecode_array_writer_unittest(), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 314), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 314), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayWriterUnittestDeadcodeEliminationTest>(TestFactoryImpl::<BytecodeArrayWriterUnittestDeadcodeEliminationTest>::new_bytecode_array_writer_unittest_deadcode_elimination_test())).0).release().cast())
    };
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_BYTES: rt::Const<[u8; 16]> =
    rt::Const::new([
        Bytecode::LdaSmi as u8,
        127,
        Bytecode::Jump as u8,
        2,
        Bytecode::LdaSmi as u8,
        127,
        Bytecode::JumpIfFalse as u8,
        3,
        Bytecode::Return as u8,
        Bytecode::JumpIfFalse as u8,
        3,
        Bytecode::Throw as u8,
        Bytecode::JumpIfFalse as u8,
        3,
        Bytecode::ReThrow as u8,
        Bytecode::Return as u8,
    ]);

pub static BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS: rt::Late<
    [PositionTableEntry; 3],
> = rt::Late::zeroed();

pub static BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS_GUARD:
    rt::StaticGuard = rt::StaticGuard::new();

impl BytecodeArrayWriterUnittestDeadcodeEliminationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayWriterUnittest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayWriterUnittest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestDeadcodeEliminationTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittestDeadcodeEliminationTest),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittestDeadcodeEliminationTest),
    pub set_up: unsafe fn(*mut BytecodeArrayWriterUnittestDeadcodeEliminationTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayWriterUnittestDeadcodeEliminationTest),
    pub test_body: unsafe fn(*mut BytecodeArrayWriterUnittestDeadcodeEliminationTest),
    pub setup: unsafe fn(*mut BytecodeArrayWriterUnittestDeadcodeEliminationTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittestDeadcodeEliminationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeArrayWriterUnittestDeadcodeEliminationTestVtable {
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
pub struct BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest {
    pub base: BytecodeArrayWriterUnittest,
}

rt::derives!(BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest, base: BytecodeArrayWriterUnittest);

impl BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::local!(builder = HandlerTableBuilder::construct(self.zone()));
        let handler_id = builder.new_handler_entry();
        builder.set_try_region_start(handler_id, 0);
        builder.set_try_region_end(handler_id, 10);
        builder.set_handler_target(handler_id, HandlerTable::LAZY_DEOPT as usize);
        let table = builder.to_handler_table_isolate(InternalTestWithIsolate::isolate(self));
        check_gt!(*Ptr::to(&mut table.length()).value_move(), 0, c"table->length().value() > 0u");
        rt::local!(invalid_builder = HandlerTableBuilder::construct(self.zone()));
        let invalid_handler_id = invalid_builder.new_handler_entry();
        invalid_builder.set_try_region_start(invalid_handler_id, 0);
        invalid_builder.set_try_region_end(invalid_handler_id, 10);
        invalid_builder.set_handler_target(invalid_handler_id, HandlerTable::LAZY_DEOPT as usize + 1);
        assert_death_if_supported!(
            invalid_builder.to_handler_table_isolate(InternalTestWithIsolate::isolate(self)),
            Ptr::new(rt::EMPTY.as_ptr()),
            jump,
            c"invalid_builder.ToHandlerTable(isolate())",
            c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc",
            399
        );
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_HANDLER_TABLE_BUILDER_OVERFLOW_CHECK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_handler_table_builder_overflow_check_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_HANDLER_TABLE_BUILDER_OVERFLOW_CHECK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"BytecodeArrayWriterUnittest".p(), rt::zeroed!(allocator<i8>))).0), c"HandlerTableBuilderOverflowCheck".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 383)).0), get_type_id_bytecode_array_writer_unittest(), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 383), SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".p(), 383), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrBytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest>(TestFactoryImpl::<BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest>::new_bytecode_array_writer_unittest_handler_table_builder_overflow_check_test())).0).release().cast())
    };
}

impl BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest {
    #[inline]
    pub unsafe fn construct(&self) {
        BytecodeArrayWriterUnittest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(BYTECODE_ARRAY_WRITER_UNITTEST_HANDLER_TABLE_BUILDER_OVERFLOW_CHECK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { BytecodeArrayWriterUnittest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTestVtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest),
    pub set_up: unsafe fn(*mut BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest),
    pub tear_down: unsafe fn(*mut BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest),
    pub test_body: unsafe fn(*mut BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest),
    pub setup: unsafe fn(
        *mut BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_HANDLER_TABLE_BUILDER_OVERFLOW_CHECK_TEST_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTestVtable {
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
