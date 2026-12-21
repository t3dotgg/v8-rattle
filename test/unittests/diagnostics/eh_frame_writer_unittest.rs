// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/diagnostics/eh-frame-writer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrEhFrameWriterTestAlignmentTest, UniquePtrEhFrameWriterTestEhFrameHdrLayoutTest,
    UniquePtrEhFrameWriterTestFDEHeaderTest, UniquePtrEhFrameWriterTestIncreaseOffsetTest,
    UniquePtrEhFrameWriterTestPcOffsetEncoding16bitDeltaTest, UniquePtrEhFrameWriterTestPcOffsetEncoding16bitTest,
    UniquePtrEhFrameWriterTestPcOffsetEncoding32bitDeltaTest, UniquePtrEhFrameWriterTestPcOffsetEncoding32bitTest,
    UniquePtrEhFrameWriterTestPcOffsetEncoding6bitDeltaTest, UniquePtrEhFrameWriterTestPcOffsetEncoding6bitTest,
    UniquePtrEhFrameWriterTestPcOffsetEncoding8bitDeltaTest, UniquePtrEhFrameWriterTestPcOffsetEncoding8bitTest,
    UniquePtrEhFrameWriterTestRegisterFollowsInitialRuleTest, UniquePtrEhFrameWriterTestRegisterNotModifiedTest,
    UniquePtrEhFrameWriterTestSaveRegisterSignedOffsetTest, UniquePtrEhFrameWriterTestSaveRegisterUnsignedOffsetTest,
    UniquePtrEhFrameWriterTestSetOffsetTest, UniquePtrEhFrameWriterTestSetRegisterAndOffsetTest,
    UniquePtrEhFrameWriterTestSetRegisterTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{INT32_SIZE, MAX_UINT16, MAX_UINT16_STATIC, MAX_UINT8, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::diagnostics::eh_frame::{
    DwarfOpcodes, EH_FRAME_HDR_VERSION_STATIC, EhFrameConstants, EhFrameIterator, EhFrameWriter,
};
use crate::src::diagnostics::x64::eh_frame_x64::{CODE_ALIGNMENT_FACTOR, DATA_ALIGNMENT_FACTOR};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_eh_frame_writer_test;
use crate::test_::unittests::test_utils::TestWithZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_lt, expect_eq,
    expect_eq_2, expect_eq_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest {
    pub base: TestWithZone,
}

rt::derives!(EhFrameWriterTest, base: TestWithZone);

impl EhFrameWriterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    /// Being a 7bit positive integer, this also serves as its ULEB128 encoding.
    pub const TEST_REGISTER_CODE: i32 = 0;

    #[inline]
    pub unsafe fn make_iterator(writer: Ptr<EhFrameWriter>) -> EhFrameIterator {
        let mut desc = CodeDesc::new();
        writer.get_eh_frame(desc.p());
        rt::dcheck!(desc.unwinding_info_size > 0);
        EhFrameIterator::new(desc.unwinding_info, desc.unwinding_info.offset(desc.unwinding_info_size as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest),
    pub delete: unsafe fn(*mut EhFrameWriterTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTest),
    pub setup: unsafe fn(*mut EhFrameWriterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EhFrameWriterTestVtable {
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
pub struct EhFrameWriterTestAlignmentTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestAlignmentTest, base: EhFrameWriterTest);

impl EhFrameWriterTestAlignmentTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(42i32.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (EhFrameConstants::EH_FRAME_HDR_SIZE % 4)),
            i32,
            i32,
            c"0",
            c"EhFrameConstants::kEhFrameHdrSize % 4",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            42
        );
        assert_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut (EhFrameConstants::EH_FRAME_TERMINATOR_SIZE % 4)),
            i32,
            i32,
            c"0",
            c"EhFrameConstants::kEhFrameTerminatorSize % 4",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            43
        );
        expect_eq_2!(Ptr::to(&mut 0), Ptr::to(&mut (iterator.get_buffer_size().wrapping_sub(EhFrameConstants::EH_FRAME_HDR_SIZE).wrapping_sub(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE) % SYSTEM_POINTER_SIZE)), i32, i32, c"0", c"(iterator.GetBufferSize() - EhFrameConstants::kEhFrameHdrSize - EhFrameConstants::kEhFrameTerminatorSize) % kSystemPointerSize", c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc", 46);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Alignment".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    35,
                ))
                .0,
            ),
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                35,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                35,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestAlignmentTest>(
                    TestFactoryImpl::<EhFrameWriterTestAlignmentTest>::new_eh_frame_writer_test_alignment_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl EhFrameWriterTestAlignmentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_ALIGNMENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestAlignmentTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestAlignmentTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestAlignmentTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestAlignmentTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestAlignmentTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestAlignmentTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestAlignmentTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_ALIGNMENT_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTestAlignmentTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EhFrameWriterTestAlignmentTestVtable {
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
pub struct EhFrameWriterTestFDEHeaderTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestFDEHeaderTest, base: EhFrameWriterTest);

impl EhFrameWriterTestFDEHeaderTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.finish(PROCEDURE_SIZE);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        let cie_size = iterator.get_next_uint32() as i32;
        iterator.skip(cie_size);
        let fde_size = iterator.get_next_uint32() as i32;
        expect_eq!(Ptr::to(&mut iterator.get_buffer_size()), Ptr::to(&mut fde_size.wrapping_add(cie_size).wrapping_add(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE).wrapping_add(EhFrameConstants::EH_FRAME_HDR_SIZE).wrapping_add(2 * INT32_SIZE)), i32, i32, c"iterator.GetBufferSize()", c"fde_size + cie_size + EhFrameConstants::kEhFrameTerminatorSize + EhFrameConstants::kEhFrameHdrSize + 2 * kInt32Size", c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc", 63);
        let backwards_offset_to_cie_offset = iterator.get_current_offset();
        let backwards_offset_to_cie = iterator.get_next_uint32() as i32;
        expect_eq!(
            backwards_offset_to_cie_offset.p(),
            backwards_offset_to_cie.p(),
            i32,
            i32,
            c"backwards_offset_to_cie_offset",
            c"backwards_offset_to_cie",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            67
        );
        let procedure_address_offset = iterator.get_current_offset();
        let procedure_address = iterator.get_next_uint32() as i32;
        expect_eq!(
            Ptr::to(&mut procedure_address_offset.wrapping_add(round_up_value_i32(PROCEDURE_SIZE, 8)).wrapping_neg()),
            procedure_address.p(),
            i32,
            i32,
            c"-(procedure_address_offset + RoundUp(kProcedureSize, 8))",
            c"procedure_address",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            72
        );
        let procedure_size = iterator.get_next_uint32() as i32;
        expect_eq_2!(
            PROCEDURE_SIZE_STATIC.p(),
            procedure_size.p(),
            i32,
            i32,
            c"kProcedureSize",
            c"procedure_size",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            75
        );
    }
}

pub static EH_FRAME_WRITER_TEST_FDE_HEADER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_fde_header_test_test_info() {
    *EH_FRAME_WRITER_TEST_FDE_HEADER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FDEHeader".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    49,
                ))
                .0,
            ),
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                49,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                49,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestFDEHeaderTest>(
                    TestFactoryImpl::<EhFrameWriterTestFDEHeaderTest>::new_eh_frame_writer_test_fde_header_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const PROCEDURE_SIZE: i32 = 0x5678ABCD;

pub static PROCEDURE_SIZE_STATIC: rt::Const<i32> = rt::Const::new(PROCEDURE_SIZE);

impl EhFrameWriterTestFDEHeaderTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_FDE_HEADER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestFDEHeaderTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestFDEHeaderTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestFDEHeaderTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestFDEHeaderTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestFDEHeaderTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestFDEHeaderTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestFDEHeaderTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_FDE_HEADER_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTestFDEHeaderTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EhFrameWriterTestFDEHeaderTestVtable {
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
pub struct EhFrameWriterTestSetOffsetTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestSetOffsetTest, base: EhFrameWriterTest);

impl EhFrameWriterTestSetOffsetTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.set_base_address_offset(TEST_BODY_OFFSET as i32);
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::DefCfaOffset),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            90
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"kOffset".p(), c"iterator.GetNextULeb128()".p(), TEST_BODY_OFFSET_STATIC.p(), Ptr::to(&mut iterator.get_next_u_leb128())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                    91,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SET_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_set_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SET_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SetOffset".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    78,
                ))
                .0,
            ),
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                78,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                78,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestSetOffsetTest>(
                    TestFactoryImpl::<EhFrameWriterTestSetOffsetTest>::new_eh_frame_writer_test_set_offset_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub const TEST_BODY_OFFSET: u32 = 0x0BADC0DE;

pub static TEST_BODY_OFFSET_STATIC: rt::Const<u32> = rt::Const::new(TEST_BODY_OFFSET);

impl EhFrameWriterTestSetOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_SET_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSetOffsetTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestSetOffsetTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestSetOffsetTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestSetOffsetTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestSetOffsetTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestSetOffsetTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestSetOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_SET_OFFSET_TEST_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTestSetOffsetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: EhFrameWriterTestSetOffsetTestVtable {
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
pub struct EhFrameWriterTestIncreaseOffsetTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestIncreaseOffsetTest, base: EhFrameWriterTest);

impl EhFrameWriterTestIncreaseOffsetTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.set_base_address_offset(FIRST_OFFSET as i32);
        writer.increase_base_address_offset(SECOND_OFFSET as i32);
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::DefCfaOffset),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            108
        );
        expect_eq_3!(
            FIRST_OFFSET_STATIC.p(),
            Ptr::to(&mut iterator.get_next_u_leb128()),
            c"kFirstOffset",
            c"iterator.GetNextULeb128()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            109
        );
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::DefCfaOffset),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            112
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"kFirstOffset + kSecondOffset".p(), c"iterator.GetNextULeb128()".p(), Ptr::to(&mut (FIRST_OFFSET + SECOND_OFFSET)), Ptr::to(&mut iterator.get_next_u_leb128())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                    113,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EH_FRAME_WRITER_TEST_INCREASE_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_increase_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_INCREASE_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"IncreaseOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 94)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 94), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 94), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestIncreaseOffsetTest>(TestFactoryImpl::<EhFrameWriterTestIncreaseOffsetTest>::new_eh_frame_writer_test_increase_offset_test())).0).release().cast())
    };
}

pub const FIRST_OFFSET: u32 = 121;

pub static FIRST_OFFSET_STATIC: rt::Const<u32> = rt::Const::new(FIRST_OFFSET);

pub const SECOND_OFFSET: u32 = 16;

impl EhFrameWriterTestIncreaseOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_INCREASE_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestIncreaseOffsetTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestIncreaseOffsetTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestIncreaseOffsetTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestIncreaseOffsetTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestIncreaseOffsetTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestIncreaseOffsetTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestIncreaseOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_INCREASE_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestIncreaseOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestIncreaseOffsetTestVtable {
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
pub struct EhFrameWriterTestSetRegisterTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestSetRegisterTest, base: EhFrameWriterTest);

impl EhFrameWriterTestSetRegisterTest {
    pub unsafe fn test_body(&self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.set_base_address_register(test_register);
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::DefCfaRegister),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kDefCfaRegister",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            128
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"static_cast<uint32_t>(kTestRegisterCode)".p(), c"iterator.GetNextULeb128()".p(), Ptr::to(&mut (EhFrameWriterTest::TEST_REGISTER_CODE as u32)), Ptr::to(&mut iterator.get_next_u_leb128())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                    130,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_set_register_test_test_info() {
    *EH_FRAME_WRITER_TEST_SET_REGISTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SetRegister".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    116,
                ))
                .0,
            ),
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                116,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                116,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestSetRegisterTest>(
                    TestFactoryImpl::<EhFrameWriterTestSetRegisterTest>::new_eh_frame_writer_test_set_register_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl EhFrameWriterTestSetRegisterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_SET_REGISTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSetRegisterTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestSetRegisterTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestSetRegisterTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestSetRegisterTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestSetRegisterTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestSetRegisterTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestSetRegisterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestSetRegisterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestSetRegisterTestVtable {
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
pub struct EhFrameWriterTestSetRegisterAndOffsetTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestSetRegisterAndOffsetTest, base: EhFrameWriterTest);

impl EhFrameWriterTestSetRegisterAndOffsetTest {
    pub unsafe fn test_body(&self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.set_base_address_register_and_offset(
            test_register,
            EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET as i32,
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::DefCfa),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kDefCfa",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            145
        );
        expect_eq_3!(
            Ptr::to(&mut (EhFrameWriterTest::TEST_REGISTER_CODE as u32)),
            Ptr::to(&mut iterator.get_next_u_leb128()),
            c"static_cast<uint32_t>(kTestRegisterCode)",
            c"iterator.GetNextULeb128()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            147
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"kOffset".p(), c"iterator.GetNextULeb128()".p(), EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET_STATIC.p(), Ptr::to(&mut iterator.get_next_u_leb128())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                    148,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_set_register_and_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"SetRegisterAndOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 133)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 133), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 133), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestSetRegisterAndOffsetTest>(TestFactoryImpl::<EhFrameWriterTestSetRegisterAndOffsetTest>::new_eh_frame_writer_test_set_register_and_offset_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET: u32 = 0x0BADC0DE;

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<u32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestSetRegisterAndOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSetRegisterAndOffsetTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestSetRegisterAndOffsetTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestSetRegisterAndOffsetTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestSetRegisterAndOffsetTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestSetRegisterAndOffsetTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestSetRegisterAndOffsetTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestSetRegisterAndOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestSetRegisterAndOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestSetRegisterAndOffsetTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding6bitTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding6bitTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding6bitTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_BODY_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq_2!(
            Ptr::to(&mut ((1 << 6) | EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_BODY_OFFSET)),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"(1 << 6) | kOffset",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            162
        );
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding6bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding6bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 151)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 151), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 151), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding6bitTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding6bitTest>::new_eh_frame_writer_test_pc_offset_encoding6bit_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_BODY_OFFSET: i32 = 42;

impl EhFrameWriterTestPcOffsetEncoding6bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding6bitTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding6bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding6bitTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding6bitDeltaTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding6bitDeltaTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding6bitDeltaTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(TEST_BODY_FIRST_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        writer.advance_location(TEST_BODY_SECOND_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut ((1 << 6) | TEST_BODY_FIRST_OFFSET)),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"(1 << 6) | kFirstOffset",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            179
        );
        expect_eq_2!(
            Ptr::to(&mut ((1 << 6) | (TEST_BODY_SECOND_OFFSET - TEST_BODY_FIRST_OFFSET))),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"(1 << 6) | (kSecondOffset - kFirstOffset)",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            180
        );
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_DELTA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding6bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_DELTA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding6bitDelta".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 165), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding6bitDeltaTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding6bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding6bit_delta_test())).0).release().cast())
    };
}

pub const TEST_BODY_FIRST_OFFSET: i32 = 42;

pub const TEST_BODY_SECOND_OFFSET: i32 = 62;

impl EhFrameWriterTestPcOffsetEncoding6bitDeltaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_DELTA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding6bitDeltaTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitDeltaTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitDeltaTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitDeltaTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitDeltaTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitDeltaTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding6bitDeltaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_DELTA_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding6bitDeltaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding6bitDeltaTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding8bitTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding8bitTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding8bitTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc1),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            195
        );
        expect_eq_2!(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET_STATIC.p(),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"kOffset",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            196
        );
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding8bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding8bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 183)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 183), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 183), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding8bitTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding8bitTest>::new_eh_frame_writer_test_pc_offset_encoding8bit_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET: i32 = 0x42;

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<i32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestPcOffsetEncoding8bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding8bitTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding8bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding8bitTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding8bitDeltaTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding8bitDeltaTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding8bitDeltaTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.advance_location(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.advance_location(THIRD_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut ((1 << 6) | EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET)),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"(1 << 6) | kFirstOffset",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            215
        );
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc1),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            218
        );
        expect_eq!(
            Ptr::to(
                &mut (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                    - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET)
            ),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"kSecondOffset - kFirstOffset",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            219
        );
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc1),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            222
        );
        expect_eq_2!(
            Ptr::to(
                &mut (THIRD_OFFSET - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET)
            ),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"kThirdOffset - kSecondOffset",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            223
        );
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding8bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding8bitDelta".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 199)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 199), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 199), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding8bitDeltaTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding8bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding8bit_delta_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET: i32 = 0x10;

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET: i32 = 0x70;

pub const THIRD_OFFSET: i32 = 0xB5;

impl EhFrameWriterTestPcOffsetEncoding8bitDeltaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding8bitDeltaTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitDeltaTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitDeltaTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitDeltaTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitDeltaTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitDeltaTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding8bitDeltaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding8bitDeltaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding8bitDeltaTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding16bitTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding16bitTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding16bitTest {
    pub unsafe fn test_body(&self) {
        assert_lt!(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET_STATIC.p(),
            MAX_UINT16_STATIC.p(),
            c"kOffset",
            c"kMaxUInt16",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            228
        );
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc2),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc2",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            239
        );
        expect_eq_2!(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET_STATIC.p(),
            Ptr::to(&mut iterator.get_next_uint16()),
            i32,
            u16,
            c"kOffset",
            c"iterator.GetNextUInt16()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            240
        );
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding16bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding16bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 226)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 226), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 226), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding16bitTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding16bitTest>::new_eh_frame_writer_test_pc_offset_encoding16bit_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET: i32 = MAX_UINT8 + 42;

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<i32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestPcOffsetEncoding16bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding16bitTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding16bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding16bitTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding16bitDeltaTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding16bitDeltaTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding16bitDeltaTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.advance_location(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc1),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            258
        );
        expect_eq!(
            TEST_BODY_FIRST_OFFSET_STATIC.p(),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"kFirstOffset",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            259
        );
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc2),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc2",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            262
        );
        expect_eq_2!(
            Ptr::to(
                &mut (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                    - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET)
            ),
            Ptr::to(&mut iterator.get_next_uint16()),
            i32,
            u16,
            c"kSecondOffset - kFirstOffset",
            c"iterator.GetNextUInt16()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            263
        );
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding16bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding16bitDelta".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 243), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding16bitDeltaTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding16bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding16bit_delta_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET: i32 = 0x41;

pub static TEST_BODY_FIRST_OFFSET_STATIC: rt::Const<i32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET);

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET: i32 = MAX_UINT8 + 0x42;

impl EhFrameWriterTestPcOffsetEncoding16bitDeltaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding16bitDeltaTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitDeltaTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitDeltaTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitDeltaTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitDeltaTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitDeltaTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding16bitDeltaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding16bitDeltaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding16bitDeltaTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding32bitTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding32bitTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding32bitTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(
            (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET as i32)
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc4),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc4",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            278
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"kOffset".p(), c"iterator.GetNextUInt32()".p(), EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET_STATIC.p(), Ptr::to(&mut iterator.get_next_uint32())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                    279,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding32bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding32bit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 266)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 266), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 266), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding32bitTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding32bitTest>::new_eh_frame_writer_test_pc_offset_encoding32bit_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET: u32 = (MAX_UINT16 + 42) as u32;

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<u32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestPcOffsetEncoding32bitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding32bitTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding32bitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding32bitTestVtable {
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
pub struct EhFrameWriterTestPcOffsetEncoding32bitDeltaTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestPcOffsetEncoding32bitDeltaTest, base: EhFrameWriterTest);

impl EhFrameWriterTestPcOffsetEncoding32bitDeltaTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.advance_location(
            (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET as i32)
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.advance_location(
            (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET as i32)
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::AdvanceLoc4),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc4",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            297
        );
        expect_eq_3!(
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET_STATIC.p(),
            Ptr::to(&mut iterator.get_next_uint32()),
            c"kFirstOffset",
            c"iterator.GetNextUInt32()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            298
        );
        expect_eq_2!(
            Ptr::to(
                &mut ((1 << 6)
                    | (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                        - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET))
            ),
            Ptr::to(&mut iterator.get_next_byte()),
            u32,
            u8,
            c"(1 << 6) | (kSecondOffset - kFirstOffset)",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            300
        );
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding32bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"PcOffsetEncoding32bitDelta".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 282)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 282), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 282), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestPcOffsetEncoding32bitDeltaTest>(TestFactoryImpl::<EhFrameWriterTestPcOffsetEncoding32bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding32bit_delta_test())).0).release().cast())
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET: u32 =
    (MAX_UINT16 + 0x42) as u32;

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET_STATIC: rt::Const<u32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET);

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET: u32 =
    (MAX_UINT16 + 0x67) as u32;

impl EhFrameWriterTestPcOffsetEncoding32bitDeltaTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding32bitDeltaTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitDeltaTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitDeltaTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitDeltaTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitDeltaTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitDeltaTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestPcOffsetEncoding32bitDeltaTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestPcOffsetEncoding32bitDeltaTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding32bitDeltaTestVtable {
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
pub struct EhFrameWriterTestSaveRegisterUnsignedOffsetTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestSaveRegisterUnsignedOffsetTest, base: EhFrameWriterTest);

impl EhFrameWriterTestSaveRegisterUnsignedOffsetTest {
    pub unsafe fn test_body(&self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        if TEST_BODY_OFFSET_GUARD.begin() {
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET.start().m() =
                if *DATA_ALIGNMENT_FACTOR.p() > 0 { 12344 } else { -12344 };
            TEST_BODY_OFFSET_GUARD.end();
        }
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.record_register_saved_to_stack(
            test_register,
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut ((2 << 6) | EhFrameWriterTest::TEST_REGISTER_CODE)),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"(2 << 6) | kTestRegisterCode",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            316
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"static_cast<uint32_t>(kOffset / EhFrameConstants::kDataAlignmentFactor)".p(), c"iterator.GetNextULeb128()".p(), Ptr::to(&mut (rt::div(*EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(), *DATA_ALIGNMENT_FACTOR.p()) as u32)), Ptr::to(&mut iterator.get_next_u_leb128())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                    319,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_save_register_unsigned_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"SaveRegisterUnsignedOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 303), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestSaveRegisterUnsignedOffsetTest>(TestFactoryImpl::<EhFrameWriterTestSaveRegisterUnsignedOffsetTest>::new_eh_frame_writer_test_save_register_unsigned_offset_test())).0).release().cast())
    };
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET: rt::Late<i32> = rt::Late::zeroed();

pub static TEST_BODY_OFFSET_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl EhFrameWriterTestSaveRegisterUnsignedOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSaveRegisterUnsignedOffsetTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestSaveRegisterUnsignedOffsetTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestSaveRegisterUnsignedOffsetTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestSaveRegisterUnsignedOffsetTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestSaveRegisterUnsignedOffsetTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestSaveRegisterUnsignedOffsetTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestSaveRegisterUnsignedOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestSaveRegisterUnsignedOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestSaveRegisterUnsignedOffsetTestVtable {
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
pub struct EhFrameWriterTestSaveRegisterSignedOffsetTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestSaveRegisterSignedOffsetTest, base: EhFrameWriterTest);

impl EhFrameWriterTestSaveRegisterSignedOffsetTest {
    pub unsafe fn test_body(&self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        if EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET_GUARD.begin() {
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.start().m() =
                if *DATA_ALIGNMENT_FACTOR.p() < 0 { 12344 } else { -12344 };
            EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET_GUARD.end();
        }
        assert_eq!(
            Ptr::to(&mut rt::rem(
                *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
                *DATA_ALIGNMENT_FACTOR.p()
            )),
            Ptr::to(&mut 0),
            i32,
            i32,
            c"kOffset % EhFrameConstants::kDataAlignmentFactor",
            c"0",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            327
        );
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.record_register_saved_to_stack(
            test_register,
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
        );
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::OffsetExtendedSf),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kOffsetExtendedSf",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            338
        );
        expect_eq_3!(
            Ptr::to(&mut (EhFrameWriterTest::TEST_REGISTER_CODE as u32)),
            Ptr::to(&mut iterator.get_next_u_leb128()),
            c"static_cast<uint32_t>(kTestRegisterCode)",
            c"iterator.GetNextULeb128()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            340
        );
        expect_eq_2!(
            Ptr::to(&mut rt::div(
                *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
                *DATA_ALIGNMENT_FACTOR.p()
            )),
            Ptr::to(&mut iterator.get_next_s_leb128()),
            i32,
            i32,
            c"kOffset / EhFrameConstants::kDataAlignmentFactor",
            c"iterator.GetNextSLeb128()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            342
        );
    }
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_save_register_signed_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"SaveRegisterSignedOffset".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 322)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 322), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 322), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestSaveRegisterSignedOffsetTest>(TestFactoryImpl::<EhFrameWriterTestSaveRegisterSignedOffsetTest>::new_eh_frame_writer_test_save_register_signed_offset_test())).0).release().cast())
    };
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET: rt::Late<i32> = rt::Late::zeroed();

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl EhFrameWriterTestSaveRegisterSignedOffsetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSaveRegisterSignedOffsetTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestSaveRegisterSignedOffsetTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestSaveRegisterSignedOffsetTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestSaveRegisterSignedOffsetTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestSaveRegisterSignedOffsetTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestSaveRegisterSignedOffsetTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestSaveRegisterSignedOffsetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestSaveRegisterSignedOffsetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestSaveRegisterSignedOffsetTestVtable {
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
pub struct EhFrameWriterTestRegisterNotModifiedTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestRegisterNotModifiedTest, base: EhFrameWriterTest);

impl EhFrameWriterTestRegisterNotModifiedTest {
    pub unsafe fn test_body(&self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.record_register_not_modified(test_register);
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq!(
            Ptr::to(&mut DwarfOpcodes::SameValue),
            Ptr::to(&mut iterator.get_next_opcode()),
            DwarfOpcodes,
            DwarfOpcodes,
            c"EhFrameConstants::DwarfOpcodes::kSameValue",
            c"iterator.GetNextOpcode()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            357
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_u32(c"static_cast<uint32_t>(kTestRegisterCode)".p(), c"iterator.GetNextULeb128()".p(), Ptr::to(&mut (EhFrameWriterTest::TEST_REGISTER_CODE as u32)), Ptr::to(&mut iterator.get_next_u_leb128())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                    359,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static EH_FRAME_WRITER_TEST_REGISTER_NOT_MODIFIED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_register_not_modified_test_test_info() {
    *EH_FRAME_WRITER_TEST_REGISTER_NOT_MODIFIED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterNotModified".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 345)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 345), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 345), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestRegisterNotModifiedTest>(TestFactoryImpl::<EhFrameWriterTestRegisterNotModifiedTest>::new_eh_frame_writer_test_register_not_modified_test())).0).release().cast())
    };
}

impl EhFrameWriterTestRegisterNotModifiedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_REGISTER_NOT_MODIFIED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestRegisterNotModifiedTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestRegisterNotModifiedTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestRegisterNotModifiedTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestRegisterNotModifiedTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestRegisterNotModifiedTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestRegisterNotModifiedTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestRegisterNotModifiedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_REGISTER_NOT_MODIFIED_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestRegisterNotModifiedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestRegisterNotModifiedTestVtable {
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
pub struct EhFrameWriterTestRegisterFollowsInitialRuleTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestRegisterFollowsInitialRuleTest, base: EhFrameWriterTest);

impl EhFrameWriterTestRegisterFollowsInitialRuleTest {
    pub unsafe fn test_body(&self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.record_register_follows_initial_rule(test_register);
        writer.finish(100);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        iterator.skip_to_fde_directives();
        expect_eq_2!(
            Ptr::to(&mut ((3 << 6) | EhFrameWriterTest::TEST_REGISTER_CODE)),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"(3 << 6) | kTestRegisterCode",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            373
        );
    }
}

pub static EH_FRAME_WRITER_TEST_REGISTER_FOLLOWS_INITIAL_RULE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_register_follows_initial_rule_test_test_info() {
    *EH_FRAME_WRITER_TEST_REGISTER_FOLLOWS_INITIAL_RULE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterFollowsInitialRule".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 362)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 362), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 362), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestRegisterFollowsInitialRuleTest>(TestFactoryImpl::<EhFrameWriterTestRegisterFollowsInitialRuleTest>::new_eh_frame_writer_test_register_follows_initial_rule_test())).0).release().cast())
    };
}

impl EhFrameWriterTestRegisterFollowsInitialRuleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_REGISTER_FOLLOWS_INITIAL_RULE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestRegisterFollowsInitialRuleTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestRegisterFollowsInitialRuleTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestRegisterFollowsInitialRuleTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestRegisterFollowsInitialRuleTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestRegisterFollowsInitialRuleTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestRegisterFollowsInitialRuleTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestRegisterFollowsInitialRuleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_REGISTER_FOLLOWS_INITIAL_RULE_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestRegisterFollowsInitialRuleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestRegisterFollowsInitialRuleTestVtable {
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
pub struct EhFrameWriterTestEhFrameHdrLayoutTest {
    pub base: EhFrameWriterTest,
}

rt::derives!(EhFrameWriterTestEhFrameHdrLayoutTest, base: EhFrameWriterTest);

impl EhFrameWriterTestEhFrameHdrLayoutTest {
    pub unsafe fn test_body(&self) {
        rt::local!(writer = EhFrameWriter::construct(self.zone()));
        writer.initialize();
        writer.finish(CODE_SIZE);
        let iterator = EhFrameWriterTest::make_iterator(writer);
        // Skip the .eh_frame.

        let encoded_cie_size = iterator.get_next_uint32() as i32;
        iterator.skip(encoded_cie_size);
        let cie_size = encoded_cie_size.wrapping_add(INT32_SIZE);
        let encoded_fde_size = iterator.get_next_uint32() as i32;
        iterator.skip(encoded_fde_size);
        let fde_size = encoded_fde_size.wrapping_add(INT32_SIZE);
        iterator.skip(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE);
        let eh_frame_size = cie_size.wrapping_add(fde_size).wrapping_add(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE);
        //
        // Plugging some numbers in the DSO layout shown in eh-frame.cc:
        //
        //  |      ...      |
        //  +---------------+ <-- (E) ---------
        //  |               |                 ^
        //  |  Instructions |  10 bytes       | .text
        //  |               |                 v
        //  +---------------+ <----------------
        //  |///////////////|
        //  |////Padding////|   6 bytes
        //  |///////////////|
        //  +---------------+ <---(D)----------
        //  |               |                 ^
        //  |      CIE      | cie_size bytes* |
        //  |               |                 |
        //  +---------------+ <-- (C)         |
        //  |               |                 | .eh_frame
        //  |      FDE      | fde_size bytes  |
        //  |               |                 |
        //  +---------------+                 |
        //  |   terminator  |   4 bytes       v
        //  +---------------+ <-- (B) ---------
        //  |    version    |                 ^
        //  +---------------+   4 bytes       |
        //  |   encoding    |                 |
        //  |  specifiers   |                 |
        //  +---------------+ <---(A)         | .eh_frame_hdr
        //  |   offset to   |                 |
        //  |   .eh_frame   |                 |
        //  +---------------+                 |
        //  |      ...      |                ...
        //
        //  (*) the size of the CIE is platform dependent.
        //

        let eh_frame_hdr_version = iterator.get_next_byte() as i32;
        expect_eq!(
            EH_FRAME_HDR_VERSION_STATIC.p(),
            eh_frame_hdr_version.p(),
            i32,
            i32,
            c"EhFrameConstants::kEhFrameHdrVersion",
            c"eh_frame_hdr_version",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            438
        );
        // .eh_frame pointer encoding specifier.
        expect_eq!(
            Ptr::to(&mut (EhFrameConstants::S_DATA4 as i32 | EhFrameConstants::PC_REL as i32)),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"EhFrameConstants::kSData4 | EhFrameConstants::kPcRel",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            442
        );
        // Lookup table size encoding specifier.
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_dwarf_encoding_specifiers(c"EhFrameConstants::kUData4".p(), c"iterator.GetNextByte()".p(), Ptr::to(&mut EhFrameConstants::U_DATA4), Ptr::to(&mut iterator.get_next_byte())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(),
                        445,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Lookup table pointers encoding specifier.
        expect_eq!(
            Ptr::to(&mut (EhFrameConstants::S_DATA4 as i32 | EhFrameConstants::DATA_REL as i32)),
            Ptr::to(&mut iterator.get_next_byte()),
            i32,
            u8,
            c"EhFrameConstants::kSData4 | EhFrameConstants::kDataRel",
            c"iterator.GetNextByte()",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            449
        );
        // A -> D
        let offset_to_eh_frame = iterator.get_next_uint32() as i32;
        expect_eq!(
            Ptr::to(
                &mut (EhFrameConstants::FDE_VERSION_SIZE + EhFrameConstants::FDE_ENCODING_SPECIFIERS_SIZE)
                    .wrapping_add(eh_frame_size)
                    .wrapping_neg()
            ),
            offset_to_eh_frame.p(),
            i32,
            i32,
            c"-(EhFrameConstants::kFdeVersionSize + EhFrameConstants::kFdeEncodingSpecifiersSize + eh_frame_size)",
            c"offset_to_eh_frame",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            455
        );
        let lut_entries = iterator.get_next_uint32() as i32;
        expect_eq!(
            Ptr::to(&mut 1),
            lut_entries.p(),
            i32,
            i32,
            c"1",
            c"lut_entries",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            458
        );
        // B -> E
        let offset_to_procedure = iterator.get_next_uint32() as i32;
        expect_eq!(
            Ptr::to(&mut eh_frame_size.wrapping_add(PADDING_SIZE).wrapping_add(CODE_SIZE).wrapping_neg()),
            offset_to_procedure.p(),
            i32,
            i32,
            c"-(eh_frame_size + kPaddingSize + kCodeSize)",
            c"offset_to_procedure",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            462
        );
        // B -> C
        let offset_to_fde = iterator.get_next_uint32() as i32;
        expect_eq_2!(
            Ptr::to(&mut fde_size.wrapping_add(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE).wrapping_neg()),
            offset_to_fde.p(),
            i32,
            i32,
            c"-(fde_size + EhFrameConstants::kEhFrameTerminatorSize)",
            c"offset_to_fde",
            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc",
            467
        );
    }
}

pub static EH_FRAME_WRITER_TEST_EH_FRAME_HDR_LAYOUT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_eh_frame_hdr_layout_test_test_info() {
    *EH_FRAME_WRITER_TEST_EH_FRAME_HDR_LAYOUT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"EhFrameWriterTest".p(), rt::zeroed!(allocator<i8>))).0), c"EhFrameHdrLayout".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 376)).0), get_type_id_eh_frame_writer_test(), SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 376), SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".p(), 376), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrEhFrameWriterTestEhFrameHdrLayoutTest>(TestFactoryImpl::<EhFrameWriterTestEhFrameHdrLayoutTest>::new_eh_frame_writer_test_eh_frame_hdr_layout_test())).0).release().cast())
    };
}

pub const CODE_SIZE: i32 = 10;

pub const PADDING_SIZE: i32 = 6;

impl EhFrameWriterTestEhFrameHdrLayoutTest {
    #[inline]
    pub unsafe fn construct(&self) {
        EhFrameWriterTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(EH_FRAME_WRITER_TEST_EH_FRAME_HDR_LAYOUT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { EhFrameWriterTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestEhFrameHdrLayoutTestVtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTestEhFrameHdrLayoutTest),
    pub delete: unsafe fn(*mut EhFrameWriterTestEhFrameHdrLayoutTest),
    pub set_up: unsafe fn(*mut EhFrameWriterTestEhFrameHdrLayoutTest),
    pub tear_down: unsafe fn(*mut EhFrameWriterTestEhFrameHdrLayoutTest),
    pub test_body: unsafe fn(*mut EhFrameWriterTestEhFrameHdrLayoutTest),
    pub setup: unsafe fn(*mut EhFrameWriterTestEhFrameHdrLayoutTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static EH_FRAME_WRITER_TEST_EH_FRAME_HDR_LAYOUT_TEST_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTestEhFrameHdrLayoutTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: EhFrameWriterTestEhFrameHdrLayoutTestVtable {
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
