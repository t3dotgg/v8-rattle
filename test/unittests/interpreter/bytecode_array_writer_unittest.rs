// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/interpreter/bytecode-array-writer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_a97d_ba97d, make_unique_T_712, unique_ptr_4134, unique_ptr_7c90, unique_ptr_96b3,
    unique_ptr_DeathTest, unique_ptr_fb1d,
};
use crate::lib::string::string;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_usize_usize, V8_Fatal, base_CmpEQImpl_T_T_424_16181, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::handler_table::HandlerTable;
use crate::src::codegen::source_position_table::{
    PositionTableEntry, SourcePositionTableBuilder, SourcePositionTableIterator,
};
use crate::src::common::globals::{kJSArgcReceiverSlots, kReleaseStore, kSystemPointerSize};
use crate::src::copies::base::logging::{CmpEQImpl_i32_isize, CmpEQImpl_usize_u32, CmpGTImpl_u32_u32};
use crate::src::execution::frame_constants::UnoptimizedFrameConstants;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::interpreter::bytecode_array_writer::BytecodeArrayWriter;
use crate::src::interpreter::bytecode_label::{BytecodeLabel, BytecodeLoopHeader};
use crate::src::interpreter::bytecode_node::BytecodeNode;
use crate::src::interpreter::bytecode_register::Register;
use crate::src::interpreter::bytecode_source_info::BytecodeSourceInfo;
use crate::src::interpreter::bytecodes::{Bytecode, bytecode};
use crate::src::interpreter::constant_array_builder::ConstantArrayBuilder;
use crate::src::interpreter::handler_table_builder::HandlerTableBuilder;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::fixed_array_base::TrustedFixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::objects::UPDATE_WRITE_BARRIER;
use crate::src::objects::smi::Smi;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_BytecodeArrayWriterUnittest;
use crate::test_::unittests::test_utils::{
    TestWithIsolateAndZone, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithIsolateMixin_TestWithPlatform,
    WithIsolateScopeMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest {
    pub base: TestWithIsolateAndZone,
    pub constant_array_builder_: ConstantArrayBuilder,
    pub bytecode_array_writer_: BytecodeArrayWriter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub SetUp: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub TearDown: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub TestBody: unsafe fn(*mut BytecodeArrayWriterUnittest),
    pub Setup: unsafe fn(*mut BytecodeArrayWriterUnittest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayWriterUnittest_VTABLE: rt::Const<(rt::VTable<BytecodeArrayWriterUnittest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytecodeArrayWriterUnittest_vtable {
            destroy: BytecodeArrayWriterUnittest::dtor,
            delete: |p0| unsafe {
                BytecodeArrayWriterUnittest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytecodeArrayWriterUnittest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TestWithIsolateAndZone::internal_ctor_19131(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = &raw const BytecodeArrayWriterUnittest_VTABLE.0.0.slots as *const rt::Table;
        ConstantArrayBuilder::ctor(
            &raw mut (*this).constant_array_builder_,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        BytecodeArrayWriter::ctor(
            &raw mut (*this).bytecode_array_writer_,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            &raw mut (*this).constant_array_builder_,
            SourcePositionTableBuilder::RECORD_SOURCE_POSITIONS,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) = &raw const BytecodeArrayWriterUnittest_VTABLE.0.0.slots as *const rt::Table;
        ConstantArrayBuilder::dtor(&raw mut (*this).constant_array_builder_);
        TestWithIsolateAndZone::internal_dtor_8de5d(this as *mut TestWithIsolateAndZone);
    }

    #[inline]
    pub unsafe fn writer(this: *mut Self) -> *mut BytecodeArrayWriter { &raw mut (*this).bytecode_array_writer_ }

    #[inline]
    pub unsafe fn bytecodes(this: *mut Self) -> *mut ZoneVector<u8> {
        BytecodeArrayWriter::bytecodes(Self::writer(this))
    }

    #[inline]
    pub unsafe fn constant_array_builder(this: *mut Self) -> *mut ConstantArrayBuilder {
        &raw mut (*this).constant_array_builder_
    }

    pub unsafe fn Write(this: *mut Self, bytecode: Bytecode, info: BytecodeSourceInfo) {
        let mut node = BytecodeNode::new(bytecode, info);
        BytecodeArrayWriter::Write(Self::writer(this), &raw mut node);
    }

    pub unsafe fn Write_Bytecode_u32_BytecodeSourceInfo(
        this: *mut Self,
        bytecode: Bytecode,
        operand0: u32,
        info: BytecodeSourceInfo,
    ) {
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor(node, bytecode, operand0, info);
        BytecodeArrayWriter::Write(Self::writer(this), node);
    }

    pub unsafe fn Write_Bytecode_u32_u32_BytecodeSourceInfo(
        this: *mut Self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        info: BytecodeSourceInfo,
    ) {
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_BytecodeSourceInfo(node, bytecode, operand0, operand1, info);
        BytecodeArrayWriter::Write(Self::writer(this), node);
    }

    pub unsafe fn Write_Bytecode_u32_u32_u32_BytecodeSourceInfo(
        this: *mut Self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        operand2: u32,
        info: BytecodeSourceInfo,
    ) {
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_BytecodeSourceInfo(node, bytecode, operand0, operand1, operand2, info);
        BytecodeArrayWriter::Write(Self::writer(this), node);
    }

    pub unsafe fn Write_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
        this: *mut Self,
        bytecode: Bytecode,
        operand0: u32,
        operand1: u32,
        operand2: u32,
        operand3: u32,
        info: BytecodeSourceInfo,
    ) {
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            node, bytecode, operand0, operand1, operand2, operand3, info,
        );
        BytecodeArrayWriter::Write(Self::writer(this), node);
    }

    pub unsafe fn WriteJump(this: *mut Self, bytecode: Bytecode, label: *mut BytecodeLabel, info: BytecodeSourceInfo) {
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor(node, bytecode, 0, info);
        BytecodeArrayWriter::WriteJump(Self::writer(this), node, label);
    }

    pub unsafe fn WriteJump_u32(
        this: *mut Self,
        bytecode: Bytecode,
        label: *mut BytecodeLabel,
        operand1: u32,
        operand2: u32,
        info: BytecodeSourceInfo,
    ) {
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_BytecodeSourceInfo(node, bytecode, 0, operand1, operand2, info);
        BytecodeArrayWriter::WriteJump(Self::writer(this), node, label);
    }

    pub unsafe fn WriteJumpLoop(
        this: *mut Self,
        bytecode: Bytecode,
        loop_header: *mut BytecodeLoopHeader,
        depth: i32,
        feedback_index: i32,
        info: BytecodeSourceInfo,
    ) {
        rt::local!(node, BytecodeNode);
        BytecodeNode::ctor_Bytecode_u32_u32_u32_BytecodeSourceInfo(
            node,
            bytecode,
            0,
            depth as u32,
            feedback_index as u32,
            info,
        );
        BytecodeArrayWriter::WriteJumpLoop(Self::writer(this), node, loop_header);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_SimpleExample_Test {
    pub base: BytecodeArrayWriterUnittest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_SimpleExample_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittest_SimpleExample_Test),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittest_SimpleExample_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayWriterUnittest_SimpleExample_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayWriterUnittest_SimpleExample_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayWriterUnittest_SimpleExample_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayWriterUnittest_SimpleExample_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayWriterUnittest_SimpleExample_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittest_SimpleExample_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittest_SimpleExample_Test_vtable {
        destroy: BytecodeArrayWriterUnittest_SimpleExample_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittest_SimpleExample_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayWriterUnittest_SimpleExample_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayWriterUnittest_SimpleExample_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayWriterUnittest::ctor(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayWriterUnittest_SimpleExample_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpEQImpl_usize_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == 0u");
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new_i32(55, true, true),
        );
        let _cmp = CmpEQImpl_usize_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == 2u");
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kStar,
            Register::new(20).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        let _cmp = CmpEQImpl_usize_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            4,
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == 4u");
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdar,
            Register::new(200).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        let _cmp = CmpEQImpl_usize_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            8,
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == 8u");
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kReturn,
            BytecodeSourceInfo::new_i32(70, true, true),
        );
        let _cmp = CmpEQImpl_usize_u32(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            9,
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == 9u");
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(BytecodeArrayWriterUnittest_SimpleExample_Test_TestBody_expected_bytes.p()),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))");
        for i in 0..rt::len(BytecodeArrayWriterUnittest_SimpleExample_Test_TestBody_expected_bytes.p()) {
            let _cmp = base_CmpEQImpl_T_T_424_16181(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i,
                ),
                *(BytecodeArrayWriterUnittest_SimpleExample_Test_TestBody_expected_bytes.p() as *const u8).add(i),
            );
            rt::check!(_cmp, V8_Fatal, c"bytecodes()->at(i) == expected_bytes[i]");
        }
        let bytecode_array =
            DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(BytecodeArrayWriter::ToBytecodeArray_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                201,
                kJSArgcReceiverSlots as u16,
                0,
                DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(Factory::empty_trusted_byte_array(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )),
            ));
        BytecodeArray::set_source_position_table(
            bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            BytecodeArrayWriter::ToSourcePositionTable_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_6bcd5(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(BytecodeArrayWriterUnittest_SimpleExample_Test_TestBody_expected_bytes.p()),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))");
        let mut expected_positions: [PositionTableEntry; 2] =
            [PositionTableEntry::new_i32(0, 55, true, true), PositionTableEntry::new_i32(8, 70, true, true)];
        rt::local!(source_iterator, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            source_iterator,
            BytecodeArray::SourcePositionTable(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        let mut i: usize = 0;
        while i < rt::len(&raw const expected_positions) {
            let expected = (&raw mut expected_positions as *mut PositionTableEntry).add(i) as *const PositionTableEntry;
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.code_offset() == expected.code_offset");
            let _cmp = CmpEQImpl_i32_isize(
                SourcePositionTableIterator::source_position(source_iterator).ScriptOffset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            let _cmp = CmpEQImpl_bool_bool(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.is_statement() == expected.is_statement");
            SourcePositionTableIterator::Advance(source_iterator);
            i = i.wrapping_add(1);
        }
        rt::check!(SourcePositionTableIterator::done(source_iterator), V8_Fatal, c"source_iterator.done()");
    }
}

pub static BytecodeArrayWriterUnittest_SimpleExample_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayWriterUnittest_SimpleExample_Test_test_info_() {
    *BytecodeArrayWriterUnittest_SimpleExample_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_96b3);
        string::ctor_0(t_1.p(), c"BytecodeArrayWriterUnittest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeArrayWriterUnittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_96b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayWriterUnittest_SimpleExample_Test>>(
                    TestFactoryImpl::<BytecodeArrayWriterUnittest_SimpleExample_Test>::internal_new_b562b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayWriterUnittest_SimpleExample_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayWriterUnittest::dtor(this as *mut BytecodeArrayWriterUnittest); }
}

pub static BytecodeArrayWriterUnittest_SimpleExample_Test_TestBody_expected_bytes: rt::Const<[u8; 9]> =
    rt::Const::new([
        bytecode::kLdaSmi,
        127,
        bytecode::kStar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 20) as u8,
        bytecode::kWide,
        bytecode::kLdar,
        ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 200) >> (8i32 * 0)) as u8,
        ((UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 200) >> (8i32 * 1)) as u8,
        bytecode::kReturn,
    ]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_ComplexExample_Test {
    pub base: BytecodeArrayWriterUnittest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_ComplexExample_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittest_ComplexExample_Test),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittest_ComplexExample_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayWriterUnittest_ComplexExample_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayWriterUnittest_ComplexExample_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayWriterUnittest_ComplexExample_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayWriterUnittest_ComplexExample_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayWriterUnittest_ComplexExample_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittest_ComplexExample_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittest_ComplexExample_Test_vtable {
        destroy: BytecodeArrayWriterUnittest_ComplexExample_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittest_ComplexExample_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayWriterUnittest_ComplexExample_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayWriterUnittest_ComplexExample_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayWriterUnittest::ctor(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayWriterUnittest_ComplexExample_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_positions_guard.begin() {
            *BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_positions.start() = [
                PositionTableEntry::new_i32(0, 42, true, true),
                PositionTableEntry::new_i32(2, 42, false, true),
                PositionTableEntry::new_i32(5, 68, true, true),
                PositionTableEntry::new_i32(17, 63, true, true),
                PositionTableEntry::new_i32(34, 85, true, true),
                PositionTableEntry::new_i32(42, 85, true, true),
            ];
            BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_positions_guard.end();
        }
        let mut loop_header = BytecodeLoopHeader::new();
        let mut jump_for_in = BytecodeLabel::new();
        let mut jump_end_1 = BytecodeLabel::new();
        let mut jump_end_2 = BytecodeLabel::new();
        let mut jump_end_3 = BytecodeLabel::new();
        ConstantArrayBuilder::Insert_Tagged_Smi(
            BytecodeArrayWriterUnittest::constant_array_builder(this as *mut BytecodeArrayWriterUnittest),
            Smi::zero(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaConstant,
            0,
            BytecodeSourceInfo::new_i32(42, true, true),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kAdd,
            Register::new(1).ToOperand() as u32,
            1,
            BytecodeSourceInfo::new_i32(42, false, true),
        );
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfUndefined,
            &raw mut jump_end_1,
            BytecodeSourceInfo::new_i32(68, true, true),
        );
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfNull,
            &raw mut jump_end_2,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kToObject,
            Register::new(3).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kForInPrepare,
            Register::new(3).ToOperand() as u32,
            4,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaZero,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kStar,
            Register::new(7).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriter::BindLoopHeader(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut loop_header,
        );
        BytecodeArrayWriterUnittest::WriteJump_u32(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfForInDone,
            &raw mut jump_end_3,
            Register::new(7).ToOperand() as u32,
            Register::new(6).ToOperand() as u32,
            BytecodeSourceInfo::new_i32(63, true, true),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_u32_u32_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kForInNext,
            Register::new(3).ToOperand() as u32,
            Register::new(7).ToOperand() as u32,
            Register::new(4).ToOperand() as u32,
            1,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfUndefined,
            &raw mut jump_for_in,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kStar,
            Register::new(0).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdar,
            Register::new(0).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kStar,
            Register::new(2).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kReturn,
            BytecodeSourceInfo::new_i32(85, true, true),
        );
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_for_in,
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kForInStep,
            Register::new(7).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::WriteJumpLoop(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpLoop,
            &raw mut loop_header,
            0,
            0,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_end_1,
        );
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_end_2,
        );
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut jump_end_3,
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaUndefined,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kReturn,
            BytecodeSourceInfo::new_i32(85, true, true),
        );
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_bytes.p()),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))");
        for i in 0..rt::len(BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_bytes.p()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i,
                ) as i32,
                *(BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_bytes.p() as *const u8).add(i)
                    as i32,
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])");
        }
        let bytecode_array =
            DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(BytecodeArrayWriter::ToBytecodeArray_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                8,
                kJSArgcReceiverSlots as u16,
                0,
                DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(Factory::empty_trusted_byte_array(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )),
            ));
        BytecodeArray::set_source_position_table(
            bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            BytecodeArrayWriter::ToSourcePositionTable_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_6bcd5(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        rt::local!(source_iterator, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            source_iterator,
            BytecodeArray::SourcePositionTable(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        let mut i: usize = 0;
        while i < rt::len(BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_positions.p()) {
            let expected = (BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_positions.p()
                as *const PositionTableEntry)
                .add(i);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.code_offset() == expected.code_offset");
            let _cmp = CmpEQImpl_i32_isize(
                SourcePositionTableIterator::source_position(source_iterator).ScriptOffset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            let _cmp = CmpEQImpl_bool_bool(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.is_statement() == expected.is_statement");
            SourcePositionTableIterator::Advance(source_iterator);
            i = i.wrapping_add(1);
        }
        rt::check!(SourcePositionTableIterator::done(source_iterator), V8_Fatal, c"source_iterator.done()");
    }
}

pub static BytecodeArrayWriterUnittest_ComplexExample_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayWriterUnittest_ComplexExample_Test_test_info_() {
    *BytecodeArrayWriterUnittest_ComplexExample_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a97d_ba97d);
        string::ctor_0(t_1.p(), c"BytecodeArrayWriterUnittest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ComplexExample".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeArrayWriterUnittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                181,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                181,
            ),
            __Cr_unique_ptr_a97d_ba97d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayWriterUnittest_ComplexExample_Test>>(
                    TestFactoryImpl::<BytecodeArrayWriterUnittest_ComplexExample_Test>::internal_new_ea4da(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayWriterUnittest_ComplexExample_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayWriterUnittest::dtor(this as *mut BytecodeArrayWriterUnittest); }
}

pub static BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_bytes: rt::Const<[u8; 43]> =
    rt::Const::new([
        bytecode::kLdaConstant,
        0,
        bytecode::kAdd,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 1) as u8,
        1,
        bytecode::kJumpIfUndefined,
        36,
        bytecode::kJumpIfNull,
        34,
        bytecode::kToObject,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 3) as u8,
        bytecode::kForInPrepare,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 3) as u8,
        4,
        bytecode::kLdaZero,
        bytecode::kStar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 7) as u8,
        bytecode::kJumpIfForInDone,
        24,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 7) as u8,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 6) as u8,
        bytecode::kForInNext,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 3) as u8,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 7) as u8,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 4) as u8,
        1,
        bytecode::kJumpIfUndefined,
        9,
        bytecode::kStar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 0) as u8,
        bytecode::kLdar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 0) as u8,
        bytecode::kStar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 2) as u8,
        bytecode::kReturn,
        bytecode::kForInStep,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 7) as u8,
        bytecode::kJumpLoop,
        20,
        0,
        0,
        bytecode::kLdaUndefined,
        bytecode::kReturn,
    ]);

pub static BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_positions: rt::Late<
    [PositionTableEntry; 6],
> = rt::Late::zeroed();

pub static BytecodeArrayWriterUnittest_ComplexExample_Test_TestBody_expected_positions_guard: rt::StaticGuard =
    rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test {
    pub base: BytecodeArrayWriterUnittest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test),
    pub Setup: unsafe fn(
        *mut BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_vtable {
        destroy: BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayWriterUnittest::ctor(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if !(*v8_flags.p()).ignition_elide_noneffectful_bytecodes.to_bool() {
            return;
        }
        if BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_positions_guard.begin() {
            *BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_positions.start() = [
                PositionTableEntry::new_i32(0, 55, true, true),
                PositionTableEntry::new_i32(5, 60, false, true),
                PositionTableEntry::new_i32(7, 70, true, true),
                PositionTableEntry::new_i32(9, 75, true, true),
            ];
            BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_positions_guard.end();
        }
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new_i32(55, true, true),
        ); // Should be elided.
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdar,
            Register::new(20).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kStar,
            Register::new(20).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdar,
            Register::new(20).ToOperand() as u32,
            BytecodeSourceInfo::new(),
        ); // Should be elided.
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kCreateMappedArguments,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new_i32(60, false, true),
        ); // Not elided due to source info.
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdar,
            Register::new(20).ToOperand() as u32,
            BytecodeSourceInfo::new_i32(70, true, true),
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kReturn,
            BytecodeSourceInfo::new_i32(75, true, true),
        );
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_bytes.p()),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))");
        for i in 0..rt::len(BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_bytes.p()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i,
                ) as i32,
                *(BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_bytes.p() as *const u8)
                    .add(i) as i32,
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])");
        }
        let bytecode_array =
            DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(BytecodeArrayWriter::ToBytecodeArray_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                21,
                kJSArgcReceiverSlots as u16,
                0,
                DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(Factory::empty_trusted_byte_array(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )),
            ));
        BytecodeArray::set_source_position_table(
            bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            BytecodeArrayWriter::ToSourcePositionTable_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_6bcd5(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        rt::local!(source_iterator, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            source_iterator,
            BytecodeArray::SourcePositionTable(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        let mut i: usize = 0;
        while i < rt::len(BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_positions.p()) {
            let expected = (BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_positions.p()
                as *const PositionTableEntry)
                .add(i);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.code_offset() == expected.code_offset");
            let _cmp = CmpEQImpl_i32_isize(
                SourcePositionTableIterator::source_position(source_iterator).ScriptOffset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            let _cmp = CmpEQImpl_bool_bool(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.is_statement() == expected.is_statement");
            SourcePositionTableIterator::Advance(source_iterator);
            i = i.wrapping_add(1);
        }
        rt::check!(SourcePositionTableIterator::done(source_iterator), V8_Fatal, c"source_iterator.done()");
    }
}

pub static BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_test_info_() {
    *BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4134);
        string::ctor_0(t_1.p(), c"BytecodeArrayWriterUnittest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ElideNoneffectfulBytecodes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeArrayWriterUnittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                264,
            ),
            unique_ptr_4134::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test>,
                >(TestFactoryImpl::<
                    BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test,
                >::internal_new_dea90());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayWriterUnittest::dtor(this as *mut BytecodeArrayWriterUnittest); }
}

pub static BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_bytes: rt::Const<[u8; 10]> =
    rt::Const::new([
        bytecode::kLdar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 20) as u8,
        bytecode::kStar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 20) as u8,
        bytecode::kCreateMappedArguments,
        bytecode::kLdaSmi,
        127,
        bytecode::kLdar,
        (UnoptimizedFrameConstants::kRegisterFileFromFp / kSystemPointerSize - 20) as u8,
        bytecode::kReturn,
    ]);

pub static BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_positions: rt::Late<
    [PositionTableEntry; 4],
> = rt::Late::zeroed();

pub static BytecodeArrayWriterUnittest_ElideNoneffectfulBytecodes_Test_TestBody_expected_positions_guard:
    rt::StaticGuard = rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_DeadcodeElimination_Test {
    pub base: BytecodeArrayWriterUnittest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_DeadcodeElimination_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittest_DeadcodeElimination_Test),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittest_DeadcodeElimination_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayWriterUnittest_DeadcodeElimination_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayWriterUnittest_DeadcodeElimination_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayWriterUnittest_DeadcodeElimination_Test),
    pub Setup:
        unsafe fn(*mut BytecodeArrayWriterUnittest_DeadcodeElimination_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayWriterUnittest_DeadcodeElimination_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittest_DeadcodeElimination_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittest_DeadcodeElimination_Test_vtable {
        destroy: BytecodeArrayWriterUnittest_DeadcodeElimination_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittest_DeadcodeElimination_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayWriterUnittest_DeadcodeElimination_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayWriterUnittest_DeadcodeElimination_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayWriterUnittest::ctor(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayWriterUnittest_DeadcodeElimination_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_positions_guard.begin() {
            *BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_positions.start() = [
                PositionTableEntry::new_i32(0, 55, true, true),
                PositionTableEntry::new_i32(4, 65, true, true),
                PositionTableEntry::new_i32(8, 75, true, true),
            ];
            BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_positions_guard.end();
        }
        let mut after_jump = BytecodeLabel::new();
        let mut after_conditional_jump = BytecodeLabel::new();
        let mut after_return = BytecodeLabel::new();
        let mut after_throw = BytecodeLabel::new();
        let mut after_rethrow = BytecodeLabel::new();
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new_i32(55, true, true),
        );
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJump,
            &raw mut after_jump,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfFalse,
            &raw mut after_conditional_jump,
            BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_jump,
        );
        // We would bind the after_conditional_jump label here, but the jump to it is
        // dead.
        rt::check!(
            !after_conditional_jump.has_referrer_jump(),
            V8_Fatal,
            c"!after_conditional_jump.has_referrer_jump()"
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new_i32(65, true, true),
        );
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfFalse,
            &raw mut after_return,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kReturn,
            BytecodeSourceInfo::new_i32(75, true, true),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new_i32(100, true, true),
        ); // Dead code.
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_return,
        );
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfFalse,
            &raw mut after_throw,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kThrow,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_throw,
        );
        BytecodeArrayWriterUnittest::WriteJump(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kJumpIfFalse,
            &raw mut after_rethrow,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kReThrow,
            BytecodeSourceInfo::new(),
        );
        BytecodeArrayWriterUnittest::Write_Bytecode_u32_BytecodeSourceInfo(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kLdaSmi,
            127,
            BytecodeSourceInfo::new(),
        ); // Dead code.
        BytecodeArrayWriter::BindLabel(
            BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
            &raw mut after_rethrow,
        );
        BytecodeArrayWriterUnittest::Write(
            this as *mut BytecodeArrayWriterUnittest,
            bytecode::kReturn,
            BytecodeSourceInfo::new(),
        );
        let _cmp = CmpEQImpl_usize_usize(
            ZoneVector::<u8>::size(BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest)),
            rt::len(BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_bytes.p()),
        );
        rt::check!(_cmp, V8_Fatal, c"bytecodes()->size() == (sizeof(ArraySizeHelper(expected_bytes)))");
        for i in 0..rt::len(BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_bytes.p()) {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                *ZoneVector::<u8>::at(
                    BytecodeArrayWriterUnittest::bytecodes(this as *mut BytecodeArrayWriterUnittest),
                    i,
                ) as i32,
                *(BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_bytes.p() as *const u8).add(i)
                    as i32,
            );
            rt::check!(_cmp, V8_Fatal, c"static_cast<int>(bytecodes()->at(i)) == static_cast<int>(expected_bytes[i])");
        }
        let bytecode_array =
            DirectHandle::<BytecodeArray>::internal_new_T_674_f08ef(BytecodeArrayWriter::ToBytecodeArray_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
                0,
                kJSArgcReceiverSlots as u16,
                0,
                DirectHandle::<TrustedByteArray>::internal_new_T_674_f08ef(Factory::empty_trusted_byte_array(
                    WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::factory::<
                        WithDefaultPlatformMixin<Test>,
                    >(
                        this as *const WithInternalIsolateMixin<
                            WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>,
                        >,
                    ),
                )),
            ));
        BytecodeArray::set_source_position_table(
            bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            BytecodeArrayWriter::ToSourcePositionTable_Isolate(
                BytecodeArrayWriterUnittest::writer(this as *mut BytecodeArrayWriterUnittest),
                WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >(
                    this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
                ),
            )
            .internal_op_deref_const_6bcd5(),
            kReleaseStore,
            UPDATE_WRITE_BARRIER,
        );
        rt::local!(source_iterator, SourcePositionTableIterator);
        SourcePositionTableIterator::ctor_Tagged_TrustedByteArray(
            source_iterator,
            BytecodeArray::SourcePositionTable(bytecode_array.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            SourcePositionTableIterator::kJavaScriptOnly,
            SourcePositionTableIterator::kSkipFunctionEntry,
        );
        let mut i: usize = 0;
        while i < rt::len(BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_positions.p()) {
            let expected = (BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_positions.p()
                as *const PositionTableEntry)
                .add(i);
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                SourcePositionTableIterator::code_offset(source_iterator),
                (*expected).code_offset,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.code_offset() == expected.code_offset");
            let _cmp = CmpEQImpl_i32_isize(
                SourcePositionTableIterator::source_position(source_iterator).ScriptOffset(),
                (*expected).source_position,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.source_position().ScriptOffset() == expected.source_position");
            let _cmp = CmpEQImpl_bool_bool(
                SourcePositionTableIterator::is_statement(source_iterator),
                (*expected).is_statement,
            );
            rt::check!(_cmp, V8_Fatal, c"source_iterator.is_statement() == expected.is_statement");
            SourcePositionTableIterator::Advance(source_iterator);
            i = i.wrapping_add(1);
        }
        rt::check!(SourcePositionTableIterator::done(source_iterator), V8_Fatal, c"source_iterator.done()");
    }
}

pub static BytecodeArrayWriterUnittest_DeadcodeElimination_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayWriterUnittest_DeadcodeElimination_Test_test_info_() {
    *BytecodeArrayWriterUnittest_DeadcodeElimination_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7c90);
        string::ctor_0(t_1.p(), c"BytecodeArrayWriterUnittest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeadcodeElimination".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeArrayWriterUnittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                314,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                314,
            ),
            unique_ptr_7c90::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytecodeArrayWriterUnittest_DeadcodeElimination_Test>>(
                    TestFactoryImpl::<BytecodeArrayWriterUnittest_DeadcodeElimination_Test>::internal_new_1fd5c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayWriterUnittest_DeadcodeElimination_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayWriterUnittest::dtor(this as *mut BytecodeArrayWriterUnittest); }
}

pub static BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_bytes: rt::Const<[u8; 16]> =
    rt::Const::new([
        bytecode::kLdaSmi,
        127,
        bytecode::kJump,
        2,
        bytecode::kLdaSmi,
        127,
        bytecode::kJumpIfFalse,
        3,
        bytecode::kReturn,
        bytecode::kJumpIfFalse,
        3,
        bytecode::kThrow,
        bytecode::kJumpIfFalse,
        3,
        bytecode::kReThrow,
        bytecode::kReturn,
    ]);

pub static BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_positions: rt::Late<
    [PositionTableEntry; 3],
> = rt::Late::zeroed();

pub static BytecodeArrayWriterUnittest_DeadcodeElimination_Test_TestBody_expected_positions_guard: rt::StaticGuard =
    rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test {
    pub base: BytecodeArrayWriterUnittest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_vtable {
    pub destroy: unsafe fn(*mut BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test),
    pub delete: unsafe fn(*mut BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test),
    pub SetUp: unsafe fn(*mut BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test),
    pub TearDown: unsafe fn(*mut BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test),
    pub TestBody: unsafe fn(*mut BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test),
    pub Setup: unsafe fn(
        *mut BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_VTABLE: rt::Const<(
    rt::VTable<BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_vtable {
        destroy: BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test::dtor,
        delete: |p0| unsafe {
            BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        BytecodeArrayWriterUnittest::ctor(this as *mut BytecodeArrayWriterUnittest);
        *(this as *mut *const rt::Table) =
            &raw const BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(builder, HandlerTableBuilder);
        HandlerTableBuilder::ctor(builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let handler_id = HandlerTableBuilder::NewHandlerEntry(builder);
        HandlerTableBuilder::SetTryRegionStart(builder, handler_id, 0);
        HandlerTableBuilder::SetTryRegionEnd(builder, handler_id, 10);
        HandlerTableBuilder::SetHandlerTarget(builder, handler_id, HandlerTable::kLazyDeopt as usize);
        let table = HandlerTableBuilder::ToHandlerTable_Isolate(
            builder,
            WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<
                WithDefaultPlatformMixin<Test>,
                0,
            >(
                this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>
            ),
        );
        let _cmp = CmpGTImpl_u32_u32(
            *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut TrustedFixedArrayBase::length(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const TrustedFixedArrayBase,
            )),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"table->length().value() > 0u");
        rt::local!(invalid_builder, HandlerTableBuilder);
        HandlerTableBuilder::ctor(invalid_builder, TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone));
        let invalid_handler_id = HandlerTableBuilder::NewHandlerEntry(invalid_builder);
        HandlerTableBuilder::SetTryRegionStart(invalid_builder, invalid_handler_id, 0);
        HandlerTableBuilder::SetTryRegionEnd(invalid_builder, invalid_handler_id, 10);
        HandlerTableBuilder::SetHandlerTarget(
            invalid_builder,
            invalid_handler_id,
            HandlerTable::kLazyDeopt as usize + 1,
        );
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"invalid_builder.ToHandlerTable(isolate())".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                            t_1.live()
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
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                HandlerTableBuilder::ToHandlerTable_Isolate(invalid_builder, WithInternalIsolateMixin::<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>::isolate::<WithDefaultPlatformMixin<Test>, 0>(this as *const WithInternalIsolateMixin<WithIsolateScopeMixin<WithIsolateMixin_TestWithPlatform>>));
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                        399,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
    }
}

pub static BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_test_info_() {
    *BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb1d);
        string::ctor_0(t_1.p(), c"BytecodeArrayWriterUnittest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"HandlerTableBuilderOverflowCheck".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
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
            GetTypeId_BytecodeArrayWriterUnittest(),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                383,
            ),
            SuiteApiResolver::<BytecodeArrayWriterUnittest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/interpreter/bytecode-array-writer-unittest.cc".as_ptr(),
                383,
            ),
            unique_ptr_fb1d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test>,
                >(TestFactoryImpl::<
                    BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test,
                >::internal_new_d6c7f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytecodeArrayWriterUnittest_HandlerTableBuilderOverflowCheck_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BytecodeArrayWriterUnittest::dtor(this as *mut BytecodeArrayWriterUnittest); }
}
