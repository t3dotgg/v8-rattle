// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/diagnostics/eh-frame-writer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_3641_23641, __Cr_unique_ptr_e916_ee916, make_unique_T_712, unique_ptr_073e, unique_ptr_12b6,
    unique_ptr_2f80, unique_ptr_3700, unique_ptr_39bb, unique_ptr_3d55, unique_ptr_611e, unique_ptr_75cb,
    unique_ptr_7856, unique_ptr_8096, unique_ptr_84f9, unique_ptr_8a86, unique_ptr_aa8d, unique_ptr_c860,
    unique_ptr_ce78, unique_ptr_e253, unique_ptr_e353,
};
use crate::lib::string::basic_string;
use crate::src::codegen::code_desc::CodeDesc;
use crate::src::codegen::register_base::RegisterBase;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::common::globals::{kInt32Size, kMaxUInt16, kMaxUInt16_, kMaxUInt8, kSystemPointerSize};
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::diagnostics::eh_frame::{
    EhFrameConstants, EhFrameConstants_kEhFrameHdrVersion_, EhFrameIterator, EhFrameWriter,
    eh_frame_constants_dwarf_opcodes,
};
use crate::src::diagnostics::x64::eh_frame_x64::{
    EhFrameConstants_kCodeAlignmentFactor, EhFrameConstants_kDataAlignmentFactor,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_EhFrameWriterTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest),
    pub delete: unsafe fn(*mut EhFrameWriterTest),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest),
    pub Setup: unsafe fn(*mut EhFrameWriterTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameWriterTest_vtable {
            destroy: EhFrameWriterTest::dtor,
            delete: |p0| unsafe {
                EhFrameWriterTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EhFrameWriterTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const EhFrameWriterTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    /// Being a 7bit positive integer, this also serves as its ULEB128 encoding.
    pub const kTestRegisterCode: i32 = 0;

    #[inline]
    pub unsafe fn MakeIterator(writer: *mut EhFrameWriter) -> EhFrameIterator {
        let mut desc = CodeDesc::new();
        EhFrameWriter::GetEhFrame(writer, &raw mut desc);
        EhFrameIterator::new(desc.unwinding_info, desc.unwinding_info.offset(desc.unwinding_info_size as isize))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_Alignment_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_Alignment_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_Alignment_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_Alignment_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_Alignment_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_Alignment_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_Alignment_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_Alignment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_Alignment_Test_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTest_Alignment_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameWriterTest_Alignment_Test_vtable {
            destroy: EhFrameWriterTest_Alignment_Test::dtor,
            delete: |p0| unsafe {
                EhFrameWriterTest_Alignment_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: EhFrameWriterTest_Alignment_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EhFrameWriterTest_Alignment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_Alignment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(writer, 42i32.wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()));
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"EhFrameConstants::kEhFrameHdrSize % 4".as_ptr(),
                &0,
                &(EhFrameConstants::kEhFrameHdrSize % 4),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"EhFrameConstants::kEhFrameTerminatorSize % 4".as_ptr(),
                &0,
                &(EhFrameConstants::kEhFrameTerminatorSize % 4),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"(iterator.GetBufferSize() - EhFrameConstants::kEhFrameHdrSize - EhFrameConstants::kEhFrameTerminatorSize) % kSystemPointerSize".as_ptr(), &0, &(EhFrameIterator::GetBufferSize(&raw mut iterator).wrapping_sub(EhFrameConstants::kEhFrameHdrSize).wrapping_sub(EhFrameConstants::kEhFrameTerminatorSize) % kSystemPointerSize));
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_Alignment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_Alignment_Test_test_info_() {
    *EhFrameWriterTest_Alignment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2f80);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Alignment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                35,
            ),
            unique_ptr_2f80::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_Alignment_Test>>(TestFactoryImpl::<
                    EhFrameWriterTest_Alignment_Test,
                >::internal_new_3c7a3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_Alignment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_FDEHeader_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_FDEHeader_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_FDEHeader_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_FDEHeader_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_FDEHeader_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_FDEHeader_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_FDEHeader_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_FDEHeader_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_FDEHeader_Test_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTest_FDEHeader_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameWriterTest_FDEHeader_Test_vtable {
            destroy: EhFrameWriterTest_FDEHeader_Test::dtor,
            delete: |p0| unsafe {
                EhFrameWriterTest_FDEHeader_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: EhFrameWriterTest_FDEHeader_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EhFrameWriterTest_FDEHeader_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_FDEHeader_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::Finish(writer, EhFrameWriterTest_FDEHeader_Test_TestBody_kProcedureSize);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        let cie_size = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        EhFrameIterator::Skip(&raw mut iterator, cie_size);
        let fde_size = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"iterator.GetBufferSize()".as_ptr(), c"fde_size + cie_size + EhFrameConstants::kEhFrameTerminatorSize + EhFrameConstants::kEhFrameHdrSize + 2 * kInt32Size".as_ptr(), &EhFrameIterator::GetBufferSize(&raw mut iterator), &fde_size.wrapping_add(cie_size).wrapping_add(EhFrameConstants::kEhFrameTerminatorSize).wrapping_add(EhFrameConstants::kEhFrameHdrSize).wrapping_add(2 * kInt32Size));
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let backwards_offset_to_cie_offset = EhFrameIterator::GetCurrentOffset(&raw const iterator);
        let backwards_offset_to_cie = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"backwards_offset_to_cie_offset".as_ptr(),
                c"backwards_offset_to_cie".as_ptr(),
                &raw const backwards_offset_to_cie_offset,
                &raw const backwards_offset_to_cie,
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let procedure_address_offset = EhFrameIterator::GetCurrentOffset(&raw const iterator);
        let procedure_address = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-(procedure_address_offset + RoundUp(kProcedureSize, 8))".as_ptr(),
                c"procedure_address".as_ptr(),
                &procedure_address_offset
                    .wrapping_add(RoundUp_i32(EhFrameWriterTest_FDEHeader_Test_TestBody_kProcedureSize, 8))
                    .wrapping_neg(),
                &raw const procedure_address,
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let procedure_size = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kProcedureSize".as_ptr(),
                c"procedure_size".as_ptr(),
                EhFrameWriterTest_FDEHeader_Test_TestBody_kProcedureSize_.p(),
                &raw const procedure_size,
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_FDEHeader_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_FDEHeader_Test_test_info_() {
    *EhFrameWriterTest_FDEHeader_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e916_ee916);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FDEHeader".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                49,
            ),
            __Cr_unique_ptr_e916_ee916::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_FDEHeader_Test>>(TestFactoryImpl::<
                    EhFrameWriterTest_FDEHeader_Test,
                >::internal_new_68e14(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_FDEHeader_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_FDEHeader_Test_TestBody_kProcedureSize: i32 = 0x5678ABCD;

pub static EhFrameWriterTest_FDEHeader_Test_TestBody_kProcedureSize_: rt::Const<i32> =
    rt::Const::new(EhFrameWriterTest_FDEHeader_Test_TestBody_kProcedureSize);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SetOffset_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SetOffset_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_SetOffset_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_SetOffset_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_SetOffset_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_SetOffset_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_SetOffset_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_SetOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_SetOffset_Test_VTABLE: rt::Const<(rt::VTable<EhFrameWriterTest_SetOffset_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EhFrameWriterTest_SetOffset_Test_vtable {
            destroy: EhFrameWriterTest_SetOffset_Test::dtor,
            delete: |p0| unsafe {
                EhFrameWriterTest_SetOffset_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: EhFrameWriterTest_SetOffset_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl EhFrameWriterTest_SetOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_SetOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::SetBaseAddressOffset(writer, EhFrameWriterTest_SetOffset_Test_TestBody_kOffset as i32);
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kDefCfaOffset,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                EhFrameWriterTest_SetOffset_Test_TestBody_kOffset_.p(),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_SetOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_SetOffset_Test_test_info_() {
    *EhFrameWriterTest_SetOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aa8d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                78,
            ),
            unique_ptr_aa8d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_SetOffset_Test>>(TestFactoryImpl::<
                    EhFrameWriterTest_SetOffset_Test,
                >::internal_new_1497b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_SetOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_SetOffset_Test_TestBody_kOffset: u32 = 0x0BADC0DE;

pub static EhFrameWriterTest_SetOffset_Test_TestBody_kOffset_: rt::Const<u32> =
    rt::Const::new(EhFrameWriterTest_SetOffset_Test_TestBody_kOffset);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_IncreaseOffset_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_IncreaseOffset_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_IncreaseOffset_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_IncreaseOffset_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_IncreaseOffset_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_IncreaseOffset_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_IncreaseOffset_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_IncreaseOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_IncreaseOffset_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_IncreaseOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_IncreaseOffset_Test_vtable {
        destroy: EhFrameWriterTest_IncreaseOffset_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_IncreaseOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_IncreaseOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_IncreaseOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_IncreaseOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::SetBaseAddressOffset(writer, EhFrameWriterTest_IncreaseOffset_Test_TestBody_kFirstOffset as i32);
        EhFrameWriter::IncreaseBaseAddressOffset(
            writer,
            EhFrameWriterTest_IncreaseOffset_Test_TestBody_kSecondOffset as i32,
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kDefCfaOffset,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kFirstOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                EhFrameWriterTest_IncreaseOffset_Test_TestBody_kFirstOffset_.p(),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaOffset".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kDefCfaOffset,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kFirstOffset + kSecondOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest_IncreaseOffset_Test_TestBody_kFirstOffset
                    + EhFrameWriterTest_IncreaseOffset_Test_TestBody_kSecondOffset),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        113,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_IncreaseOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_IncreaseOffset_Test_test_info_() {
    *EhFrameWriterTest_IncreaseOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e253);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IncreaseOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                94,
            ),
            unique_ptr_e253::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_IncreaseOffset_Test>>(TestFactoryImpl::<
                        EhFrameWriterTest_IncreaseOffset_Test,
                    >::internal_new_71516(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_IncreaseOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_IncreaseOffset_Test_TestBody_kFirstOffset: u32 = 121;

pub static EhFrameWriterTest_IncreaseOffset_Test_TestBody_kFirstOffset_: rt::Const<u32> =
    rt::Const::new(EhFrameWriterTest_IncreaseOffset_Test_TestBody_kFirstOffset);

pub const EhFrameWriterTest_IncreaseOffset_Test_TestBody_kSecondOffset: u32 = 16;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SetRegister_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SetRegister_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_SetRegister_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_SetRegister_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_SetRegister_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_SetRegister_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_SetRegister_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_SetRegister_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_SetRegister_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_SetRegister_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_SetRegister_Test_vtable {
        destroy: EhFrameWriterTest_SetRegister_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_SetRegister_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_SetRegister_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_SetRegister_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_SetRegister_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test_register =
            RegisterBase::<Register>::internal_from_code_i8_468cf(EhFrameWriterTest::kTestRegisterCode as i8);
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::SetBaseAddressRegister(writer, test_register);
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfaRegister".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kDefCfaRegister,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::kTestRegisterCode as u32),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_SetRegister_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_SetRegister_Test_test_info_() {
    *EhFrameWriterTest_SetRegister_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d55);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetRegister".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                116,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                116,
            ),
            unique_ptr_3d55::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_SetRegister_Test>>(TestFactoryImpl::<
                    EhFrameWriterTest_SetRegister_Test,
                >::internal_new_76c79(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_SetRegister_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SetRegisterAndOffset_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SetRegisterAndOffset_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_SetRegisterAndOffset_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_SetRegisterAndOffset_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_SetRegisterAndOffset_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_SetRegisterAndOffset_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_SetRegisterAndOffset_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_SetRegisterAndOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_SetRegisterAndOffset_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_SetRegisterAndOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_SetRegisterAndOffset_Test_vtable {
        destroy: EhFrameWriterTest_SetRegisterAndOffset_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_SetRegisterAndOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_SetRegisterAndOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_SetRegisterAndOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_SetRegisterAndOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test_register =
            RegisterBase::<Register>::internal_from_code_i8_468cf(EhFrameWriterTest::kTestRegisterCode as i8);
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::SetBaseAddressRegisterAndOffset(
            writer,
            test_register,
            EhFrameWriterTest_SetRegisterAndOffset_Test_TestBody_kOffset as i32,
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kDefCfa".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kDefCfa,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::kTestRegisterCode as u32),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                EhFrameWriterTest_SetRegisterAndOffset_Test_TestBody_kOffset_.p(),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_SetRegisterAndOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_SetRegisterAndOffset_Test_test_info_() {
    *EhFrameWriterTest_SetRegisterAndOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_12b6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SetRegisterAndOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                133,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                133,
            ),
            unique_ptr_12b6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_SetRegisterAndOffset_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_SetRegisterAndOffset_Test>::internal_new_4094e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_SetRegisterAndOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_SetRegisterAndOffset_Test_TestBody_kOffset: u32 = 0x0BADC0DE;

pub static EhFrameWriterTest_SetRegisterAndOffset_Test_TestBody_kOffset_: rt::Const<u32> =
    rt::Const::new(EhFrameWriterTest_SetRegisterAndOffset_Test_TestBody_kOffset);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding6bit_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding6bit_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bit_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bit_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bit_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bit_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bit_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding6bit_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding6bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding6bit_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding6bit_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding6bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding6bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding6bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding6bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding6bit_Test_TestBody_kOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"(1 << 6) | kOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6) | EhFrameWriterTest_PcOffsetEncoding6bit_Test_TestBody_kOffset),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding6bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding6bit_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding6bit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8096);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding6bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                151,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                151,
            ),
            unique_ptr_8096::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding6bit_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding6bit_Test>::internal_new_f01a7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding6bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding6bit_Test_TestBody_kOffset: i32 = 42;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test),
    pub Setup:
        unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_TestBody_kFirstOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_TestBody_kSecondOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"(1 << 6) | kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6) | EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_TestBody_kFirstOffset),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"(1 << 6) | (kSecondOffset - kFirstOffset)".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6)
                    | (EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_TestBody_kSecondOffset
                        - EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_TestBody_kFirstOffset)),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_75cb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding6bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                165,
            ),
            unique_ptr_75cb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test>::internal_new_923e4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_TestBody_kFirstOffset: i32 = 42;

pub const EhFrameWriterTest_PcOffsetEncoding6bitDelta_Test_TestBody_kSecondOffset: i32 = 62;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding8bit_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding8bit_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bit_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bit_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bit_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bit_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bit_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding8bit_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding8bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding8bit_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding8bit_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding8bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding8bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding8bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding8bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding8bit_Test_TestBody_kOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc1,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                EhFrameWriterTest_PcOffsetEncoding8bit_Test_TestBody_kOffset_.p(),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding8bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding8bit_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding8bit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_84f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding8bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_84f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding8bit_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding8bit_Test>::internal_new_547e6(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding8bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding8bit_Test_TestBody_kOffset: i32 = 0x42;

pub static EhFrameWriterTest_PcOffsetEncoding8bit_Test_TestBody_kOffset_: rt::Const<i32> =
    rt::Const::new(EhFrameWriterTest_PcOffsetEncoding8bit_Test_TestBody_kOffset);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test),
    pub Setup:
        unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kFirstOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kSecondOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kThirdOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"(1 << 6) | kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6) | EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kFirstOffset),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc1,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"kSecondOffset - kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kSecondOffset
                    - EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kFirstOffset),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc1,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"kThirdOffset - kSecondOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kThirdOffset
                    - EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kSecondOffset),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_3641_23641);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding8bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                199,
            ),
            __Cr_unique_ptr_3641_23641::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test>::internal_new_25013(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kFirstOffset: i32 = 0x10;

pub const EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kSecondOffset: i32 = 0x70;

pub const EhFrameWriterTest_PcOffsetEncoding8bitDelta_Test_TestBody_kThirdOffset: i32 = 0xB5;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding16bit_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding16bit_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bit_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bit_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bit_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bit_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bit_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding16bit_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding16bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding16bit_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding16bit_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding16bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding16bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding16bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding16bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"kMaxUInt16".as_ptr(),
                EhFrameWriterTest_PcOffsetEncoding16bit_Test_TestBody_kOffset_.p(),
                kMaxUInt16_.p(),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding16bit_Test_TestBody_kOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc2".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc2,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"iterator.GetNextUInt16()".as_ptr(),
                EhFrameWriterTest_PcOffsetEncoding16bit_Test_TestBody_kOffset_.p(),
                &EhFrameIterator::GetNextUInt16(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding16bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding16bit_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding16bit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8a86);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding16bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                226,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                226,
            ),
            unique_ptr_8a86::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding16bit_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding16bit_Test>::internal_new_d48b4(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding16bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding16bit_Test_TestBody_kOffset: i32 = kMaxUInt8 + 42;

pub static EhFrameWriterTest_PcOffsetEncoding16bit_Test_TestBody_kOffset_: rt::Const<i32> =
    rt::Const::new(EhFrameWriterTest_PcOffsetEncoding16bit_Test_TestBody_kOffset);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test),
    pub Setup:
        unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kFirstOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::AdvanceLocation(
            writer,
            EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kSecondOffset
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc1".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc1,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        258,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"kFirstOffset".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kFirstOffset_.p(),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        259,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc2".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc2,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u16(
                &raw mut gtest_ar,
                c"kSecondOffset - kFirstOffset".as_ptr(),
                c"iterator.GetNextUInt16()".as_ptr(),
                &(EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kSecondOffset
                    - EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kFirstOffset),
                &EhFrameIterator::GetNextUInt16(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        263,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3700);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding16bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                243,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                243,
            ),
            unique_ptr_3700::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test>::internal_new_d8072(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kFirstOffset: i32 = 0x41;

pub static EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kFirstOffset_: rt::Const<i32> =
    rt::Const::new(EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kFirstOffset);

pub const EhFrameWriterTest_PcOffsetEncoding16bitDelta_Test_TestBody_kSecondOffset: i32 = kMaxUInt8 + 0x42;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding32bit_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding32bit_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bit_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bit_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bit_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bit_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bit_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bit_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding32bit_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding32bit_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding32bit_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding32bit_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding32bit_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding32bit_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding32bit_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding32bit_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            (EhFrameWriterTest_PcOffsetEncoding32bit_Test_TestBody_kOffset as i32)
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc4".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc4,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kOffset".as_ptr(),
                c"iterator.GetNextUInt32()".as_ptr(),
                EhFrameWriterTest_PcOffsetEncoding32bit_Test_TestBody_kOffset_.p(),
                &EhFrameIterator::GetNextUInt32(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        279,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding32bit_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding32bit_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding32bit_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e353);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding32bit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                266,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                266,
            ),
            unique_ptr_e353::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding32bit_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding32bit_Test>::internal_new_ddd58(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding32bit_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding32bit_Test_TestBody_kOffset: u32 = (kMaxUInt16 + 42) as u32;

pub static EhFrameWriterTest_PcOffsetEncoding32bit_Test_TestBody_kOffset_: rt::Const<u32> =
    rt::Const::new(EhFrameWriterTest_PcOffsetEncoding32bit_Test_TestBody_kOffset);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test),
    pub Setup:
        unsafe fn(*mut EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_vtable {
        destroy: EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::AdvanceLocation(
            writer,
            (EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kFirstOffset as i32)
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::AdvanceLocation(
            writer,
            (EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kSecondOffset as i32)
                .wrapping_mul(*EhFrameConstants_kCodeAlignmentFactor.p()),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kAdvanceLoc4".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kAdvanceLoc4,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        297,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"kFirstOffset".as_ptr(),
                c"iterator.GetNextUInt32()".as_ptr(),
                EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kFirstOffset_.p(),
                &EhFrameIterator::GetNextUInt32(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        298,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u8(
                &raw mut gtest_ar,
                c"(1 << 6) | (kSecondOffset - kFirstOffset)".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((1 << 6)
                    | (EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kSecondOffset
                        - EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kFirstOffset)),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_test_info_() {
    *EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_073e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PcOffsetEncoding32bitDelta".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                282,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                282,
            ),
            unique_ptr_073e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test>::internal_new_5c4b8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kFirstOffset: u32 = (kMaxUInt16 + 0x42) as u32;

pub static EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kFirstOffset_: rt::Const<u32> =
    rt::Const::new(EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kFirstOffset);

pub const EhFrameWriterTest_PcOffsetEncoding32bitDelta_Test_TestBody_kSecondOffset: u32 = (kMaxUInt16 + 0x67) as u32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SaveRegisterUnsignedOffset_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_SaveRegisterUnsignedOffset_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_SaveRegisterUnsignedOffset_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_SaveRegisterUnsignedOffset_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_SaveRegisterUnsignedOffset_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_SaveRegisterUnsignedOffset_Test),
    pub Setup:
        unsafe fn(*mut EhFrameWriterTest_SaveRegisterUnsignedOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_vtable {
        destroy: EhFrameWriterTest_SaveRegisterUnsignedOffset_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_SaveRegisterUnsignedOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_SaveRegisterUnsignedOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_SaveRegisterUnsignedOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test_register =
            RegisterBase::<Register>::internal_from_code_i8_468cf(EhFrameWriterTest::kTestRegisterCode as i8);
        if EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_TestBody_kOffset_guard.begin() {
            *EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_TestBody_kOffset.start() =
                if *EhFrameConstants_kDataAlignmentFactor.p() > 0 { 12344 } else { -12344 };
            EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_TestBody_kOffset_guard.end();
        }
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::RecordRegisterSavedToStack_Register(
            writer,
            test_register,
            *EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_TestBody_kOffset.p(),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"(2 << 6) | kTestRegisterCode".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((2 << 6) | EhFrameWriterTest::kTestRegisterCode),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"static_cast<uint32_t>(kOffset / EhFrameConstants::kDataAlignmentFactor)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(rt::div(
                    *EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_TestBody_kOffset.p(),
                    *EhFrameConstants_kDataAlignmentFactor.p(),
                ) as u32),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_test_info_() {
    *EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c860);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SaveRegisterUnsignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                303,
            ),
            unique_ptr_c860::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_SaveRegisterUnsignedOffset_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_SaveRegisterUnsignedOffset_Test>::internal_new_e7fb1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_SaveRegisterUnsignedOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub static EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_TestBody_kOffset: rt::Late<i32> = rt::Late::zeroed();

pub static EhFrameWriterTest_SaveRegisterUnsignedOffset_Test_TestBody_kOffset_guard: rt::StaticGuard =
    rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SaveRegisterSignedOffset_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_SaveRegisterSignedOffset_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_SaveRegisterSignedOffset_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_SaveRegisterSignedOffset_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_SaveRegisterSignedOffset_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_SaveRegisterSignedOffset_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_SaveRegisterSignedOffset_Test),
    pub Setup:
        unsafe fn(*mut EhFrameWriterTest_SaveRegisterSignedOffset_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_SaveRegisterSignedOffset_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_SaveRegisterSignedOffset_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_SaveRegisterSignedOffset_Test_vtable {
        destroy: EhFrameWriterTest_SaveRegisterSignedOffset_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_SaveRegisterSignedOffset_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_SaveRegisterSignedOffset_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_SaveRegisterSignedOffset_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_SaveRegisterSignedOffset_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test_register =
            RegisterBase::<Register>::internal_from_code_i8_468cf(EhFrameWriterTest::kTestRegisterCode as i8);
        if EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset_guard.begin() {
            *EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset.start() =
                if *EhFrameConstants_kDataAlignmentFactor.p() < 0 { 12344 } else { -12344 };
            EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset_guard.end();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kOffset % EhFrameConstants::kDataAlignmentFactor".as_ptr(),
                c"0".as_ptr(),
                &rt::rem(
                    *EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset.p(),
                    *EhFrameConstants_kDataAlignmentFactor.p(),
                ),
                &0,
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::RecordRegisterSavedToStack_Register(
            writer,
            test_register,
            *EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset.p(),
        );
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kOffsetExtendedSf".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kOffsetExtendedSf,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::kTestRegisterCode as u32),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        340,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"kOffset / EhFrameConstants::kDataAlignmentFactor".as_ptr(),
                c"iterator.GetNextSLeb128()".as_ptr(),
                &rt::div(
                    *EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset.p(),
                    *EhFrameConstants_kDataAlignmentFactor.p(),
                ),
                &EhFrameIterator::GetNextSLeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_SaveRegisterSignedOffset_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_SaveRegisterSignedOffset_Test_test_info_() {
    *EhFrameWriterTest_SaveRegisterSignedOffset_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_611e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SaveRegisterSignedOffset".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                322,
            ),
            unique_ptr_611e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_SaveRegisterSignedOffset_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_SaveRegisterSignedOffset_Test>::internal_new_75ce7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_SaveRegisterSignedOffset_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub static EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset: rt::Late<i32> = rt::Late::zeroed();

pub static EhFrameWriterTest_SaveRegisterSignedOffset_Test_TestBody_kOffset_guard: rt::StaticGuard =
    rt::StaticGuard::new();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_RegisterNotModified_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_RegisterNotModified_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_RegisterNotModified_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_RegisterNotModified_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_RegisterNotModified_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_RegisterNotModified_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_RegisterNotModified_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_RegisterNotModified_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_RegisterNotModified_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_RegisterNotModified_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_RegisterNotModified_Test_vtable {
        destroy: EhFrameWriterTest_RegisterNotModified_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_RegisterNotModified_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_RegisterNotModified_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_RegisterNotModified_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_RegisterNotModified_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test_register =
            RegisterBase::<Register>::internal_from_code_i8_468cf(EhFrameWriterTest::kTestRegisterCode as i8);
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::RecordRegisterNotModified_Register(writer, test_register);
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_f36c3(
                &raw mut gtest_ar,
                c"EhFrameConstants::DwarfOpcodes::kSameValue".as_ptr(),
                c"iterator.GetNextOpcode()".as_ptr(),
                &eh_frame_constants_dwarf_opcodes::kSameValue,
                &EhFrameIterator::GetNextOpcode(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        357,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"static_cast<uint32_t>(kTestRegisterCode)".as_ptr(),
                c"iterator.GetNextULeb128()".as_ptr(),
                &(EhFrameWriterTest::kTestRegisterCode as u32),
                &EhFrameIterator::GetNextULeb128(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        359,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_RegisterNotModified_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_RegisterNotModified_Test_test_info_() {
    *EhFrameWriterTest_RegisterNotModified_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_39bb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterNotModified".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                345,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                345,
            ),
            unique_ptr_39bb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_RegisterNotModified_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_RegisterNotModified_Test>::internal_new_2dd0f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_RegisterNotModified_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_RegisterFollowsInitialRule_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_RegisterFollowsInitialRule_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_RegisterFollowsInitialRule_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_RegisterFollowsInitialRule_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_RegisterFollowsInitialRule_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_RegisterFollowsInitialRule_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_RegisterFollowsInitialRule_Test),
    pub Setup:
        unsafe fn(*mut EhFrameWriterTest_RegisterFollowsInitialRule_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_RegisterFollowsInitialRule_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_RegisterFollowsInitialRule_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_RegisterFollowsInitialRule_Test_vtable {
        destroy: EhFrameWriterTest_RegisterFollowsInitialRule_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_RegisterFollowsInitialRule_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_RegisterFollowsInitialRule_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_RegisterFollowsInitialRule_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_RegisterFollowsInitialRule_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let test_register =
            RegisterBase::<Register>::internal_from_code_i8_468cf(EhFrameWriterTest::kTestRegisterCode as i8);
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::RecordRegisterFollowsInitialRule_Register(writer, test_register);
        EhFrameWriter::Finish(writer, 100);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        EhFrameIterator::SkipToFdeDirectives(&raw mut iterator);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"(3 << 6) | kTestRegisterCode".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &((3 << 6) | EhFrameWriterTest::kTestRegisterCode),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_RegisterFollowsInitialRule_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_RegisterFollowsInitialRule_Test_test_info_() {
    *EhFrameWriterTest_RegisterFollowsInitialRule_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7856);
        <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterFollowsInitialRule".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_EhFrameWriterTest(),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                362,
            ),
            unique_ptr_7856::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_RegisterFollowsInitialRule_Test>>(
                    TestFactoryImpl::<EhFrameWriterTest_RegisterFollowsInitialRule_Test>::internal_new_9d17a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl EhFrameWriterTest_RegisterFollowsInitialRule_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_EhFrameHdrLayout_Test {
    pub base: EhFrameWriterTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EhFrameWriterTest_EhFrameHdrLayout_Test_vtable {
    pub destroy: unsafe fn(*mut EhFrameWriterTest_EhFrameHdrLayout_Test),
    pub delete: unsafe fn(*mut EhFrameWriterTest_EhFrameHdrLayout_Test),
    pub SetUp: unsafe fn(*mut EhFrameWriterTest_EhFrameHdrLayout_Test),
    pub TearDown: unsafe fn(*mut EhFrameWriterTest_EhFrameHdrLayout_Test),
    pub TestBody: unsafe fn(*mut EhFrameWriterTest_EhFrameHdrLayout_Test),
    pub Setup: unsafe fn(*mut EhFrameWriterTest_EhFrameHdrLayout_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static EhFrameWriterTest_EhFrameHdrLayout_Test_VTABLE: rt::Const<(
    rt::VTable<EhFrameWriterTest_EhFrameHdrLayout_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: EhFrameWriterTest_EhFrameHdrLayout_Test_vtable {
        destroy: EhFrameWriterTest_EhFrameHdrLayout_Test::dtor,
        delete: |p0| unsafe {
            EhFrameWriterTest_EhFrameHdrLayout_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: EhFrameWriterTest_EhFrameHdrLayout_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl EhFrameWriterTest_EhFrameHdrLayout_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        EhFrameWriterTest::ctor(this as *mut EhFrameWriterTest);
        *(this as *mut *const rt::Table) =
            &raw const EhFrameWriterTest_EhFrameHdrLayout_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(writer, EhFrameWriter);
        EhFrameWriter::ctor(
            writer,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
        );
        EhFrameWriter::Initialize(writer);
        EhFrameWriter::Finish(writer, EhFrameWriterTest_EhFrameHdrLayout_Test_TestBody_kCodeSize);
        let mut iterator = EhFrameWriterTest::MakeIterator(writer);
        // Skip the .eh_frame.

        let encoded_cie_size = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        EhFrameIterator::Skip(&raw mut iterator, encoded_cie_size);
        let cie_size = encoded_cie_size.wrapping_add(kInt32Size);
        let encoded_fde_size = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        EhFrameIterator::Skip(&raw mut iterator, encoded_fde_size);
        let fde_size = encoded_fde_size.wrapping_add(kInt32Size);
        EhFrameIterator::Skip(&raw mut iterator, EhFrameConstants::kEhFrameTerminatorSize);
        let eh_frame_size = cie_size.wrapping_add(fde_size).wrapping_add(EhFrameConstants::kEhFrameTerminatorSize);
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

        let eh_frame_hdr_version = EhFrameIterator::GetNextByte(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"EhFrameConstants::kEhFrameHdrVersion".as_ptr(),
                c"eh_frame_hdr_version".as_ptr(),
                EhFrameConstants_kEhFrameHdrVersion_.p(),
                &raw const eh_frame_hdr_version,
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // .eh_frame pointer encoding specifier.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"EhFrameConstants::kSData4 | EhFrameConstants::kPcRel".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(EhFrameConstants::kSData4 as i32 | EhFrameConstants::kPcRel as i32),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        442,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Lookup table size encoding specifier.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_DwarfEncodingSpecifiers_u8(
                &raw mut gtest_ar,
                c"EhFrameConstants::kUData4".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &EhFrameConstants::kUData4,
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        445,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // Lookup table pointers encoding specifier.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"EhFrameConstants::kSData4 | EhFrameConstants::kDataRel".as_ptr(),
                c"iterator.GetNextByte()".as_ptr(),
                &(EhFrameConstants::kSData4 as i32 | EhFrameConstants::kDataRel as i32),
                &EhFrameIterator::GetNextByte(&raw mut iterator),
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        // A -> D
        let offset_to_eh_frame = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-(EhFrameConstants::kFdeVersionSize + EhFrameConstants::kFdeEncodingSpecifiersSize + eh_frame_size)"
                    .as_ptr(),
                c"offset_to_eh_frame".as_ptr(),
                &(EhFrameConstants::kFdeVersionSize + EhFrameConstants::kFdeEncodingSpecifiersSize)
                    .wrapping_add(eh_frame_size)
                    .wrapping_neg(),
                &raw const offset_to_eh_frame,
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        455,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let lut_entries = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"lut_entries".as_ptr(),
                &1,
                &raw const lut_entries,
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
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        458,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        // B -> E
        let offset_to_procedure = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-(eh_frame_size + kPaddingSize + kCodeSize)".as_ptr(),
                c"offset_to_procedure".as_ptr(),
                &eh_frame_size
                    .wrapping_add(EhFrameWriterTest_EhFrameHdrLayout_Test_TestBody_kPaddingSize)
                    .wrapping_add(EhFrameWriterTest_EhFrameHdrLayout_Test_TestBody_kCodeSize)
                    .wrapping_neg(),
                &raw const offset_to_procedure,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        462,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        // B -> C
        let offset_to_fde = EhFrameIterator::GetNextUInt32(&raw mut iterator) as i32;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-(fde_size + EhFrameConstants::kEhFrameTerminatorSize)".as_ptr(),
                c"offset_to_fde".as_ptr(),
                &fde_size.wrapping_add(EhFrameConstants::kEhFrameTerminatorSize).wrapping_neg(),
                &raw const offset_to_fde,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                        467,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
    }
}

pub static EhFrameWriterTest_EhFrameHdrLayout_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_EhFrameWriterTest_EhFrameHdrLayout_Test_test_info_() {
    *EhFrameWriterTest_EhFrameHdrLayout_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_ce78);
            <basic_string<i8>>::ctor_0(t_1.p(), c"EhFrameWriterTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"EhFrameHdrLayout".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_EhFrameWriterTest(),
                SuiteApiResolver::<EhFrameWriterTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                    376,
                ),
                SuiteApiResolver::<EhFrameWriterTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/diagnostics/eh-frame-writer-unittest.cc".as_ptr(),
                    376,
                ),
                unique_ptr_ce78::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<EhFrameWriterTest_EhFrameHdrLayout_Test>>(
                        TestFactoryImpl::<EhFrameWriterTest_EhFrameHdrLayout_Test>::internal_new_1a1e1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl EhFrameWriterTest_EhFrameHdrLayout_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { EhFrameWriterTest::dtor(this as *mut EhFrameWriterTest); }
}

pub const EhFrameWriterTest_EhFrameHdrLayout_Test_TestBody_kCodeSize: i32 = 10;

pub const EhFrameWriterTest_EhFrameHdrLayout_Test_TestBody_kPaddingSize: i32 = 6;
