// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-writer-unittest.cc

use crate::lib::memory::{
    UniquePtrBytecodeArrayWriterUnittestComplexExampleTest,
    UniquePtrBytecodeArrayWriterUnittestDeadcodeEliminationTest,
    UniquePtrBytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest,
    UniquePtrBytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest,
    UniquePtrBytecodeArrayWriterUnittestSimpleExampleTest, UniquePtrDeathTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{check, check_eq, check_eq_3, check_eq_4, cmp_eq_impl_2, v8_fatal};
use crate::src::base::macros::arraysize;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::{
    FunctionEntryFilter, IterationFilter, PositionTableEntry, RecordingMode, SourcePositionTableIterator,
};
use crate::src::common::globals::{RELEASE_STORE, SYSTEM_POINTER_SIZE, kJSArgcReceiverSlots};
use crate::src::copies::base::logging::{cmp_eq_impl_isize_i32, cmp_eq_impl_u32, cmp_gt_impl_lhs_u32};
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::interpreter::bytecode_array_writer::BytecodeArrayWriter;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::Bytecode;
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_bytecode_array_writer_unittest;
use crate::test_::unittests::test_utils::{
    WithInternalIsolateMixin, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{always_true, make_and_register_test_info};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

macro_rules! r {
    ($i:expr) => {
        crate::src::interpreter::bytecode_register::Register::new($i).to_operand() as u32
    };
}
pub(crate) use r;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest {
    pub base: WithZoneMixinTestWithIsolate,
    pub constant_array_builder: ConstantArrayBuilder,
    pub bytecode_array_writer: BytecodeArrayWriter,
}

impl BytecodeArrayWriterUnittest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_WRITER_UNITTEST_VTABLE.0.0.slots as *const rt::Table;
        ConstantArrayBuilder::construct(
            &raw mut (*this).constant_array_builder,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
        );
        BytecodeArrayWriter::construct(
            &raw mut (*this).bytecode_array_writer,
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            &raw mut (*this).constant_array_builder,
            RecordingMode::RECORD_SOURCE_POSITIONS,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_WRITER_UNITTEST_VTABLE.0.0.slots as *const rt::Table;
        ConstantArrayBuilder::destroy(&raw mut (*this).constant_array_builder);
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }

    #[inline]
    pub unsafe fn writer(this: *mut Self) -> *mut BytecodeArrayWriter { &raw mut (*this).bytecode_array_writer }

    #[inline]
    pub unsafe fn bytecodes(this: *mut Self) -> *mut ZoneVector<u8> {
        BytecodeArrayWriter::bytecodes(Self::writer(this))
    }

    #[inline]
    pub unsafe fn constant_array_builder(this: *mut Self) -> *mut ConstantArrayBuilder {
        &raw mut (*this).constant_array_builder
    }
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
        type_info: std::ptr::null(),
        slots: BytecodeArrayWriterUnittestVtable {
            destroy: BytecodeArrayWriterUnittest::destroy,
            delete: |p0| unsafe {
                BytecodeArrayWriterUnittest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

impl BytecodeArrayWriterUnittest {
    pub unsafe fn write(this: *mut Self, bytecode: Bytecode, info: *mut BytecodeSourceInfo) {
        let mut node = BytecodeNode::new(bytecode, &mut { *info });
        BytecodeArrayWriter::write(Self::writer(this), &raw mut node);
    }

    pub unsafe fn write_u32(this: *mut Self, bytecode: Bytecode, operand0: u32, info: *mut BytecodeSourceInfo) {
        rt::local!(node = BytecodeNode::construct(bytecode, operand0, &mut { *info }));
        BytecodeArrayWriter::write(Self::writer(this), node);
    }

    pub unsafe fn write_u32_u32(
        this: *mut Self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        info: *mut BytecodeSourceInfo,
    ) {
        rt::local!(node = BytecodeNode::construct_with_operand1(bytecode, operand0, operand1, &mut { *info }));
        BytecodeArrayWriter::write(Self::writer(this), node);
    }

    pub unsafe fn write_u32_u32_u32(
        this: *mut Self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        operand2: u32,
        info: *mut BytecodeSourceInfo,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(bytecode, operand0, operand1, operand2, &mut {
                *info
            })
        );
        BytecodeArrayWriter::write(Self::writer(this), node);
    }

    pub unsafe fn write_u32_u32_u32_u32(
        this: *mut Self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        operand2: u32,
        operand3: u32,
        info: *mut BytecodeSourceInfo,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2_and_operand3(
                bytecode,
                operand0,
                operand1,
                operand2,
                operand3,
                &mut { *info }
            )
        );
        BytecodeArrayWriter::write(Self::writer(this), node);
    }

    pub unsafe fn write_jump(
        this: *mut Self,
        bytecode: Bytecode,
        label: *mut BytecodeLabel,
        info: *mut BytecodeSourceInfo,
    ) {
        rt::local!(node = BytecodeNode::construct(bytecode, 0, &mut { *info }));
        BytecodeArrayWriter::write_jump(Self::writer(this), node, label);
    }

    pub unsafe fn write_jump_u32(
        this: *mut Self,
        bytecode: Bytecode,
        label: *mut BytecodeLabel,
        operand1: u32,
        operand2: u32,
        info: *mut BytecodeSourceInfo,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(bytecode, 0, operand1, operand2, &mut { *info })
        );
        BytecodeArrayWriter::write_jump(Self::writer(this), node, label);
    }

    pub unsafe fn write_jump_loop(
        this: *mut Self,
        bytecode: Bytecode,
        loop_header: *mut BytecodeLoopHeader,
        depth: i32,
        feedback_index: i32,
        info: *mut BytecodeSourceInfo,
    ) {
        rt::local!(
            node = BytecodeNode::construct_with_operand1_and_operand2(
                bytecode,
                0,
                depth as u32,
                feedback_index as u32,
                &mut { *info }
            )
        );
        BytecodeArrayWriter::write_jump_loop(Self::writer(this), node, loop_header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestSimpleExampleTest {
    pub base: BytecodeArrayWriterUnittest,
}

impl BytecodeArrayWriterUnittestSimpleExampleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let _cmp = cmp_eq_impl_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"bytecodes()->size() == 0u");
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::with_source_position(55, true, true),
        );
        let _cmp = cmp_eq_impl_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            2,
        );
        rt::check!(_cmp, v8_fatal, c"bytecodes()->size() == 2u");
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Star,
            Register::new(20).to_operand() as u32,
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = cmp_eq_impl_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            4,
        );
        rt::check!(_cmp, v8_fatal, c"bytecodes()->size() == 4u");
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Ldar,
            Register::new(200).to_operand() as u32,
            &mut BytecodeSourceInfo::new(),
        );
        let _cmp = cmp_eq_impl_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            8,
        );
        rt::check!(_cmp, v8_fatal, c"bytecodes()->size() == 8u");
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Return,
            &mut BytecodeSourceInfo::with_source_position(70, true, true),
        );
        let _cmp = cmp_eq_impl_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            9,
        );
        rt::check!(_cmp, v8_fatal, c"bytecodes()->size() == 9u");
        check_eq_3!(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in 0..rt::len(EXPECTED_BYTES.p()) {
            let _cmp = cmp_eq_impl_2(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i,
                ),
                *(EXPECTED_BYTES.p() as *const u8).add(i),
            );
            rt::check!(_cmp, v8_fatal, c"bytecodes()->at(i) == expected_bytes[i]");
        }
        let bytecode_array = DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayWriter::to_bytecode_array::<
            Isolate,
            Factory,
        >(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            201,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::<TrustedByteArray>::from_handle(Factory::empty_trusted_byte_array(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::factory(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
        ));
        BytecodeArray::set_source_position_table(
            bytecode_array.arrow().arrow().arrow(),
            BytecodeArrayWriter::to_source_position_table_isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )
            .deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        check_eq_3!(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        let mut expected_positions: [PositionTableEntry; 2] =
            [PositionTableEntry::with_offset(0, 55, true, true), PositionTableEntry::with_offset(8, 70, true, true)];
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < arraysize!(expected_positions) {
            let expected = (&raw mut expected_positions as *mut PositionTableEntry).add(i) as *const PositionTableEntry;
            check_eq!(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = cmp_eq_impl_isize_i32(
                SourcePositionTableIterator::source_position(source_iterator).script_offset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq_4!(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            SourcePositionTableIterator::advance(source_iterator);
            i += 1;
        }
        check!(SourcePositionTableIterator::done(source_iterator), c"source_iterator.done()");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayWriterUnittestSimpleExampleTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayWriterUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SimpleExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            get_type_id_bytecode_array_writer_unittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                132,
            ),
            UniquePtrBytecodeArrayWriterUnittestSimpleExampleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayWriterUnittestSimpleExampleTest>>(TestFactoryImplVtable::<BytecodeArrayWriterUnittestSimpleExampleTest>::new_bytecode_array_writer_unittest_simple_example_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayWriterUnittest::construct(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_WRITER_UNITTEST_SIMPLE_EXAMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayWriterUnittest::destroy(this as *mut BytecodeArrayWriterUnittest);
    }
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
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittestSimpleExampleTestVtable {
        destroy: BytecodeArrayWriterUnittestSimpleExampleTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittestSimpleExampleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayWriterUnittestSimpleExampleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestComplexExampleTest {
    pub base: BytecodeArrayWriterUnittest,
}

impl BytecodeArrayWriterUnittestComplexExampleTest {
    pub unsafe fn test_body(this: *mut Self) {
        if EXPECTED_POSITIONS_GUARD.begin() {
            *EXPECTED_POSITIONS.start() = [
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
        ConstantArrayBuilder::insert(
            BytecodeArrayWriterUnittest::constant_array_builder(this as *mut BytecodeArrayWriterUnittest),
            Smi::zero(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaConstant,
            0,
            &mut BytecodeSourceInfo::with_source_position(42, true, true),
        );
        BytecodeArrayWriterUnittest::write_u32_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Add,
            r!(1),
            1,
            &mut BytecodeSourceInfo::with_source_position(42, false, true),
        );
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfUndefined,
            &raw mut jump_end_1,
            &mut BytecodeSourceInfo::with_source_position(68, true, true),
        );
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfNull,
            &raw mut jump_end_2,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::ToObject,
            r!(3),
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::ForInPrepare,
            r!(3),
            4,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaZero,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Star,
            r!(7),
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriter::bind_loop_header(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut loop_header,
        );
        BytecodeArrayWriterUnittest::write_jump_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfForInDone,
            &raw mut jump_end_3,
            r!(7),
            r!(6),
            &mut BytecodeSourceInfo::with_source_position(63, true, true),
        );
        BytecodeArrayWriterUnittest::write_u32_u32_u32_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::ForInNext,
            r!(3),
            r!(7),
            r!(4),
            1,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfUndefined,
            &raw mut jump_for_in,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Star,
            r!(0),
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Ldar,
            r!(0),
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Star,
            r!(2),
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Return,
            &mut BytecodeSourceInfo::with_source_position(85, true, true),
        );
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_for_in,
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::ForInStep,
            r!(7),
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_jump_loop(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpLoop,
            &raw mut loop_header,
            0,
            0,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_end_1,
        );
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_end_2,
        );
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_end_3,
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaUndefined,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Return,
            &mut BytecodeSourceInfo::with_source_position(85, true, true),
        );
        check_eq_3!(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(TEST_BODY_EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in 0..rt::len(TEST_BODY_EXPECTED_BYTES.p()) {
            check_eq!(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i
                ) as i32,
                *(TEST_BODY_EXPECTED_BYTES.p() as *const u8).add(i) as i32,
                c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])"
            );
        }
        let bytecode_array = DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayWriter::to_bytecode_array::<
            Isolate,
            Factory,
        >(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            8,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::<TrustedByteArray>::from_handle(Factory::empty_trusted_byte_array(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::factory(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
        ));
        BytecodeArray::set_source_position_table(
            bytecode_array.arrow().arrow().arrow(),
            BytecodeArrayWriter::to_source_position_table_isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )
            .deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < rt::len(EXPECTED_POSITIONS.p()) {
            let expected = (EXPECTED_POSITIONS.p() as *const PositionTableEntry).add(i);
            check_eq!(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = cmp_eq_impl_isize_i32(
                SourcePositionTableIterator::source_position(source_iterator).script_offset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq_4!(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            SourcePositionTableIterator::advance(source_iterator);
            i += 1;
        }
        check!(SourcePositionTableIterator::done(source_iterator), c"source_iterator.done()");
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_COMPLEX_EXAMPLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_complex_example_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_COMPLEX_EXAMPLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayWriterUnittestComplexExampleTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayWriterUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ComplexExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    181,
                );
                t_2.live()
            },
            get_type_id_bytecode_array_writer_unittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                181,
            ),
            UniquePtrBytecodeArrayWriterUnittestComplexExampleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayWriterUnittestComplexExampleTest>>(TestFactoryImplVtable::<BytecodeArrayWriterUnittestComplexExampleTest>::new_bytecode_array_writer_unittest_complex_example_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayWriterUnittest::construct(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_WRITER_UNITTEST_COMPLEX_EXAMPLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayWriterUnittest::destroy(this as *mut BytecodeArrayWriterUnittest);
    }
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
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittestComplexExampleTestVtable {
        destroy: BytecodeArrayWriterUnittestComplexExampleTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittestComplexExampleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayWriterUnittestComplexExampleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest {
    pub base: BytecodeArrayWriterUnittest,
}

impl BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !(*V8_FLAGS.p()).ignition_elide_noneffectful_bytecodes.to_bool() {
            return;
        }
        if TEST_BODY_EXPECTED_POSITIONS_GUARD.begin() {
            *TEST_BODY_EXPECTED_POSITIONS.start() = [
                PositionTableEntry::with_offset(0, 55, true, true),
                PositionTableEntry::with_offset(5, 60, false, true),
                PositionTableEntry::with_offset(7, 70, true, true),
                PositionTableEntry::with_offset(9, 75, true, true),
            ];
            TEST_BODY_EXPECTED_POSITIONS_GUARD.end();
        }
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::with_source_position(55, true, true),
        ); // Should be elided.
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Ldar,
            Register::new(20).to_operand() as u32,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Star,
            Register::new(20).to_operand() as u32,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Ldar,
            Register::new(20).to_operand() as u32,
            &mut BytecodeSourceInfo::new(),
        ); // Should be elided.
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::CreateMappedArguments,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::with_source_position(60, false, true),
        ); // Not elided due to source info.
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Ldar,
            Register::new(20).to_operand() as u32,
            &mut BytecodeSourceInfo::with_source_position(70, true, true),
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Return,
            &mut BytecodeSourceInfo::with_source_position(75, true, true),
        );
        check_eq_3!(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_BODY_EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in
            0..rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_BODY_EXPECTED_BYTES.p())
        {
            check_eq!(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i
                ) as i32,
                *(BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_BODY_EXPECTED_BYTES.p()
                    as *const u8)
                    .add(i) as i32,
                c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])"
            );
        }
        let bytecode_array = DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayWriter::to_bytecode_array::<
            Isolate,
            Factory,
        >(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            21,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::<TrustedByteArray>::from_handle(Factory::empty_trusted_byte_array(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::factory(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
        ));
        BytecodeArray::set_source_position_table(
            bytecode_array.arrow().arrow().arrow(),
            BytecodeArrayWriter::to_source_position_table_isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )
            .deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < rt::len(TEST_BODY_EXPECTED_POSITIONS.p()) {
            let expected = (TEST_BODY_EXPECTED_POSITIONS.p() as *const PositionTableEntry).add(i);
            check_eq!(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = cmp_eq_impl_isize_i32(
                SourcePositionTableIterator::source_position(source_iterator).script_offset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq_4!(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            SourcePositionTableIterator::advance(source_iterator);
            i += 1;
        }
        check!(SourcePositionTableIterator::done(source_iterator), c"source_iterator.done()");
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_elide_noneffectful_bytecodes_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayWriterUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"ElideNoneffectfulBytecodes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    264,
                );
                t_2.live()
            },
            get_type_id_bytecode_array_writer_unittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                264,
            ),
            UniquePtrBytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest>,
                >(TestFactoryImplVtable::<
                    BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest,
                >::new_bytecode_array_writer_unittest_elide_noneffectful_bytecodes_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayWriterUnittest::construct(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_WRITER_UNITTEST_ELIDE_NONEFFECTFUL_BYTECODES_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayWriterUnittest::destroy(this as *mut BytecodeArrayWriterUnittest);
    }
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
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTestVtable {
        destroy: BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayWriterUnittestElideNoneffectfulBytecodesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestDeadcodeEliminationTest {
    pub base: BytecodeArrayWriterUnittest,
}

impl BytecodeArrayWriterUnittestDeadcodeEliminationTest {
    pub unsafe fn test_body(this: *mut Self) {
        if BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS_GUARD.begin() {
            *BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS.start() = [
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
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::with_source_position(55, true, true),
        );
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Jump,
            &raw mut after_jump,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfFalse,
            &raw mut after_conditional_jump,
            &mut BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_jump,
        );
        // We would bind the after_conditional_jump label here, but the jump to it is
        // dead.
        check!(!after_conditional_jump.has_referrer_jump(), c"!after_conditional_jump.has_referrer_jump()");
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::with_source_position(65, true, true),
        );
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfFalse,
            &raw mut after_return,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Return,
            &mut BytecodeSourceInfo::with_source_position(75, true, true),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::with_source_position(100, true, true),
        ); // Dead code.
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_return,
        );
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfFalse,
            &raw mut after_throw,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Throw,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_throw,
        );
        BytecodeArrayWriterUnittest::write_jump(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::JumpIfFalse,
            &raw mut after_rethrow,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::ReThrow,
            &mut BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::write_u32(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::LdaSmi,
            127,
            &mut BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriter::bind_label(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_rethrow,
        );
        BytecodeArrayWriterUnittest::write(
            this as *mut BytecodeArrayWriterUnittest,
            Bytecode::Return,
            &mut BytecodeSourceInfo::new(),
        );
        check_eq_3!(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_BYTES.p()),
            c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))"
        );
        for i in 0..rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_BYTES.p()) {
            check_eq!(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i
                ) as i32,
                *(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_BYTES.p() as *const u8)
                    .add(i) as i32,
                c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])"
            );
        }
        let bytecode_array = DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayWriter::to_bytecode_array::<
            Isolate,
            Factory,
        >(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
            0,
            kJSArgcReceiverSlots as u16,
            0,
            DirectHandle::<TrustedByteArray>::from_handle(Factory::empty_trusted_byte_array(
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::factory(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )),
        ));
        BytecodeArray::set_source_position_table(
            bytecode_array.arrow().arrow().arrow(),
            BytecodeArrayWriter::to_source_position_table_isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >::isolate(
                    this as *const WithInternalIsolateMixin<
                        WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                    >,
                ),
            )
            .deref(),
            RELEASE_STORE,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        rt::local!(
            source_iterator = SourcePositionTableIterator::construct(
                BytecodeArray::source_position_table(bytecode_array.arrow().arrow().arrow()),
                IterationFilter::JavaScriptOnly,
                FunctionEntryFilter::SkipFunctionEntry
            )
        );
        let mut i: usize = 0;
        while i < rt::len(BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS.p()) {
            let expected = (BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_BODY_EXPECTED_POSITIONS.p()
                as *const PositionTableEntry)
                .add(i);
            check_eq!(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
                c"source_iterator.code_offset() == expected.code_offset"
            );
            let _cmp = cmp_eq_impl_isize_i32(
                SourcePositionTableIterator::source_position(source_iterator).script_offset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, v8_fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            check_eq_4!(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
                c"source_iterator.is_statement() == expected.is_statement"
            );
            SourcePositionTableIterator::advance(source_iterator);
            i += 1;
        }
        check!(SourcePositionTableIterator::done(source_iterator), c"source_iterator.done()");
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_deadcode_elimination_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayWriterUnittestDeadcodeEliminationTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayWriterUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"DeadcodeElimination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    314,
                );
                t_2.live()
            },
            get_type_id_bytecode_array_writer_unittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                314,
            ),
            UniquePtrBytecodeArrayWriterUnittestDeadcodeEliminationTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayWriterUnittestDeadcodeEliminationTest>>(TestFactoryImplVtable::<BytecodeArrayWriterUnittestDeadcodeEliminationTest>::new_bytecode_array_writer_unittest_deadcode_elimination_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayWriterUnittest::construct(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_WRITER_UNITTEST_DEADCODE_ELIMINATION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayWriterUnittest::destroy(this as *mut BytecodeArrayWriterUnittest);
    }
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
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittestDeadcodeEliminationTestVtable {
        destroy: BytecodeArrayWriterUnittestDeadcodeEliminationTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittestDeadcodeEliminationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayWriterUnittestDeadcodeEliminationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest {
    pub base: BytecodeArrayWriterUnittest,
}

impl BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(
            builder = HandlerTableBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        let handler_id = HandlerTableBuilder::new_handler_entry(builder);
        HandlerTableBuilder::set_try_region_start(builder, handler_id, 0);
        HandlerTableBuilder::set_try_region_end(builder, handler_id, 10);
        HandlerTableBuilder::set_handler_target(builder, handler_id, HandlerTable::LAZY_DEOPT as usize);
        let table = HandlerTableBuilder::to_handler_table::<Isolate, Factory>(
            builder,
            WithInternalIsolateMixin::<
                WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
            >::isolate(
                this as *const WithInternalIsolateMixin<
                    WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>,
                >,
            ),
        );
        let _cmp = cmp_gt_impl_lhs_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut TrustedFixedArrayBase::length(
                table.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
            )),
            0,
        );
        rt::check!(_cmp, v8_fatal, c"table->length().value() > 0u");
        rt::local!(
            invalid_builder = HandlerTableBuilder::construct(WithZoneMixinTestWithIsolate::zone(
                this as *mut WithZoneMixinTestWithIsolate
            ))
        );
        let invalid_handler_id = HandlerTableBuilder::new_handler_entry(invalid_builder);
        HandlerTableBuilder::set_try_region_start(invalid_builder, invalid_handler_id, 0);
        HandlerTableBuilder::set_try_region_end(invalid_builder, invalid_handler_id, 10);
        HandlerTableBuilder::set_handler_target(
            invalid_builder,
            invalid_handler_id,
            HandlerTable::LAZY_DEOPT as usize + 1,
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"invalid_builder.ToHandlerTable(isolate())".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                        399,
                        &raw mut gtest_dt,
                    )
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                HandlerTableBuilder::to_handler_table::<Isolate, Factory>(
                                    invalid_builder,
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
                                );
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                        399,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static BYTECODE_ARRAY_WRITER_UNITTEST_HANDLER_TABLE_BUILDER_OVERFLOW_CHECK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_bytecode_array_writer_unittest_handler_table_builder_overflow_check_test_test_info() {
    *BYTECODE_ARRAY_WRITER_UNITTEST_HANDLER_TABLE_BUILDER_OVERFLOW_CHECK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrBytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"BytecodeArrayWriterUnittest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"HandlerTableBuilderOverflowCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    383,
                );
                t_2.live()
            },
            get_type_id_bytecode_array_writer_unittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_set_up_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                383,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::get_tear_down_case_or_suite(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                383,
            ),
            UniquePtrBytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest>>(TestFactoryImplVtable::<BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest>::new_bytecode_array_writer_unittest_handler_table_builder_overflow_check_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        BytecodeArrayWriterUnittest::construct(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BYTECODE_ARRAY_WRITER_UNITTEST_HANDLER_TABLE_BUILDER_OVERFLOW_CHECK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        BytecodeArrayWriterUnittest::destroy(this as *mut BytecodeArrayWriterUnittest);
    }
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
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTestVtable {
        destroy: BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest::destroy,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: BytecodeArrayWriterUnittestHandlerTableBuilderOverflowCheckTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
