// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/diagnostics/eh-frame-writer-unittest.cc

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
use crate::lib::string::basic_string;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{INT32_SIZE, MAX_UINT16, MAX_UINT16_STATIC, MAX_UINT8, SYSTEM_POINTER_SIZE};
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::diagnostics::eh_frame::{
    DwarfOpcodes, EH_FRAME_HDR_VERSION_STATIC, EhFrameConstants, EhFrameIterator, EhFrameWriter,
};
use crate::src::diagnostics::x64::eh_frame_x64::{CODE_ALIGNMENT_FACTOR, DATA_ALIGNMENT_FACTOR};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_eh_frame_writer_test;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixinVtable, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct EhFrameWriterTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl EhFrameWriterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const EH_FRAME_WRITER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    /// Being a 7bit positive integer, this also serves as its ULEB128 encoding.
    pub const TEST_REGISTER_CODE: i32 = 0;

    #[inline]
    pub unsafe fn make_iterator(writer: *mut EhFrameWriter) -> EhFrameIterator {
        let mut desc = CodeDesc::new();
        EhFrameWriter::get_eh_frame(writer, &raw mut desc);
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
        type_info: std::ptr::null(),
        slots: EhFrameWriterTestVtable {
            destroy: EhFrameWriterTest::destroy,
            delete: |p0| unsafe {
                EhFrameWriterTest::destroy(p0);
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
pub struct EhFrameWriterTestAlignmentTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestAlignmentTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(writer, 42i32.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"EhFrameConstants::kEhFrameHdrSize % 4".as_ptr(),
                &0,
                &(EhFrameConstants::EH_FRAME_HDR_SIZE % 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"EhFrameConstants::kEhFrameTerminatorSize % 4".as_ptr(),
                &0,
                &(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE % 4),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"0".as_ptr(), c"(iterator.GetBufferSize() - EhFrameConstants::kEhFrameHdrSize - EhFrameConstants::kEhFrameTerminatorSize) % kSystemPointerSize".as_ptr(), &0, &(EhFrameIterator::get_buffer_size(&raw mut iterator).wrapping_sub(EhFrameConstants::EH_FRAME_HDR_SIZE).wrapping_sub(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE) % SYSTEM_POINTER_SIZE));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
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
        rt::temp!(t_4, UniquePtrEhFrameWriterTestAlignmentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrEhFrameWriterTestAlignmentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestAlignmentTest>>(
                    TestFactoryImplVtable::<EhFrameWriterTestAlignmentTest>::new_eh_frame_writer_test_alignment_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTestAlignmentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_ALIGNMENT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
        type_info: std::ptr::null(),
        slots: EhFrameWriterTestAlignmentTestVtable {
            destroy: EhFrameWriterTestAlignmentTest::destroy,
            delete: |p0| unsafe {
                EhFrameWriterTestAlignmentTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EhFrameWriterTestAlignmentTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestFDEHeaderTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestFDEHeaderTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::finish(writer, PROCEDURE_SIZE);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        let cie_size = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        EhFrameIterator::skip(&raw mut iterator, cie_size);
        let fde_size = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"iterator.GetBufferSize()".as_ptr(), c"fde_size + cie_size + EhFrameConstants::kEhFrameTerminatorSize + EhFrameConstants::kEhFrameHdrSize + 2 * kInt32Size".as_ptr(), &EhFrameIterator::get_buffer_size(&raw mut iterator), &fde_size.wrapping_add(cie_size).wrapping_add(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE).wrapping_add(EhFrameConstants::EH_FRAME_HDR_SIZE).wrapping_add(2 * INT32_SIZE));
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let backwards_offset_to_cie_offset = EhFrameIterator::get_current_offset(&raw const iterator);
        let backwards_offset_to_cie = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"backwards_offset_to_cie_offset".as_ptr(),
                c"backwards_offset_to_cie".as_ptr(),
                &raw const backwards_offset_to_cie_offset,
                &raw const backwards_offset_to_cie,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let procedure_address_offset = EhFrameIterator::get_current_offset(&raw const iterator);
        let procedure_address = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-(procedure_address_offset + RoundUp(kProcedureSize, 8))".as_ptr(),
                c"procedure_address".as_ptr(),
                &procedure_address_offset.wrapping_add(round_up_x_i32(PROCEDURE_SIZE, 8)).wrapping_neg(),
                &raw const procedure_address,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let procedure_size = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kProcedureSize".as_ptr(),
                c"procedure_size".as_ptr(),
                PROCEDURE_SIZE_STATIC.p(),
                &raw const procedure_size,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_FDE_HEADER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_fde_header_test_test_info() {
    *EH_FRAME_WRITER_TEST_FDE_HEADER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestFDEHeaderTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FDEHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                49,
            ),
            UniquePtrEhFrameWriterTestFDEHeaderTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestFDEHeaderTest>>(
                    TestFactoryImplVtable::<EhFrameWriterTestFDEHeaderTest>::new_eh_frame_writer_test_fde_header_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const PROCEDURE_SIZE: i32 = 0x5678ABCD;

pub static PROCEDURE_SIZE_STATIC: rt::Const<i32> = rt::Const::new(PROCEDURE_SIZE);

impl EhFrameWriterTestFDEHeaderTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_FDE_HEADER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
        type_info: std::ptr::null(),
        slots: EhFrameWriterTestFDEHeaderTestVtable {
            destroy: EhFrameWriterTestFDEHeaderTest::destroy,
            delete: |p0| unsafe {
                EhFrameWriterTestFDEHeaderTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EhFrameWriterTestFDEHeaderTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSetOffsetTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestSetOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::set_base_address_offset(writer, TEST_BODY_OFFSET as i32);
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::DefCfaOffset,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        90,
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
                c"kOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                TEST_BODY_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SET_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_set_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SET_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestSetOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                78,
            ),
            UniquePtrEhFrameWriterTestSetOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestSetOffsetTest>>(
                    TestFactoryImplVtable::<EhFrameWriterTestSetOffsetTest>::new_eh_frame_writer_test_set_offset_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_OFFSET: u32 = 0x0BADC0DE;

pub static TEST_BODY_OFFSET_STATIC: rt::Const<u32> = rt::Const::new(TEST_BODY_OFFSET);

impl EhFrameWriterTestSetOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_SET_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
        type_info: std::ptr::null(),
        slots: EhFrameWriterTestSetOffsetTestVtable {
            destroy: EhFrameWriterTestSetOffsetTest::destroy,
            delete: |p0| unsafe {
                EhFrameWriterTestSetOffsetTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: EhFrameWriterTestSetOffsetTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestIncreaseOffsetTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestIncreaseOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::set_base_address_offset(writer, FIRST_OFFSET as i32);
        EhFrameWriter::increase_base_address_offset(writer, SECOND_OFFSET as i32);
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::DefCfaOffset,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        108,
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
                c"kFirstOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                FIRST_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::DefCfaOffset,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        112,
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
                c"kFirstOffset + kSecondOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(FIRST_OFFSET + SECOND_OFFSET),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_INCREASE_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_increase_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_INCREASE_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestIncreaseOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IncreaseOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                94,
            ),
            UniquePtrEhFrameWriterTestIncreaseOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestIncreaseOffsetTest>>(TestFactoryImplVtable::<EhFrameWriterTestIncreaseOffsetTest>::new_eh_frame_writer_test_increase_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const FIRST_OFFSET: u32 = 121;

pub static FIRST_OFFSET_STATIC: rt::Const<u32> = rt::Const::new(FIRST_OFFSET);

pub const SECOND_OFFSET: u32 = 16;

impl EhFrameWriterTestIncreaseOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_INCREASE_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestIncreaseOffsetTestVtable {
        destroy: EhFrameWriterTestIncreaseOffsetTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestIncreaseOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestIncreaseOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSetRegisterTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestSetRegisterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::set_base_address_register(writer, test_register);
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaRegister".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::DefCfaRegister,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        128,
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
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::TEST_REGISTER_CODE as u32),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_set_register_test_test_info() {
    *EH_FRAME_WRITER_TEST_SET_REGISTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestSetRegisterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    116,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                116,
            ),
            UniquePtrEhFrameWriterTestSetRegisterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestSetRegisterTest>>(TestFactoryImplVtable::<EhFrameWriterTestSetRegisterTest>::new_eh_frame_writer_test_set_register_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTestSetRegisterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_SET_REGISTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestSetRegisterTestVtable {
        destroy: EhFrameWriterTestSetRegisterTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestSetRegisterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestSetRegisterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSetRegisterAndOffsetTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestSetRegisterAndOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::set_base_address_register_and_offset(
            writer,
            test_register,
            EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET as i32,
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfa".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::DefCfa,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        145,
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
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::TEST_REGISTER_CODE as u32),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        147,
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
                c"kOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_set_register_and_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestSetRegisterAndOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SetRegisterAndOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    133,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                133,
            ),
            UniquePtrEhFrameWriterTestSetRegisterAndOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestSetRegisterAndOffsetTest>>(TestFactoryImplVtable::<EhFrameWriterTestSetRegisterAndOffsetTest>::new_eh_frame_writer_test_set_register_and_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET: u32 = 0x0BADC0DE;

pub static EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<u32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestSetRegisterAndOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_SET_REGISTER_AND_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestSetRegisterAndOffsetTestVtable {
        destroy: EhFrameWriterTestSetRegisterAndOffsetTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestSetRegisterAndOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestSetRegisterAndOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding6bitTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding6bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(
            writer,
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_BODY_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"(1 << 6) | kOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6) | EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_BODY_OFFSET),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding6bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding6bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding6bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    151,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                151,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding6bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding6bitTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding6bitTest>::new_eh_frame_writer_test_pc_offset_encoding6bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_TEST_BODY_OFFSET: i32 = 42;

impl EhFrameWriterTestPcOffsetEncoding6bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding6bitTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding6bitTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding6bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding6bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding6bitDeltaTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding6bitDeltaTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(writer, TEST_BODY_FIRST_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        EhFrameWriter::advance_location(writer, TEST_BODY_SECOND_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"(1 << 6) | kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6) | TEST_BODY_FIRST_OFFSET),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"(1 << 6) | (kSecondOffset - kFirstOffset)".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6) | (TEST_BODY_SECOND_OFFSET - TEST_BODY_FIRST_OFFSET)),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_DELTA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding6bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_DELTA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding6bitDeltaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding6bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                165,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding6bitDeltaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding6bitDeltaTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding6bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding6bit_delta_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const TEST_BODY_FIRST_OFFSET: i32 = 42;

pub const TEST_BODY_SECOND_OFFSET: i32 = 62;

impl EhFrameWriterTestPcOffsetEncoding6bitDeltaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING6BIT_DELTA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding6bitDeltaTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding6bitDeltaTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding6bitDeltaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding6bitDeltaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding8bitTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding8bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(
            writer,
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc1,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding8bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding8bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding8bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding8bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding8bitTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding8bitTest>::new_eh_frame_writer_test_pc_offset_encoding8bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET: i32 = 0x42;

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<i32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestPcOffsetEncoding8bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding8bitTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding8bitTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding8bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding8bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding8bitDeltaTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding8bitDeltaTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(
            writer,
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::advance_location(
            writer,
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::advance_location(writer, THIRD_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()));
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"(1 << 6) | kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6) | EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc1,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"kSecondOffset - kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                    - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc1,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"kThirdOffset - kSecondOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(THIRD_OFFSET - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding8bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding8bitDeltaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding8bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding8bitDeltaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding8bitDeltaTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding8bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding8bit_delta_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET: i32 = 0x10;

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET: i32 = 0x70;

pub const THIRD_OFFSET: i32 = 0xB5;

impl EhFrameWriterTestPcOffsetEncoding8bitDeltaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING8BIT_DELTA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding8bitDeltaTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding8bitDeltaTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding8bitDeltaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding8bitDeltaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding16bitTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding16bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"kMaxUInt16".as_ptr(),
                EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET_STATIC.p(),
                MAX_UINT16_STATIC.p(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(
            writer,
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET.wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc2".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc2,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"iterator.GetNextUInt16()".as_ptr(),
                EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_uint16(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding16bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding16bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding16bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    226,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                226,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding16bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding16bitTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding16bitTest>::new_eh_frame_writer_test_pc_offset_encoding16bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET: i32 = MAX_UINT8 + 42;

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<i32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestPcOffsetEncoding16bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding16bitTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding16bitTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding16bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding16bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding16bitDeltaTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding16bitDeltaTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(
            writer,
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::advance_location(
            writer,
            EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc1,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                TEST_BODY_FIRST_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc2".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc2,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u16>(
                &raw mut gtest_ar,
                c"kSecondOffset - kFirstOffset".as_ptr(),
                c"iterator.GetNextUInt16()".as_ptr(),
                &(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                    - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET),
                &EhFrameIterator::get_next_uint16(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding16bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding16bitDeltaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding16bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    243,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                243,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding16bitDeltaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding16bitDeltaTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding16bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding16bit_delta_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET: i32 = 0x41;

pub static TEST_BODY_FIRST_OFFSET_STATIC: rt::Const<i32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET);

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET: i32 = MAX_UINT8 + 0x42;

impl EhFrameWriterTestPcOffsetEncoding16bitDeltaTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING16BIT_DELTA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding16bitDeltaTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding16bitDeltaTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding16bitDeltaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding16bitDeltaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding32bitTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding32bitTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(
            writer,
            (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET as i32)
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc4".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc4,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        278,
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
                c"kOffset".as_ptr(),
                c"iterator.GetNextUInt32()".as_ptr(),
                EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_uint32(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        279,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding32bit_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding32bitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding32bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    266,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                266,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding32bitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding32bitTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding32bitTest>::new_eh_frame_writer_test_pc_offset_encoding32bit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET: u32 = (MAX_UINT16 + 42) as u32;

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET_STATIC: rt::Const<u32> =
    rt::Const::new(EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_TEST_BODY_OFFSET);

impl EhFrameWriterTestPcOffsetEncoding32bitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding32bitTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding32bitTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding32bitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding32bitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestPcOffsetEncoding32bitDeltaTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestPcOffsetEncoding32bitDeltaTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::advance_location(
            writer,
            (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET as i32)
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::advance_location(
            writer,
            (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET as i32)
                .wrapping_mul(*CODE_ALIGNMENT_FACTOR.p()),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc4".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::AdvanceLoc4,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        297,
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
                c"kFirstOffset".as_ptr(),
                c"iterator.GetNextUInt32()".as_ptr(),
                EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET_STATIC.p(),
                &EhFrameIterator::get_next_uint32(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        298,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, u8>(
                &raw mut gtest_ar,
                c"(1 << 6) | (kSecondOffset - kFirstOffset)".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6)
                    | (EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_SECOND_OFFSET
                        - EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_BODY_FIRST_OFFSET)),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_pc_offset_encoding32bit_delta_test_test_info() {
    *EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestPcOffsetEncoding32bitDeltaTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PcOffsetEncoding32bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    282,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                282,
            ),
            UniquePtrEhFrameWriterTestPcOffsetEncoding32bitDeltaTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestPcOffsetEncoding32bitDeltaTest>>(TestFactoryImplVtable::<EhFrameWriterTestPcOffsetEncoding32bitDeltaTest>::new_eh_frame_writer_test_pc_offset_encoding32bit_delta_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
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
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_PC_OFFSET_ENCODING32BIT_DELTA_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestPcOffsetEncoding32bitDeltaTestVtable {
        destroy: EhFrameWriterTestPcOffsetEncoding32bitDeltaTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestPcOffsetEncoding32bitDeltaTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestPcOffsetEncoding32bitDeltaTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSaveRegisterUnsignedOffsetTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestSaveRegisterUnsignedOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        if TEST_BODY_OFFSET_GUARD.begin() {
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET.start() =
                if *DATA_ALIGNMENT_FACTOR.p() > 0 { 12344 } else { -12344 };
            TEST_BODY_OFFSET_GUARD.end();
        }
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::record_register_saved_to_stack(
            writer,
            test_register,
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"(2 << 6) | kTestRegisterCode".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((2 << 6) | EhFrameWriterTest::TEST_REGISTER_CODE),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        316,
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
                c"static_cast<uint32_t>(kOffset / EhFrameConstants::kDataAlignmentFactor)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(rt::div(
                    *EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
                    *DATA_ALIGNMENT_FACTOR.p(),
                ) as u32),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_save_register_unsigned_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestSaveRegisterUnsignedOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SaveRegisterUnsignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                303,
            ),
            UniquePtrEhFrameWriterTestSaveRegisterUnsignedOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestSaveRegisterUnsignedOffsetTest>>(TestFactoryImplVtable::<EhFrameWriterTestSaveRegisterUnsignedOffsetTest>::new_eh_frame_writer_test_save_register_unsigned_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_TEST_BODY_OFFSET: rt::Late<i32> = rt::Late::zeroed();

pub static TEST_BODY_OFFSET_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl EhFrameWriterTestSaveRegisterUnsignedOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_SAVE_REGISTER_UNSIGNED_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestSaveRegisterUnsignedOffsetTestVtable {
        destroy: EhFrameWriterTestSaveRegisterUnsignedOffsetTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestSaveRegisterUnsignedOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestSaveRegisterUnsignedOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestSaveRegisterSignedOffsetTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestSaveRegisterSignedOffsetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        if EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET_GUARD.begin() {
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.start() =
                if *DATA_ALIGNMENT_FACTOR.p() < 0 { 12344 } else { -12344 };
            EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET_GUARD.end();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"kOffset % EhFrameConstants::kDataAlignmentFactor".as_ptr(),
                c"0".as_ptr(),
                &rt::rem(
                    *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
                    *DATA_ALIGNMENT_FACTOR.p(),
                ),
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::record_register_saved_to_stack(
            writer,
            test_register,
            *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
        );
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kOffsetExtendedSf".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::OffsetExtendedSf,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        338,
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
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::TEST_REGISTER_CODE as u32),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        340,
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
                c"kOffset / EhFrameConstants::kDataAlignmentFactor".as_ptr(),
                c"iterator.GetNextSLeb128()".as_ptr(),
                &rt::div(
                    *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET.p(),
                    *DATA_ALIGNMENT_FACTOR.p(),
                ),
                &EhFrameIterator::get_next_s_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_save_register_signed_offset_test_test_info() {
    *EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestSaveRegisterSignedOffsetTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SaveRegisterSignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                322,
            ),
            UniquePtrEhFrameWriterTestSaveRegisterSignedOffsetTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestSaveRegisterSignedOffsetTest>>(TestFactoryImplVtable::<EhFrameWriterTestSaveRegisterSignedOffsetTest>::new_eh_frame_writer_test_save_register_signed_offset_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET: rt::Late<i32> = rt::Late::zeroed();

pub static EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_TEST_BODY_OFFSET_GUARD: rt::StaticGuard =
    rt::StaticGuard::new();

impl EhFrameWriterTestSaveRegisterSignedOffsetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_SAVE_REGISTER_SIGNED_OFFSET_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestSaveRegisterSignedOffsetTestVtable {
        destroy: EhFrameWriterTestSaveRegisterSignedOffsetTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestSaveRegisterSignedOffsetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestSaveRegisterSignedOffsetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestRegisterNotModifiedTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestRegisterNotModifiedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::record_register_not_modified(writer, test_register);
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<DwarfOpcodes, DwarfOpcodes>(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kSameValue".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &DwarfOpcodes::SameValue,
                &EhFrameIterator::get_next_opcode(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        357,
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
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::TEST_REGISTER_CODE as u32),
                &EhFrameIterator::get_next_u_leb128(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_REGISTER_NOT_MODIFIED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_register_not_modified_test_test_info() {
    *EH_FRAME_WRITER_TEST_REGISTER_NOT_MODIFIED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestRegisterNotModifiedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegisterNotModified".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    345,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                345,
            ),
            UniquePtrEhFrameWriterTestRegisterNotModifiedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestRegisterNotModifiedTest>>(TestFactoryImplVtable::<EhFrameWriterTestRegisterNotModifiedTest>::new_eh_frame_writer_test_register_not_modified_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTestRegisterNotModifiedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_REGISTER_NOT_MODIFIED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestRegisterNotModifiedTestVtable {
        destroy: EhFrameWriterTestRegisterNotModifiedTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestRegisterNotModifiedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestRegisterNotModifiedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestRegisterFollowsInitialRuleTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestRegisterFollowsInitialRuleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let test_register = RegisterBase::<Register>::from_code(EhFrameWriterTest::TEST_REGISTER_CODE as i8);
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::record_register_follows_initial_rule(writer, test_register);
        EhFrameWriter::finish(writer, 100);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        EhFrameIterator::skip_to_fde_directives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"(3 << 6) | kTestRegisterCode".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((3 << 6) | EhFrameWriterTest::TEST_REGISTER_CODE),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_REGISTER_FOLLOWS_INITIAL_RULE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_register_follows_initial_rule_test_test_info() {
    *EH_FRAME_WRITER_TEST_REGISTER_FOLLOWS_INITIAL_RULE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestRegisterFollowsInitialRuleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegisterFollowsInitialRule".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    362,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                362,
            ),
            UniquePtrEhFrameWriterTestRegisterFollowsInitialRuleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestRegisterFollowsInitialRuleTest>>(TestFactoryImplVtable::<EhFrameWriterTestRegisterFollowsInitialRuleTest>::new_eh_frame_writer_test_register_follows_initial_rule_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTestRegisterFollowsInitialRuleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_REGISTER_FOLLOWS_INITIAL_RULE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestRegisterFollowsInitialRuleTestVtable {
        destroy: EhFrameWriterTestRegisterFollowsInitialRuleTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestRegisterFollowsInitialRuleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestRegisterFollowsInitialRuleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTestEhFrameHdrLayoutTest {
    pub base: EhFrameWriterTest,
}

impl EhFrameWriterTestEhFrameHdrLayoutTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            writer = EhFrameWriter::construct(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>
            ))
        );
        EhFrameWriter::initialize(writer);
        EhFrameWriter::finish(writer, CODE_SIZE);
        let mut iterator = EhFrameWriterTest::make_iterator(writer);
        // Skip the .eh_frame.

        let encoded_cie_size = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        EhFrameIterator::skip(&raw mut iterator, encoded_cie_size);
        let cie_size = encoded_cie_size.wrapping_add(INT32_SIZE);
        let encoded_fde_size = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        EhFrameIterator::skip(&raw mut iterator, encoded_fde_size);
        let fde_size = encoded_fde_size.wrapping_add(INT32_SIZE);
        EhFrameIterator::skip(&raw mut iterator, EhFrameConstants::EH_FRAME_TERMINATOR_SIZE);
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

        let eh_frame_hdr_version = EhFrameIterator::get_next_byte(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"EhFrameConstants::kEhFrameHdrVersion".as_ptr(),
                c"eh_frame_hdr_version".as_ptr(),
                EH_FRAME_HDR_VERSION_STATIC.p(),
                &raw const eh_frame_hdr_version,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // .eh_frame pointer encoding specifier.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"EhFrameConstants::kSData4 | EhFrameConstants::kPcRel".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(EhFrameConstants::S_DATA4 as i32 | EhFrameConstants::PC_REL as i32),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Lookup table size encoding specifier.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_dwarf_encoding_specifiers(
                &raw mut gtest_ar,
                c"EhFrameConstants::kUData4".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &EhFrameConstants::U_DATA4,
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Lookup table pointers encoding specifier.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, u8>(
                &raw mut gtest_ar,
                c"EhFrameConstants::kSData4 | EhFrameConstants::kDataRel".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(EhFrameConstants::S_DATA4 as i32 | EhFrameConstants::DATA_REL as i32),
                &EhFrameIterator::get_next_byte(&raw mut iterator),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // A -> D
        let offset_to_eh_frame = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-(EhFrameConstants::kFdeVersionSize + EhFrameConstants::kFdeEncodingSpecifiersSize + eh_frame_size)"
                    .as_ptr(),
                c"offset_to_eh_frame".as_ptr(),
                &(EhFrameConstants::FDE_VERSION_SIZE + EhFrameConstants::FDE_ENCODING_SPECIFIERS_SIZE)
                    .wrapping_add(eh_frame_size)
                    .wrapping_neg(),
                &raw const offset_to_eh_frame,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        455,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let lut_entries = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"lut_entries".as_ptr(),
                &1,
                &raw const lut_entries,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // B -> E
        let offset_to_procedure = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-(eh_frame_size + kPaddingSize + kCodeSize)".as_ptr(),
                c"offset_to_procedure".as_ptr(),
                &eh_frame_size.wrapping_add(PADDING_SIZE).wrapping_add(CODE_SIZE).wrapping_neg(),
                &raw const offset_to_procedure,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        462,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // B -> C
        let offset_to_fde = EhFrameIterator::get_next_uint32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"-(fde_size + EhFrameConstants::kEhFrameTerminatorSize)".as_ptr(),
                c"offset_to_fde".as_ptr(),
                &fde_size.wrapping_add(EhFrameConstants::EH_FRAME_TERMINATOR_SIZE).wrapping_neg(),
                &raw const offset_to_fde,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        467,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static EH_FRAME_WRITER_TEST_EH_FRAME_HDR_LAYOUT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_eh_frame_writer_test_eh_frame_hdr_layout_test_test_info() {
    *EH_FRAME_WRITER_TEST_EH_FRAME_HDR_LAYOUT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrEhFrameWriterTestEhFrameHdrLayoutTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EhFrameHdrLayout".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    376,
                );
                t_2.live()
            },
            get_type_id_eh_frame_writer_test(),
            SuiteApiResolver::<EhFrameWriterTest>::get_set_up_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                376,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                376,
            ),
            UniquePtrEhFrameWriterTestEhFrameHdrLayoutTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<EhFrameWriterTestEhFrameHdrLayoutTest>>(TestFactoryImplVtable::<EhFrameWriterTestEhFrameHdrLayoutTest>::new_eh_frame_writer_test_eh_frame_hdr_layout_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

pub const CODE_SIZE: i32 = 10;

pub const PADDING_SIZE: i32 = 6;

impl EhFrameWriterTestEhFrameHdrLayoutTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EhFrameWriterTest::construct(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EH_FRAME_WRITER_TEST_EH_FRAME_HDR_LAYOUT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { EhFrameWriterTest::destroy(this as *mut EhFrameWriterTest); }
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
    type_info: std::ptr::null(),
    slots: EhFrameWriterTestEhFrameHdrLayoutTestVtable {
        destroy: EhFrameWriterTestEhFrameHdrLayoutTest::destroy,
        delete: |p0| unsafe {
            EhFrameWriterTestEhFrameHdrLayoutTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: EhFrameWriterTestEhFrameHdrLayoutTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
