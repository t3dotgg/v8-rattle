// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/jump-threading-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_174b_a174b, __Cr_unique_ptr_1c4d_01c4d, __Cr_unique_ptr_5538_05538, __Cr_unique_ptr_889a_2889a,
    __Cr_unique_ptr_8a62_d8a62, __Cr_unique_ptr_c2ff_dc2ff, make_unique_T_712, unique_ptr_05f2, unique_ptr_104d,
    unique_ptr_1c83, unique_ptr_2956, unique_ptr_2adb, unique_ptr_2e16, unique_ptr_371d, unique_ptr_4b09,
    unique_ptr_4d18, unique_ptr_4d2e, unique_ptr_561e, unique_ptr_5c12, unique_ptr_5c60, unique_ptr_5e27,
    unique_ptr_69d5, unique_ptr_6c35, unique_ptr_6f46, unique_ptr_7119, unique_ptr_7cf9, unique_ptr_8d16,
    unique_ptr_9bd1, unique_ptr_9dd8, unique_ptr_a4cd, unique_ptr_ace6, unique_ptr_b361, unique_ptr_c0ce,
    unique_ptr_c1a1, unique_ptr_c2a6, unique_ptr_c84f, unique_ptr_c8da, unique_ptr_dc40, unique_ptr_dc52,
    unique_ptr_dea0, unique_ptr_eb83, unique_ptr_ff34,
};
use crate::lib::string::basic_string;
use crate::src::base::bit_field::{FlagsConditionField, FlagsModeField, base_kShift_28f21, base_kShift_c9e3a};
use crate::src::base::logging::{CmpEQImpl_bool_bool, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_d44c1};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, LocationOperand, ParallelMove, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{
    kArchJmp, kArchNop, kArchRet, kArchTableSwitch, kEqual, kFlags_branch,
};
use crate::src::compiler::backend::jump_threading::JumpThreading;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_TestWithIsolateAndZone;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCode {
    pub main_isolate_: *mut Isolate,
    pub main_zone_: *mut Zone,
    pub blocks_: ZoneVector<*mut InstructionBlock>,
    pub sequence_: InstructionSequence,
    pub rpo_number_: RpoNumber,
    pub current_: *mut InstructionBlock,
}

impl rt::Destroy for TestCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCode) { TestCode::dtor(this) }
}

impl TestCode {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionSequence::dtor(&raw mut (*this).sequence_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, block_count: usize) {
        (*this).main_isolate_ = isolate;
        (*this).main_zone_ = zone;
        (*this).blocks_ = ZoneVector::<*mut InstructionBlock>::new(Self::main_zone(this));
        InstructionSequence::ctor(
            &raw mut (*this).sequence_,
            Self::main_isolate(this),
            Self::main_zone(this),
            &raw mut (*this).blocks_,
        );
        (*this).rpo_number_ = RpoNumber::FromInt(0);
        (*this).current_ = std::ptr::null_mut::<InstructionBlock>();
        InstructionSequence::IncreaseRpoForTesting(&raw mut (*this).sequence_, block_count);
    }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).main_zone_ }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).main_isolate_ }

    #[inline]
    pub unsafe fn Jump(this: *mut Self, target: i32) -> i32 {
        Self::Start(this, false, false);
        let mut ops: [InstructionOperand; 1] = [Self::UseRpo(this, target)];
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New_usize(
                Self::main_zone(this),
                kArchJmp,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                1,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let pos = ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
            .wrapping_sub(1) as i32;
        Self::End(this);
        pos
    }

    #[inline]
    pub unsafe fn Branch(this: *mut Self, ttarget: i32, ftarget: i32) -> i32 {
        Self::Start(this, false, false);
        let mut ops: [InstructionOperand; 2] = [Self::UseRpo(this, ttarget), Self::UseRpo(this, ftarget)];
        let code: u32 = 119
            | FlagsModeField::base_encode_T_ab1f7::<{ base_kShift_c9e3a }>(kFlags_branch)
            | FlagsConditionField::base_encode_T_32665::<{ base_kShift_28f21 }>(kEqual);
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New_usize(
                Self::main_zone(this),
                code,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                2,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let pos = ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
            .wrapping_sub(1) as i32;
        Self::End(this);
        pos
    }

    #[inline]
    pub unsafe fn Return(this: *mut Self, size: i32, defer: bool, deconstruct_frame: bool) -> i32 {
        Self::Start(this, defer, deconstruct_frame);
        let mut ops: [InstructionOperand; 1] = [Self::Immediate(this, size)];
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New_usize(
                Self::main_zone(this),
                kArchRet,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                1,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let pos = ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
            .wrapping_sub(1) as i32;
        Self::End(this);
        pos
    }

    #[inline]
    pub unsafe fn Nop(this: *mut Self) {
        Self::Start(this, false, false);
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New(Self::main_zone(this), kArchNop),
        );
    }

    #[inline]
    pub unsafe fn Switch_1_2_3_4(this: *mut Self) -> i32 {
        Self::Start(this, false, false);
        let size: i32 = 4;
        let mut ops: [InstructionOperand; 4] =
            [Self::Immediate(this, 1), Self::Immediate(this, 2), Self::Immediate(this, 3), Self::Immediate(this, 4)];
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New_usize(
                Self::main_zone(this),
                kArchTableSwitch,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                size as usize,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let pos = ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
            .wrapping_sub(1) as i32;
        Self::End(this);
        pos
    }

    #[inline]
    pub unsafe fn Case(this: *mut Self) -> RpoNumber {
        rt::check!((*this).current_.is_null(), V8_Fatal, c"(current_) == nullptr");
        Self::Start(this, false, false);
        rt::check!(!(*this).current_.is_null(), V8_Fatal, c"(current_) != nullptr");
        InstructionBlock::set_table_switch_target((*this).current_, true);
        (*this).rpo_number_
    }

    #[inline]
    pub unsafe fn RedundantMoves(this: *mut Self) {
        Self::Start(this, false, false);
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New(Self::main_zone(this), kArchNop),
        );
        let index =
            (ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
                as i32)
                .wrapping_sub(1);
        Self::AddGapMove(
            this,
            index,
            &AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, 13).base.base,
            &AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, 13).base.base,
        );
    }

    #[inline]
    pub unsafe fn NonRedundantMoves(this: *mut Self) {
        Self::Start(this, false, false);
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New(Self::main_zone(this), kArchNop),
        );
        let index =
            (ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
                as i32)
                .wrapping_sub(1);
        Self::AddGapMove(
            this,
            index,
            &ConstantOperand::new(11).base,
            &AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, 11).base.base,
        );
    }

    #[inline]
    pub unsafe fn JumpWithGapMove(this: *mut Self, target: i32, id: i32) -> i32 {
        Self::Start(this, false, false);
        let mut ops: [InstructionOperand; 1] = [Self::UseRpo(this, target)];
        InstructionSequence::AddInstruction(
            &raw mut (*this).sequence_,
            Instruction::New_usize(
                Self::main_zone(this),
                kArchJmp,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                1,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let index =
            (ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
                as i32)
                .wrapping_sub(1);
        let from = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, id).base.base;
        let to = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, id.wrapping_add(1))
            .base
            .base;
        Self::AddGapMove(this, index, &raw const from, &raw const to);
        Self::End(this);
        index
    }

    #[inline]
    pub unsafe fn Other(this: *mut Self) {
        Self::Start(this, false, false);
        InstructionSequence::AddInstruction(&raw mut (*this).sequence_, Instruction::New(Self::main_zone(this), 155));
    }

    #[inline]
    pub unsafe fn End(this: *mut Self) -> RpoNumber {
        Self::Start(this, false, false);
        let end = ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions(&raw const (*this).sequence_))
            as i32;
        if InstructionBlock::code_start((*this).current_) == end {
            // Empty block.  Insert a nop.
            InstructionSequence::AddInstruction(
                &raw mut (*this).sequence_,
                Instruction::New(Self::main_zone(this), kArchNop),
            );
        }
        InstructionSequence::EndBlock(&raw mut (*this).sequence_, InstructionBlock::rpo_number((*this).current_));
        (*this).current_ = std::ptr::null_mut::<InstructionBlock>();
        let rpo_number = (*this).rpo_number_;
        (*this).rpo_number_ = RpoNumber::FromInt((*this).rpo_number_.ToInt().wrapping_add(1));
        rpo_number
    }

    #[inline]
    pub unsafe fn UseRpo(this: *mut Self, num: i32) -> InstructionOperand {
        InstructionSequence::AddImmediate(&raw mut (*this).sequence_, &Constant::new_RpoNumber(RpoNumber::FromInt(num)))
            .base
    }

    #[inline]
    pub unsafe fn Immediate(this: *mut Self, num: i32) -> InstructionOperand {
        let mut t_1 = rt::room!(Constant);
        Constant::ctor(&raw mut t_1, num);
        InstructionSequence::AddImmediate(&raw mut (*this).sequence_, &raw mut t_1).base
    }

    #[inline]
    pub unsafe fn Start(this: *mut Self, deferred: bool, deconstruct_frame: bool) {
        if (*this).current_.is_null() {
            (*this).current_ = Zone::New_InstructionBlock(
                Self::main_zone(this),
                Self::main_zone(this),
                (*this).rpo_number_,
                RpoNumber::Invalid(),
                RpoNumber::Invalid(),
                RpoNumber::Invalid(),
                deferred,
                false,
            );
            if deconstruct_frame {
                InstructionBlock::mark_must_deconstruct_frame((*this).current_);
            }
            ZoneVector::<*mut InstructionBlock>::internal_push_back_T_8c5cf(
                &raw mut (*this).blocks_,
                &raw const (*this).current_,
            );
            InstructionSequence::StartBlock(&raw mut (*this).sequence_, (*this).rpo_number_);
        }
    }

    #[inline]
    pub unsafe fn Defer(this: *mut Self) {
        rt::check!((*this).current_.is_null(), V8_Fatal, c"(current_) == nullptr");
        Self::Start(this, true, false);
    }

    #[inline]
    pub unsafe fn AddGapMove(
        this: *mut Self,
        index: i32,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
    ) {
        ParallelMove::AddMove(
            Instruction::GetOrCreateParallelMove(
                InstructionSequence::InstructionAt(&raw const (*this).sequence_, index),
                Instruction::START,
                Self::main_zone(this),
            ),
            from,
            to,
        );
    }
}

pub unsafe fn VerifyForwarding(code: *mut TestCode, count: i32, expected: *mut i32) {
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(local_zone, Zone);
    Zone::ctor(local_zone, allocator, c"VerifyForwarding".as_ptr());
    let _local_zone = rt::guard(local_zone);
    let mut result = ZoneVector::<RpoNumber>::new(local_zone);
    JumpThreading::ComputeForwarding(local_zone, &raw mut result, &raw mut (*code).sequence_);
    rt::check!(
        count == ZoneVector::<RpoNumber>::size(&raw const result) as i32,
        V8_Fatal,
        c"count == static_cast<int>(result.size())"
    );
    for i in 0..count {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            *expected.offset(i as isize),
            (*ZoneVector::<RpoNumber>::op_index(&raw mut result, i as usize)).ToInt(),
        );
        rt::check!(_cmp, V8_Fatal, c"expected[i] == result[i].ToInt()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwEmpty1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwEmpty1_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwEmpty1_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwEmpty1_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwEmpty1_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwEmpty1_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwEmpty1_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwEmpty1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwEmpty1_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwEmpty1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwEmpty1_Test_vtable {
            destroy: JumpThreadingTest_FwEmpty1_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwEmpty1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwEmpty1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwEmpty1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwEmpty1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 3;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwEmpty1_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwEmpty1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwEmpty1_Test_test_info_() {
    *JumpThreadingTest_FwEmpty1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_69d5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwEmpty1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    183,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                183,
            ),
            unique_ptr_69d5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwEmpty1_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwEmpty1_Test,
                >::internal_new_6919d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwEmpty1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwEmpty1_Test_TestBody_expected: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwEmptyN_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwEmptyN_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwEmptyN_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwEmptyN_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwEmptyN_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwEmptyN_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwEmptyN_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwEmptyN_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwEmptyN_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwEmptyN_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwEmptyN_Test_vtable {
            destroy: JumpThreadingTest_FwEmptyN_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwEmptyN_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwEmptyN_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwEmptyN_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwEmptyN_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 3;
        for i in 0..9i32 {
            rt::local!(code, TestCode);
            TestCode::ctor(
                code,
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                    this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                ),
                kBlockCount,
            );
            let _code = rt::guard(code);
            // B0
            TestCode::Jump(code, 1);
            // B1
            for _ in 0..i {
                TestCode::Nop(code);
            }
            TestCode::Jump(code, 2);
            // B2
            TestCode::End(code);
            VerifyForwarding(
                code,
                kBlockCount as i32,
                JumpThreadingTest_FwEmptyN_Test_TestBody_expected.p() as *mut i32,
            );
        }
    }
}

pub static JumpThreadingTest_FwEmptyN_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwEmptyN_Test_test_info_() {
    *JumpThreadingTest_FwEmptyN_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2956);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwEmptyN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                198,
            ),
            unique_ptr_2956::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwEmptyN_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwEmptyN_Test,
                >::internal_new_f9d6d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwEmptyN_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwEmptyN_Test_TestBody_expected: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwNone1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwNone1_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwNone1_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwNone1_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwNone1_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwNone1_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwNone1_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwNone1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwNone1_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwNone1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwNone1_Test_vtable {
            destroy: JumpThreadingTest_FwNone1_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwNone1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwNone1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwNone1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwNone1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 1;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwNone1_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwNone1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwNone1_Test_test_info_() {
    *JumpThreadingTest_FwNone1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_561e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwNone1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                216,
            ),
            unique_ptr_561e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwNone1_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwNone1_Test,
                >::internal_new_d8ec7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwNone1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwNone1_Test_TestBody_expected: rt::Global<[i32; 1]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves1_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwMoves1_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwMoves1_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwMoves1_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwMoves1_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwMoves1_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwMoves1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwMoves1_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwMoves1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwMoves1_Test_vtable {
            destroy: JumpThreadingTest_FwMoves1_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwMoves1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwMoves1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwMoves1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwMoves1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 1;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::RedundantMoves(code);
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwMoves1_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwMoves1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwMoves1_Test_test_info_() {
    *JumpThreadingTest_FwMoves1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_371d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwMoves1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    227,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                227,
            ),
            unique_ptr_371d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwMoves1_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwMoves1_Test,
                >::internal_new_4bc2c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwMoves1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwMoves1_Test_TestBody_expected: rt::Global<[i32; 1]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves2_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwMoves2_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwMoves2_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwMoves2_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwMoves2_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwMoves2_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwMoves2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwMoves2_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwMoves2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwMoves2_Test_vtable {
            destroy: JumpThreadingTest_FwMoves2_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwMoves2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwMoves2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwMoves2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwMoves2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::RedundantMoves(code);
        TestCode::Jump(code, 1);
        // B1
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwMoves2_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwMoves2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwMoves2_Test_test_info_() {
    *JumpThreadingTest_FwMoves2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7cf9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwMoves2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_7cf9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwMoves2_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwMoves2_Test,
                >::internal_new_05058(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwMoves2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwMoves2_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves2b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves2b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwMoves2b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwMoves2b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwMoves2b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwMoves2b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwMoves2b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwMoves2b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwMoves2b_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwMoves2b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwMoves2b_Test_vtable {
            destroy: JumpThreadingTest_FwMoves2b_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwMoves2b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwMoves2b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwMoves2b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwMoves2b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::NonRedundantMoves(code);
        TestCode::Jump(code, 1);
        // B1
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwMoves2b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwMoves2b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwMoves2b_Test_test_info_() {
    *JumpThreadingTest_FwMoves2b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_05f2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwMoves2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                253,
            ),
            unique_ptr_05f2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwMoves2b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwMoves2b_Test,
                >::internal_new_33d7f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwMoves2b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwMoves2b_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves3a_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves3a_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwMoves3a_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwMoves3a_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwMoves3a_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwMoves3a_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwMoves3a_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwMoves3a_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwMoves3a_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwMoves3a_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwMoves3a_Test_vtable {
            destroy: JumpThreadingTest_FwMoves3a_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwMoves3a_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwMoves3a_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwMoves3a_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwMoves3a_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::JumpWithGapMove(code, 3, 10);
        // B1 (merge B1 into B0, because they have the same gap moves.)
        TestCode::JumpWithGapMove(code, 3, 10);
        // B2 (can not merge B2 into B0, because they have different gap moves.)
        TestCode::JumpWithGapMove(code, 3, 11);
        // B3
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwMoves3a_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwMoves3a_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwMoves3a_Test_test_info_() {
    *JumpThreadingTest_FwMoves3a_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_174b_a174b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwMoves3a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    267,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                267,
            ),
            __Cr_unique_ptr_174b_a174b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwMoves3a_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwMoves3a_Test,
                >::internal_new_a7799(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwMoves3a_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwMoves3a_Test_TestBody_expected: rt::Global<[i32; 4]> = rt::Global::new([0, 0, 2, 3]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves3b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwMoves3b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwMoves3b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwMoves3b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwMoves3b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwMoves3b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwMoves3b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwMoves3b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwMoves3b_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwMoves3b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwMoves3b_Test_vtable {
            destroy: JumpThreadingTest_FwMoves3b_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwMoves3b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwMoves3b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwMoves3b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwMoves3b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 7;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::JumpWithGapMove(code, 6, 10);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 3);
        // B3
        TestCode::JumpWithGapMove(code, 6, 10);
        // B4
        TestCode::Jump(code, 3);
        // B5
        TestCode::Jump(code, 2);
        // B6
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwMoves3b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwMoves3b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwMoves3b_Test_test_info_() {
    *JumpThreadingTest_FwMoves3b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_104d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwMoves3b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_104d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwMoves3b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwMoves3b_Test,
                >::internal_new_d1834(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwMoves3b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwMoves3b_Test_TestBody_expected: rt::Global<[i32; 7]> =
    rt::Global::new([0, 0, 0, 0, 0, 0, 6]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwOther2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwOther2_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwOther2_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwOther2_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwOther2_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwOther2_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwOther2_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwOther2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwOther2_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwOther2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwOther2_Test_vtable {
            destroy: JumpThreadingTest_FwOther2_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwOther2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwOther2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwOther2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwOther2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Other(code);
        TestCode::Jump(code, 1);
        // B1
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwOther2_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwOther2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwOther2_Test_test_info_() {
    *JumpThreadingTest_FwOther2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c8da);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwOther2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                307,
            ),
            unique_ptr_c8da::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwOther2_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwOther2_Test,
                >::internal_new_5fecc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwOther2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwOther2_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwNone2a_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwNone2a_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwNone2a_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwNone2a_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwNone2a_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwNone2a_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwNone2a_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwNone2a_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwNone2a_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwNone2a_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwNone2a_Test_vtable {
            destroy: JumpThreadingTest_FwNone2a_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwNone2a_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwNone2a_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwNone2a_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwNone2a_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwNone2a_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwNone2a_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwNone2a_Test_test_info_() {
    *JumpThreadingTest_FwNone2a_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_1c4d_01c4d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwNone2a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    321,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                321,
            ),
            __Cr_unique_ptr_1c4d_01c4d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwNone2a_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwNone2a_Test,
                >::internal_new_7a889(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwNone2a_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwNone2a_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwNone2b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwNone2b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwNone2b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwNone2b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwNone2b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwNone2b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwNone2b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwNone2b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwNone2b_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwNone2b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwNone2b_Test_vtable {
            destroy: JumpThreadingTest_FwNone2b_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwNone2b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwNone2b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwNone2b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwNone2b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::End(code);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwNone2b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwNone2b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwNone2b_Test_test_info_() {
    *JumpThreadingTest_FwNone2b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1c83);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwNone2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    334,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                334,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                334,
            ),
            unique_ptr_1c83::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwNone2b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwNone2b_Test,
                >::internal_new_325d0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwNone2b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwNone2b_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop1_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop1_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop1_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop1_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop1_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop1_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop1_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop1_Test_vtable {
            destroy: JumpThreadingTest_FwLoop1_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 1;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 0);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop1_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop1_Test_test_info_() {
    *JumpThreadingTest_FwLoop1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2adb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    347,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                347,
            ),
            unique_ptr_2adb::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop1_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop1_Test,
                >::internal_new_3e19d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop1_Test_TestBody_expected: rt::Global<[i32; 1]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop2_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop2_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop2_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop2_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop2_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop2_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop2_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop2_Test_vtable {
            destroy: JumpThreadingTest_FwLoop2_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop2_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop2_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 0);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop2_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop2_Test_test_info_() {
    *JumpThreadingTest_FwLoop2_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c84f);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FwLoop2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        358,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    358,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    358,
                ),
                unique_ptr_c84f::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop2_Test>>(
                        TestFactoryImpl::<JumpThreadingTest_FwLoop2_Test>::internal_new_b3ac4ca88cb53a2f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JumpThreadingTest_FwLoop2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop2_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop3_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop3_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop3_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop3_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop3_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop3_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop3_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop3_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop3_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop3_Test_vtable {
            destroy: JumpThreadingTest_FwLoop3_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop3_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop3_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 3;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 0);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop3_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop3_Test_test_info_() {
    *JumpThreadingTest_FwLoop3_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7119);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_7119::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop3_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop3_Test,
                >::internal_new_a73a5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop3_Test_TestBody_expected: rt::Global<[i32; 3]> = rt::Global::zeroed();

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop1b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop1b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop1b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop1b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop1b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop1b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop1b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop1b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop1b_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop1b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop1b_Test_vtable {
            destroy: JumpThreadingTest_FwLoop1b_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop1b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop1b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop1b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop1b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 1);
        VerifyForwarding(code, 2, JumpThreadingTest_FwLoop1b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop1b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop1b_Test_test_info_() {
    *JumpThreadingTest_FwLoop1b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d2e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop1b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    386,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                386,
            ),
            unique_ptr_4d2e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop1b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop1b_Test,
                >::internal_new_27e4d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop1b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop1b_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop2b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop2b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop2b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop2b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop2b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop2b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop2b_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop2b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop2b_Test_vtable {
            destroy: JumpThreadingTest_FwLoop2b_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop2b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop2b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop2b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop2b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 3;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 1);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop2b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop2b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop2b_Test_test_info_() {
    *JumpThreadingTest_FwLoop2b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c0ce);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    399,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                399,
            ),
            unique_ptr_c0ce::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop2b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop2b_Test,
                >::internal_new_7f8ff(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop2b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop2b_Test_TestBody_expected: rt::Global<[i32; 3]> = rt::Global::new([1, 1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop3b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop3b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop3b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop3b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop3b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop3b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop3b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop3b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop3b_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop3b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop3b_Test_vtable {
            destroy: JumpThreadingTest_FwLoop3b_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop3b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop3b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop3b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop3b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 3);
        // B3
        TestCode::Jump(code, 1);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop3b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop3b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop3b_Test_test_info_() {
    *JumpThreadingTest_FwLoop3b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop3b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    414,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                414,
            ),
            unique_ptr_dc40::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop3b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop3b_Test,
                >::internal_new_75281(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop3b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop3b_Test_TestBody_expected: rt::Global<[i32; 4]> = rt::Global::new([1, 1, 1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1a_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1a_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop2_1a_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop2_1a_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop2_1a_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop2_1a_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop2_1a_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop2_1a_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop2_1a_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_FwLoop2_1a_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwLoop2_1a_Test_vtable {
        destroy: JumpThreadingTest_FwLoop2_1a_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwLoop2_1a_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwLoop2_1a_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwLoop2_1a_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop2_1a_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 5;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 3);
        // B3
        TestCode::Jump(code, 1);
        // B4
        TestCode::Jump(code, 2);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop2_1a_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop2_1a_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop2_1a_Test_test_info_() {
    *JumpThreadingTest_FwLoop2_1a_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8a62_d8a62);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop2_1a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    431,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                431,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                431,
            ),
            __Cr_unique_ptr_8a62_d8a62::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop2_1a_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop2_1a_Test,
                >::internal_new_d6814(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop2_1a_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop2_1a_Test_TestBody_expected: rt::Global<[i32; 5]> = rt::Global::new([1, 1, 1, 1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop2_1b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop2_1b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop2_1b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop2_1b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop2_1b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop2_1b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop2_1b_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_FwLoop2_1b_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwLoop2_1b_Test_vtable {
        destroy: JumpThreadingTest_FwLoop2_1b_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwLoop2_1b_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwLoop2_1b_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwLoop2_1b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop2_1b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 5;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 4);
        // B3
        TestCode::Jump(code, 1);
        // B4
        TestCode::Jump(code, 2);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop2_1b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop2_1b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop2_1b_Test_test_info_() {
    *JumpThreadingTest_FwLoop2_1b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc52);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop2_1b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_dc52::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop2_1b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop2_1b_Test,
                >::internal_new_7bc39(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop2_1b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop2_1b_Test_TestBody_expected: rt::Global<[i32; 5]> = rt::Global::new([2, 2, 2, 2, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1c_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1c_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop2_1c_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop2_1c_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop2_1c_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop2_1c_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop2_1c_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop2_1c_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop2_1c_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_FwLoop2_1c_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwLoop2_1c_Test_vtable {
        destroy: JumpThreadingTest_FwLoop2_1c_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwLoop2_1c_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwLoop2_1c_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwLoop2_1c_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop2_1c_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 5;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 4);
        // B3
        TestCode::Jump(code, 2);
        // B4
        TestCode::Jump(code, 1);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop2_1c_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop2_1c_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop2_1c_Test_test_info_() {
    *JumpThreadingTest_FwLoop2_1c_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4b09);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop2_1c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    469,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                469,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                469,
            ),
            unique_ptr_4b09::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop2_1c_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop2_1c_Test,
                >::internal_new_efe42(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop2_1c_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop2_1c_Test_TestBody_expected: rt::Global<[i32; 5]> = rt::Global::new([1, 1, 1, 1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1d_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop2_1d_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop2_1d_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop2_1d_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop2_1d_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop2_1d_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop2_1d_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop2_1d_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop2_1d_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_FwLoop2_1d_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwLoop2_1d_Test_vtable {
        destroy: JumpThreadingTest_FwLoop2_1d_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwLoop2_1d_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwLoop2_1d_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwLoop2_1d_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop2_1d_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 5;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 1);
        // B3
        TestCode::Jump(code, 1);
        // B4
        TestCode::Jump(code, 1);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop2_1d_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop2_1d_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop2_1d_Test_test_info_() {
    *JumpThreadingTest_FwLoop2_1d_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9bd1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop2_1d".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    488,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                488,
            ),
            unique_ptr_9bd1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop2_1d_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop2_1d_Test,
                >::internal_new_1a70a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop2_1d_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop2_1d_Test_TestBody_expected: rt::Global<[i32; 5]> = rt::Global::new([1, 1, 1, 1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop3_1a_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop3_1a_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop3_1a_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop3_1a_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop3_1a_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop3_1a_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop3_1a_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop3_1a_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop3_1a_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_FwLoop3_1a_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwLoop3_1a_Test_vtable {
        destroy: JumpThreadingTest_FwLoop3_1a_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwLoop3_1a_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwLoop3_1a_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwLoop3_1a_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop3_1a_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 6;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 1);
        // B1
        TestCode::Jump(code, 2);
        // B2
        TestCode::Jump(code, 3);
        // B3
        TestCode::Jump(code, 2);
        // B4
        TestCode::Jump(code, 1);
        // B5
        TestCode::Jump(code, 0);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop3_1a_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop3_1a_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop3_1a_Test_test_info_() {
    *JumpThreadingTest_FwLoop3_1a_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ace6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop3_1a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    507,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                507,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                507,
            ),
            unique_ptr_ace6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop3_1a_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop3_1a_Test,
                >::internal_new_9fe0d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop3_1a_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop3_1a_Test_TestBody_expected: rt::Global<[i32; 6]> =
    rt::Global::new([2, 2, 2, 2, 2, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop4a_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop4a_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop4a_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop4a_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop4a_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop4a_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop4a_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop4a_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop4a_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop4a_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop4a_Test_vtable {
            destroy: JumpThreadingTest_FwLoop4a_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop4a_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop4a_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop4a_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop4a_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 2;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::JumpWithGapMove(code, 1, 10);
        // B1
        TestCode::JumpWithGapMove(code, 0, 10);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop4a_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop4a_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop4a_Test_test_info_() {
    *JumpThreadingTest_FwLoop4a_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b361);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop4a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                528,
            ),
            unique_ptr_b361::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop4a_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop4a_Test,
                >::internal_new_ea0c5(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop4a_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop4a_Test_TestBody_expected: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop4b_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwLoop4b_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwLoop4b_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwLoop4b_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwLoop4b_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwLoop4b_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwLoop4b_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwLoop4b_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwLoop4b_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_FwLoop4b_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_FwLoop4b_Test_vtable {
            destroy: JumpThreadingTest_FwLoop4b_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_FwLoop4b_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_FwLoop4b_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_FwLoop4b_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwLoop4b_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Jump(code, 3);
        // B1
        TestCode::JumpWithGapMove(code, 2, 10);
        // B2
        TestCode::Jump(code, 0);
        // B3
        TestCode::JumpWithGapMove(code, 2, 10);
        VerifyForwarding(code, kBlockCount as i32, JumpThreadingTest_FwLoop4b_Test_TestBody_expected.p() as *mut i32);
    }
}

pub static JumpThreadingTest_FwLoop4b_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwLoop4b_Test_test_info_() {
    *JumpThreadingTest_FwLoop4b_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dea0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwLoop4b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    541,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                541,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                541,
            ),
            unique_ptr_dea0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwLoop4b_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwLoop4b_Test,
                >::internal_new_06957(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwLoop4b_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_FwLoop4b_Test_TestBody_expected: rt::Global<[i32; 4]> = rt::Global::new([3, 3, 3, 3]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwDiamonds_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwDiamonds_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwDiamonds_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwDiamonds_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwDiamonds_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwDiamonds_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwDiamonds_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwDiamonds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwDiamonds_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_FwDiamonds_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwDiamonds_Test_vtable {
        destroy: JumpThreadingTest_FwDiamonds_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwDiamonds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwDiamonds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwDiamonds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwDiamonds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        for i in 0..2i32 {
            for j in 0..2i32 {
                rt::local!(code, TestCode);
                TestCode::ctor(
                    code,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                    kBlockCount,
                );
                let _code = rt::guard(code);
                // B0
                TestCode::Branch(code, 1, 2);
                // B1
                if i != 0 {
                    TestCode::Other(code);
                }
                TestCode::Jump(code, 3);
                // B2
                if j != 0 {
                    TestCode::Other(code);
                }
                TestCode::Jump(code, 3);
                // B3
                TestCode::End(code);
                let mut expected: [i32; 4] = [0, if i != 0 { 1 } else { 3 }, if j != 0 { 2 } else { 3 }, 3];
                VerifyForwarding(code, kBlockCount as i32, &raw mut expected as *mut i32);
            }
        }
    }
}

pub static JumpThreadingTest_FwDiamonds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwDiamonds_Test_test_info_() {
    *JumpThreadingTest_FwDiamonds_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8d16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwDiamonds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    558,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                558,
            ),
            unique_ptr_8d16::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwDiamonds_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwDiamonds_Test,
                >::internal_new_baa7a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwDiamonds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwDiamonds2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwDiamonds2_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwDiamonds2_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwDiamonds2_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwDiamonds2_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwDiamonds2_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwDiamonds2_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwDiamonds2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwDiamonds2_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_FwDiamonds2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwDiamonds2_Test_vtable {
        destroy: JumpThreadingTest_FwDiamonds2_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwDiamonds2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwDiamonds2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwDiamonds2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwDiamonds2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 5;
        for i in 0..2i32 {
            for j in 0..2i32 {
                for k in 0..2i32 {
                    rt::local!(code, TestCode);
                    TestCode::ctor(
                        code,
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                        ),
                        kBlockCount,
                    );
                    let _code = rt::guard(code);
                    // B0
                    TestCode::Branch(code, 1, 2);
                    // B1
                    if i != 0 {
                        TestCode::Other(code);
                    }
                    TestCode::Jump(code, 3);
                    // B2
                    if j != 0 {
                        TestCode::Other(code);
                    }
                    TestCode::Jump(code, 3);
                    // B3
                    if k != 0 {
                        TestCode::NonRedundantMoves(code);
                    }
                    TestCode::Jump(code, 4);
                    // B4
                    TestCode::End(code);
                    let merge: i32 = if k != 0 { 3 } else { 4 };
                    let mut expected: [i32; 5] =
                        [0, if i != 0 { 1 } else { merge }, if j != 0 { 2 } else { merge }, merge, 4];
                    VerifyForwarding(code, kBlockCount as i32, &raw mut expected as *mut i32);
                }
            }
        }
    }
}

pub static JumpThreadingTest_FwDiamonds2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwDiamonds2_Test_test_info_() {
    *JumpThreadingTest_FwDiamonds2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5e27);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FwDiamonds2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    581,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                581,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                581,
            ),
            unique_ptr_5e27::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwDiamonds2_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_FwDiamonds2_Test,
                >::internal_new_38fbb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_FwDiamonds2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwDoubleDiamonds_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwDoubleDiamonds_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwDoubleDiamonds_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwDoubleDiamonds_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwDoubleDiamonds_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwDoubleDiamonds_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwDoubleDiamonds_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwDoubleDiamonds_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwDoubleDiamonds_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_FwDoubleDiamonds_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwDoubleDiamonds_Test_vtable {
        destroy: JumpThreadingTest_FwDoubleDiamonds_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwDoubleDiamonds_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwDoubleDiamonds_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwDoubleDiamonds_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwDoubleDiamonds_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 7;
        for i in 0..2i32 {
            for j in 0..2i32 {
                for x in 0..2i32 {
                    for y in 0..2i32 {
                        rt::local!(code, TestCode);
                        TestCode::ctor(
                            code,
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                            ),
                            kBlockCount,
                        );
                        let _code = rt::guard(code);
                        // B0
                        TestCode::Branch(code, 1, 2);
                        // B1
                        if i != 0 {
                            TestCode::Other(code);
                        }
                        TestCode::Jump(code, 3);
                        // B2
                        if j != 0 {
                            TestCode::Other(code);
                        }
                        TestCode::Jump(code, 3);
                        // B3
                        TestCode::Branch(code, 4, 5);
                        // B4
                        if x != 0 {
                            TestCode::Other(code);
                        }
                        TestCode::Jump(code, 6);
                        // B5
                        if y != 0 {
                            TestCode::Other(code);
                        }
                        TestCode::Jump(code, 6);
                        // B6
                        TestCode::End(code);
                        let mut expected: [i32; 7] = [
                            0,
                            if i != 0 { 1 } else { 3 },
                            if j != 0 { 2 } else { 3 },
                            3,
                            if x != 0 { 4 } else { 6 },
                            if y != 0 { 5 } else { 6 },
                            6,
                        ];
                        VerifyForwarding(code, kBlockCount as i32, &raw mut expected as *mut i32);
                    }
                }
            }
        }
    }
}

pub static JumpThreadingTest_FwDoubleDiamonds_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwDoubleDiamonds_Test_test_info_() {
    *JumpThreadingTest_FwDoubleDiamonds_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_eb83);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FwDoubleDiamonds".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        609,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    609,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    609,
                ),
                unique_ptr_eb83::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwDoubleDiamonds_Test>>(
                        TestFactoryImpl::<JumpThreadingTest_FwDoubleDiamonds_Test>::internal_new_96ef2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JumpThreadingTest_FwDoubleDiamonds_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn RunPermutationsRecursive<const N: usize, const kSize: i32>(
    isolate: *mut Isolate,
    zone: *mut Zone,
    outer: *mut i32,
    start: i32,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    let mut permutation = rt::room::<[i32; N]>();
    for i in 0..kSize {
        *(&raw mut permutation as *mut i32).offset(i as isize) = *outer.offset(i as isize);
    }
    let count: i32 = kSize.wrapping_sub(start);
    if count == 0 {
        rt::known(run)(isolate, zone, &raw mut permutation as *mut i32, kSize);
        return;
    }
    for i in start..kSize {
        *(&raw mut permutation as *mut i32).offset(start as isize) = *outer.offset(i as isize);
        *(&raw mut permutation as *mut i32).offset(i as isize) = *outer.offset(start as isize);
        RunPermutationsRecursive::<N, kSize>(
            isolate,
            zone,
            &raw mut permutation as *mut i32,
            start.wrapping_add(1),
            run,
        );
        *(&raw mut permutation as *mut i32).offset(i as isize) = *outer.offset(i as isize);
        *(&raw mut permutation as *mut i32).offset(start as isize) = *outer.offset(start as isize);
    }
}

pub unsafe fn RunPermutationsRecursive_5(
    isolate: *mut Isolate,
    zone: *mut Zone,
    outer: *mut i32,
    start: i32,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    rt::local!(permutation, [i32; 5]);
    for i in 0..5i32 {
        *(permutation as *mut i32).offset(i as isize) = *outer.offset(i as isize);
    }
    let count: i32 = 5i32.wrapping_sub(start);
    if count == 0 {
        rt::known(run)(isolate, zone, permutation as *mut i32, 5);
        return;
    }
    for i in start..5 {
        *(permutation as *mut i32).offset(start as isize) = *outer.offset(i as isize);
        *(permutation as *mut i32).offset(i as isize) = *outer.offset(start as isize);
        RunPermutationsRecursive_5(isolate, zone, permutation as *mut i32, start.wrapping_add(1), run);
        *(permutation as *mut i32).offset(i as isize) = *outer.offset(i as isize);
        *(permutation as *mut i32).offset(start as isize) = *outer.offset(start as isize);
    }
}

pub unsafe fn RunAllPermutations<const N: usize, const kSize: i32>(
    isolate: *mut Isolate,
    zone: *mut Zone,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    let mut permutation = rt::room::<[i32; N]>();
    for i in 0..kSize {
        *(&raw mut permutation as *mut i32).offset(i as isize) = i;
    }
    RunPermutationsRecursive::<N, kSize>(isolate, zone, &raw mut permutation as *mut i32, 0, run);
}

pub unsafe fn RunAllPermutations_5(
    isolate: *mut Isolate,
    zone: *mut Zone,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    rt::local!(permutation, [i32; 5]);
    for i in 0..5i32 {
        *(permutation as *mut i32).offset(i as isize) = i;
    }
    RunPermutationsRecursive_5(isolate, zone, permutation as *mut i32, 0, run);
}

pub unsafe fn PrintPermutation(permutation: *mut i32, size: i32) {
    rt::printf(c"{ ".as_ptr(), rt::va!());
    for i in 0..size {
        if i > 0 {
            rt::printf(c", ".as_ptr(), rt::va!());
        }
        rt::printf(c"%d".as_ptr(), rt::va!(*permutation.offset(i as isize)));
    }
    rt::printf(c" }\n".as_ptr(), rt::va!());
}

pub unsafe fn find(x: i32, permutation: *mut i32, size: i32) -> i32 {
    for i in 0..size {
        if *permutation.offset(i as isize) == x {
            return i;
        }
    }
    size
}

pub unsafe fn RunPermutedChain(isolate: *mut Isolate, zone: *mut Zone, permutation: *mut i32, size: i32) {
    let kBlockCount = size.wrapping_add(2);
    rt::local!(code, TestCode);
    TestCode::ctor(code, isolate, zone, kBlockCount as usize);
    let _code = rt::guard(code);
    let mut cur: i32 = -1;
    for i in 0..size {
        TestCode::Jump(code, find(cur.wrapping_add(1), permutation, size).wrapping_add(1));
        cur = *permutation.offset(i as isize);
    }
    TestCode::Jump(code, find(cur.wrapping_add(1), permutation, size).wrapping_add(1));
    TestCode::End(code);
    let mut expected: [i32; 7] = [
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
    ];
    VerifyForwarding(code, kBlockCount, &raw mut expected as *mut i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwPermuted_chain_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwPermuted_chain_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwPermuted_chain_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwPermuted_chain_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwPermuted_chain_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwPermuted_chain_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwPermuted_chain_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwPermuted_chain_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwPermuted_chain_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_FwPermuted_chain_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwPermuted_chain_Test_vtable {
        destroy: JumpThreadingTest_FwPermuted_chain_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwPermuted_chain_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwPermuted_chain_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwPermuted_chain_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwPermuted_chain_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunAllPermutations::<3, 3>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Some(RunPermutedChain),
        );
        RunAllPermutations::<4, 4>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Some(RunPermutedChain),
        );
        RunAllPermutations_5(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Some(RunPermutedChain),
        );
    }
}

pub static JumpThreadingTest_FwPermuted_chain_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwPermuted_chain_Test_test_info_() {
    *JumpThreadingTest_FwPermuted_chain_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_5538_05538);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FwPermuted_chain".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        704,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    704,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    704,
                ),
                __Cr_unique_ptr_5538_05538::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwPermuted_chain_Test>>(
                        TestFactoryImpl::<JumpThreadingTest_FwPermuted_chain_Test>::internal_new_f7641(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JumpThreadingTest_FwPermuted_chain_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn RunPermutedDiamond(isolate: *mut Isolate, zone: *mut Zone, permutation: *mut i32, size: i32) {
    let kBlockCount: usize = 6;
    rt::local!(code, TestCode);
    TestCode::ctor(code, isolate, zone, kBlockCount);
    let _code = rt::guard(code);
    let br: i32 = 1i32.wrapping_add(find(0, permutation, size));
    TestCode::Jump(code, br);
    for i in 0..size {
        match *permutation.offset(i as isize) {
            0 => {
                TestCode::Branch(
                    code,
                    1i32.wrapping_add(find(1, permutation, size)),
                    1i32.wrapping_add(find(2, permutation, size)),
                );
            }
            1 => {
                TestCode::Jump(code, 1i32.wrapping_add(find(3, permutation, size)));
            }
            2 => {
                TestCode::Jump(code, 1i32.wrapping_add(find(3, permutation, size)));
            }
            3 => {
                TestCode::Jump(code, 5);
            }
            _ => {}
        }
    }
    TestCode::End(code);
    let mut expected: [i32; 6] = [br, 5, 5, 5, 5, 5];
    *(&raw mut expected as *mut i32).offset(br as isize) = br;
    VerifyForwarding(code, kBlockCount as i32, &raw mut expected as *mut i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwPermuted_diamond_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_FwPermuted_diamond_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_FwPermuted_diamond_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_FwPermuted_diamond_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_FwPermuted_diamond_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_FwPermuted_diamond_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_FwPermuted_diamond_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_FwPermuted_diamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_FwPermuted_diamond_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_FwPermuted_diamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_FwPermuted_diamond_Test_vtable {
        destroy: JumpThreadingTest_FwPermuted_diamond_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_FwPermuted_diamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_FwPermuted_diamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_FwPermuted_diamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_FwPermuted_diamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        RunAllPermutations::<4, 4>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            Some(RunPermutedDiamond),
        );
    }
}

pub static JumpThreadingTest_FwPermuted_diamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_FwPermuted_diamond_Test_test_info_() {
    *JumpThreadingTest_FwPermuted_diamond_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5c60);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FwPermuted_diamond".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        740,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    740,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    740,
                ),
                unique_ptr_5c60::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_FwPermuted_diamond_Test>>(
                        TestFactoryImpl::<JumpThreadingTest_FwPermuted_diamond_Test>::internal_new_bf97a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JumpThreadingTest_FwPermuted_diamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub unsafe fn ApplyForwarding(code: *mut TestCode, size: i32, forward: *mut i32) {
    InstructionSequence::RecomputeAssemblyOrderForTesting(&raw mut (*code).sequence_);
    let mut vector = ZoneVector::<RpoNumber>::new(TestCode::main_zone(code));
    for i in 0..size {
        ZoneVector::<RpoNumber>::internal_push_back_T_ed28d(
            &raw mut vector,
            &mut RpoNumber::FromInt(*forward.offset(i as isize)),
        );
    }
    JumpThreading::ApplyForwarding(TestCode::main_zone(code), &raw const vector, &raw mut (*code).sequence_);
}

pub unsafe fn CheckJump(code: *mut TestCode, pos: i32, target: i32) {
    let instr = InstructionSequence::InstructionAt(&raw const (*code).sequence_, pos);
    let _cmp = base_CmpEQImpl_T_T_424_d44c1(kArchJmp, Instruction::arch_opcode(instr));
    rt::check!(_cmp, V8_Fatal, c"kArchJmp == instr->arch_opcode()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Instruction::InputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"1 == static_cast<int>(instr->InputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::OutputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->OutputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::TempCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->TempCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        target,
        InstructionSequence::InputRpo(&raw mut (*code).sequence_, instr, 0).ToInt(),
    );
    rt::check!(_cmp, V8_Fatal, c"target == code->sequence_.InputRpo(instr, 0).ToInt()");
}

pub unsafe fn CheckRet(code: *mut TestCode, pos: i32) {
    let instr = InstructionSequence::InstructionAt(&raw const (*code).sequence_, pos);
    let _cmp = base_CmpEQImpl_T_T_424_d44c1(kArchRet, Instruction::arch_opcode(instr));
    rt::check!(_cmp, V8_Fatal, c"kArchRet == instr->arch_opcode()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(1, Instruction::InputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"1 == static_cast<int>(instr->InputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::OutputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->OutputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::TempCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->TempCount())");
}

pub unsafe fn CheckNop(code: *mut TestCode, pos: i32) {
    let instr = InstructionSequence::InstructionAt(&raw const (*code).sequence_, pos);
    let _cmp = base_CmpEQImpl_T_T_424_d44c1(kArchNop, Instruction::arch_opcode(instr));
    rt::check!(_cmp, V8_Fatal, c"kArchNop == instr->arch_opcode()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::InputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->InputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::OutputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->OutputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::TempCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->TempCount())");
}

pub unsafe fn CheckBranch(code: *mut TestCode, pos: i32, t1: i32, t2: i32) {
    let instr = InstructionSequence::InstructionAt(&raw const (*code).sequence_, pos);
    let _cmp = base_CmpEQImpl_T_T_424_52daf(2, Instruction::InputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(instr->InputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::OutputCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->OutputCount())");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::TempCount(instr) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(instr->TempCount())");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(t1, InstructionSequence::InputRpo(&raw mut (*code).sequence_, instr, 0).ToInt());
    rt::check!(_cmp, V8_Fatal, c"t1 == code->sequence_.InputRpo(instr, 0).ToInt()");
    let _cmp =
        base_CmpEQImpl_T_T_424_52daf(t2, InstructionSequence::InputRpo(&raw mut (*code).sequence_, instr, 1).ToInt());
    rt::check!(_cmp, V8_Fatal, c"t2 == code->sequence_.InputRpo(instr, 1).ToInt()");
}

pub unsafe fn CheckBlockSwitchTarget(code: *mut TestCode, rpo: RpoNumber, expect_switch_target: bool) {
    let _cmp = CmpEQImpl_bool_bool(
        InstructionBlock::IsTableSwitchTarget(InstructionSequence::InstructionBlockAt(&raw mut (*code).sequence_, rpo)),
        expect_switch_target,
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"code->sequence_.InstructionBlockAt(rpo)->IsTableSwitchTarget() == expect_switch_target"
    );
}

pub unsafe fn CheckAssemblyOrder(code: *mut TestCode, size: i32, expected: *mut i32) {
    let mut i: i32 = 0;
    let range_1 = InstructionSequence::instruction_blocks(&raw const (*code).sequence_);
    for block in rt::values(
        ZoneVector::<*mut InstructionBlock>::begin_const(range_1),
        ZoneVector::<*mut InstructionBlock>::end_const(range_1),
    ) {
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(*expected.offset(i as isize), InstructionBlock::ao_number(block).ToInt());
        i = i.wrapping_add(1);
        rt::check!(_cmp, V8_Fatal, c"expected[i++] == block->ao_number().ToInt()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire1_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_Rewire1_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_Rewire1_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_Rewire1_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_Rewire1_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_Rewire1_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_Rewire1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_Rewire1_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_Rewire1_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_Rewire1_Test_vtable {
            destroy: JumpThreadingTest_Rewire1_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_Rewire1_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_Rewire1_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_Rewire1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_Rewire1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 3;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        let j1 = TestCode::Jump(code, 1);
        // B1
        let j2 = TestCode::Jump(code, 2);
        // B2
        TestCode::End(code);
        ApplyForwarding(code, kBlockCount as i32, JumpThreadingTest_Rewire1_Test_TestBody_forward.p() as *mut i32);
        CheckJump(code, j1, 2);
        CheckNop(code, j2);
        CheckAssemblyOrder(code, kBlockCount as i32, JumpThreadingTest_Rewire1_Test_TestBody_assembly.p() as *mut i32);
    }
}

pub static JumpThreadingTest_Rewire1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_Rewire1_Test_test_info_() {
    *JumpThreadingTest_Rewire1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a4cd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Rewire1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    800,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                800,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                800,
            ),
            unique_ptr_a4cd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_Rewire1_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_Rewire1_Test,
                >::internal_new_3b37d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_Rewire1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_Rewire1_Test_TestBody_forward: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

pub static JumpThreadingTest_Rewire1_Test_TestBody_assembly: rt::Global<[i32; 3]> = rt::Global::new([0, 1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire1_deferred_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire1_deferred_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_Rewire1_deferred_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_Rewire1_deferred_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_Rewire1_deferred_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_Rewire1_deferred_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_Rewire1_deferred_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_Rewire1_deferred_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_Rewire1_deferred_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_Rewire1_deferred_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_Rewire1_deferred_Test_vtable {
        destroy: JumpThreadingTest_Rewire1_deferred_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_Rewire1_deferred_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_Rewire1_deferred_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_Rewire1_deferred_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_Rewire1_deferred_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        let j1 = TestCode::Jump(code, 1);
        // B1
        let j2 = TestCode::Jump(code, 2);
        // B2
        TestCode::Defer(code);
        let j3 = TestCode::Jump(code, 3);
        // B3
        TestCode::Return(code, 0, false, false);
        ApplyForwarding(
            code,
            kBlockCount as i32,
            JumpThreadingTest_Rewire1_deferred_Test_TestBody_forward.p() as *mut i32,
        );
        CheckJump(code, j1, 3);
        CheckNop(code, j2);
        CheckNop(code, j3);
        CheckAssemblyOrder(
            code,
            kBlockCount as i32,
            JumpThreadingTest_Rewire1_deferred_Test_TestBody_assembly.p() as *mut i32,
        );
    }
}

pub static JumpThreadingTest_Rewire1_deferred_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_Rewire1_deferred_Test_test_info_() {
    *JumpThreadingTest_Rewire1_deferred_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_c1a1);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Rewire1_deferred".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        820,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    820,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    820,
                ),
                unique_ptr_c1a1::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_Rewire1_deferred_Test>>(
                        TestFactoryImpl::<JumpThreadingTest_Rewire1_deferred_Test>::internal_new_fec80(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JumpThreadingTest_Rewire1_deferred_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_Rewire1_deferred_Test_TestBody_forward: rt::Global<[i32; 4]> =
    rt::Global::new([3, 3, 3, 3]);

pub static JumpThreadingTest_Rewire1_deferred_Test_TestBody_assembly: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire2_deferred_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire2_deferred_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_Rewire2_deferred_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_Rewire2_deferred_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_Rewire2_deferred_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_Rewire2_deferred_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_Rewire2_deferred_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_Rewire2_deferred_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_Rewire2_deferred_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_Rewire2_deferred_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_Rewire2_deferred_Test_vtable {
        destroy: JumpThreadingTest_Rewire2_deferred_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_Rewire2_deferred_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_Rewire2_deferred_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_Rewire2_deferred_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_Rewire2_deferred_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Other(code);
        let j1 = TestCode::Jump(code, 1);
        // B1
        TestCode::Defer(code);
        TestCode::Jump(code, 2);
        // B2
        TestCode::Defer(code);
        let j2 = TestCode::Jump(code, 3);
        // B3
        TestCode::End(code);
        ApplyForwarding(
            code,
            kBlockCount as i32,
            JumpThreadingTest_Rewire2_deferred_Test_TestBody_forward.p() as *mut i32,
        );
        CheckJump(code, j1, 1);
        CheckJump(code, j2, 3);
        CheckAssemblyOrder(
            code,
            kBlockCount as i32,
            JumpThreadingTest_Rewire2_deferred_Test_TestBody_assembly.p() as *mut i32,
        );
    }
}

pub static JumpThreadingTest_Rewire2_deferred_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_Rewire2_deferred_Test_test_info_() {
    *JumpThreadingTest_Rewire2_deferred_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_9dd8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"Rewire2_deferred".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        844,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    844,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    844,
                ),
                unique_ptr_9dd8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_Rewire2_deferred_Test>>(
                        TestFactoryImpl::<JumpThreadingTest_Rewire2_deferred_Test>::internal_new_f0223(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JumpThreadingTest_Rewire2_deferred_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_Rewire2_deferred_Test_TestBody_forward: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 3]);

pub static JumpThreadingTest_Rewire2_deferred_Test_TestBody_assembly: rt::Global<[i32; 4]> =
    rt::Global::new([0, 2, 3, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire_deferred_diamond_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire_deferred_diamond_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_Rewire_deferred_diamond_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_Rewire_deferred_diamond_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_Rewire_deferred_diamond_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_Rewire_deferred_diamond_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_Rewire_deferred_diamond_Test),
    pub Setup:
        unsafe fn(*mut JumpThreadingTest_Rewire_deferred_diamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_Rewire_deferred_diamond_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_Rewire_deferred_diamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_Rewire_deferred_diamond_Test_vtable {
        destroy: JumpThreadingTest_Rewire_deferred_diamond_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_Rewire_deferred_diamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_Rewire_deferred_diamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_Rewire_deferred_diamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_Rewire_deferred_diamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        let b1 = TestCode::Branch(code, 1, 2);
        // B1
        TestCode::Jump(code, 3);
        // B2
        TestCode::Defer(code);
        let j1 = TestCode::Jump(code, 3);
        // B3
        TestCode::Return(code, 0, false, false);
        VerifyForwarding(
            code,
            kBlockCount as i32,
            JumpThreadingTest_Rewire_deferred_diamond_Test_TestBody_forward.p() as *mut i32,
        );
        ApplyForwarding(
            code,
            kBlockCount as i32,
            JumpThreadingTest_Rewire_deferred_diamond_Test_TestBody_forward.p() as *mut i32,
        );
        CheckBranch(code, b1, 3, 3);
        CheckNop(code, j1);
        CheckAssemblyOrder(
            code,
            kBlockCount as i32,
            JumpThreadingTest_Rewire_deferred_diamond_Test_TestBody_assembly.p() as *mut i32,
        );
    }
}

pub static JumpThreadingTest_Rewire_deferred_diamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_Rewire_deferred_diamond_Test_test_info_() {
    *JumpThreadingTest_Rewire_deferred_diamond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c2ff_dc2ff);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Rewire_deferred_diamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    869,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                869,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                869,
            ),
            __Cr_unique_ptr_c2ff_dc2ff::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_Rewire_deferred_diamond_Test>>(
                    TestFactoryImpl::<JumpThreadingTest_Rewire_deferred_diamond_Test>::internal_new_577ff(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_Rewire_deferred_diamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_Rewire_deferred_diamond_Test_TestBody_forward: rt::Global<[i32; 4]> =
    rt::Global::new([0, 3, 3, 3]);

pub static JumpThreadingTest_Rewire_deferred_diamond_Test_TestBody_assembly: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire_diamond_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_Rewire_diamond_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_Rewire_diamond_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_Rewire_diamond_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_Rewire_diamond_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_Rewire_diamond_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_Rewire_diamond_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_Rewire_diamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_Rewire_diamond_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_Rewire_diamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_Rewire_diamond_Test_vtable {
        destroy: JumpThreadingTest_Rewire_diamond_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_Rewire_diamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_Rewire_diamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_Rewire_diamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_Rewire_diamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 5;
        for i in 0..2i32 {
            for j in 0..2i32 {
                rt::local!(code, TestCode);
                TestCode::ctor(
                    code,
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
                    ),
                    kBlockCount,
                );
                let _code = rt::guard(code);
                // B0
                let j1 = TestCode::Jump(code, 1);
                // B1
                let b1 = TestCode::Branch(code, 2, 3);
                // B2
                let j2 = TestCode::Jump(code, 4);
                // B3
                let j3 = TestCode::Jump(code, 4);
                // B5
                TestCode::End(code);
                let mut forward: [i32; 5] = [0, 1, if i != 0 { 4 } else { 2 }, if j != 0 { 4 } else { 3 }, 4];
                ApplyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
                CheckJump(code, j1, 1);
                CheckBranch(code, b1, if i != 0 { 4 } else { 2 }, if j != 0 { 4 } else { 3 });
                if i != 0 {
                    CheckNop(code, j2);
                } else {
                    CheckJump(code, j2, 4);
                }
                if j != 0 {
                    CheckNop(code, j3);
                } else {
                    CheckJump(code, j3, 4);
                }
                let mut assembly: [i32; 5] = [0, 1, 2, 3, 4];
                if i != 0 {
                    for k in 3..5i32 {
                        let p_1 = (&raw mut assembly as *mut i32).offset(k as isize);
                        *p_1 = (*p_1).wrapping_sub(1);
                    }
                }
                if j != 0 {
                    for k in 4..5i32 {
                        let p_2 = (&raw mut assembly as *mut i32).offset(k as isize);
                        *p_2 = (*p_2).wrapping_sub(1);
                    }
                }
                CheckAssemblyOrder(code, kBlockCount as i32, &raw mut assembly as *mut i32);
            }
        }
    }
}

pub static JumpThreadingTest_Rewire_diamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_Rewire_diamond_Test_test_info_() {
    *JumpThreadingTest_Rewire_diamond_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c2a6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Rewire_diamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    893,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                893,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                893,
            ),
            unique_ptr_c2a6::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_Rewire_diamond_Test>>(TestFactoryImpl::<
                        JumpThreadingTest_Rewire_diamond_Test,
                    >::internal_new_3f5de(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_Rewire_diamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireRet_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireRet_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_RewireRet_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_RewireRet_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_RewireRet_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_RewireRet_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_RewireRet_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_RewireRet_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_RewireRet_Test_VTABLE: rt::Const<(rt::VTable<JumpThreadingTest_RewireRet_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTest_RewireRet_Test_vtable {
            destroy: JumpThreadingTest_RewireRet_Test::dtor,
            delete: |p0| unsafe {
                JumpThreadingTest_RewireRet_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: JumpThreadingTest_RewireRet_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl JumpThreadingTest_RewireRet_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_RewireRet_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Branch(code, 1, 2);
        // B1
        let j1 = TestCode::Return(code, 0, false, false);
        // B2
        let j2 = TestCode::Return(code, 0, false, false);
        // B3
        TestCode::End(code);
        let mut forward: [i32; 4] = [0, 1, 1, 3];
        VerifyForwarding(code, 4, &raw mut forward as *mut i32);
        ApplyForwarding(code, 4, &raw mut forward as *mut i32);
        CheckRet(code, j1);
        CheckNop(code, j2);
    }
}

pub static JumpThreadingTest_RewireRet_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_RewireRet_Test_test_info_() {
    *JumpThreadingTest_RewireRet_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_889a_2889a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RewireRet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    936,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                936,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                936,
            ),
            __Cr_unique_ptr_889a_2889a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_RewireRet_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_RewireRet_Test,
                >::internal_new_913f2(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_RewireRet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireRet1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireRet1_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_RewireRet1_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_RewireRet1_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_RewireRet1_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_RewireRet1_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_RewireRet1_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_RewireRet1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_RewireRet1_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_RewireRet1_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_RewireRet1_Test_vtable {
        destroy: JumpThreadingTest_RewireRet1_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_RewireRet1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_RewireRet1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_RewireRet1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_RewireRet1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Branch(code, 1, 2);
        // B1
        let j1 = TestCode::Return(code, 0, false, false);
        // B2
        let j2 = TestCode::Return(code, 0, true, true);
        // B3
        TestCode::End(code);
        let mut forward: [i32; 4] = [0, 1, 2, 3];
        VerifyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        ApplyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        CheckRet(code, j1);
        CheckRet(code, j2);
    }
}

pub static JumpThreadingTest_RewireRet1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_RewireRet1_Test_test_info_() {
    *JumpThreadingTest_RewireRet1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d18);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RewireRet1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    957,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                957,
            ),
            unique_ptr_4d18::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_RewireRet1_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_RewireRet1_Test,
                >::internal_new_00286(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_RewireRet1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireRet2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireRet2_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_RewireRet2_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_RewireRet2_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_RewireRet2_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_RewireRet2_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_RewireRet2_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_RewireRet2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_RewireRet2_Test_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTest_RewireRet2_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_RewireRet2_Test_vtable {
        destroy: JumpThreadingTest_RewireRet2_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_RewireRet2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_RewireRet2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_RewireRet2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_RewireRet2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Branch(code, 1, 2);
        // B1
        let j1 = TestCode::Return(code, 0, true, true);
        // B2
        let j2 = TestCode::Return(code, 0, true, true);
        // B3
        TestCode::End(code);
        let mut forward: [i32; 4] = [0, 1, 1, 3];
        VerifyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        ApplyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        CheckRet(code, j1);
        CheckNop(code, j2);
    }
}

pub static JumpThreadingTest_RewireRet2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_RewireRet2_Test_test_info_() {
    *JumpThreadingTest_RewireRet2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ff34);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RewireRet2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    978,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                978,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                978,
            ),
            unique_ptr_ff34::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_RewireRet2_Test>>(TestFactoryImpl::<
                    JumpThreadingTest_RewireRet2_Test,
                >::internal_new_79faf(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_RewireRet2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_DifferentSizeRet_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_DifferentSizeRet_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_DifferentSizeRet_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_DifferentSizeRet_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_DifferentSizeRet_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_DifferentSizeRet_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_DifferentSizeRet_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_DifferentSizeRet_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_DifferentSizeRet_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_DifferentSizeRet_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_DifferentSizeRet_Test_vtable {
        destroy: JumpThreadingTest_DifferentSizeRet_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_DifferentSizeRet_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_DifferentSizeRet_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_DifferentSizeRet_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_DifferentSizeRet_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Branch(code, 1, 2);
        // B1
        let j1 = TestCode::Return(code, 0, false, false);
        // B2
        let j2 = TestCode::Return(code, 1, false, false);
        // B3
        TestCode::End(code);
        let mut forward: [i32; 4] = [0, 1, 2, 3];
        VerifyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        ApplyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        CheckRet(code, j1);
        CheckRet(code, j2);
    }
}

pub static JumpThreadingTest_DifferentSizeRet_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_DifferentSizeRet_Test_test_info_() {
    *JumpThreadingTest_DifferentSizeRet_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_5c12);
            <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"DifferentSizeRet".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        999,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    999,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    999,
                ),
                unique_ptr_5c12::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_DifferentSizeRet_Test>>(
                        TestFactoryImpl::<JumpThreadingTest_DifferentSizeRet_Test>::internal_new_629f0(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl JumpThreadingTest_DifferentSizeRet_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireGapJump1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireGapJump1_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_RewireGapJump1_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_RewireGapJump1_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_RewireGapJump1_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_RewireGapJump1_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_RewireGapJump1_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_RewireGapJump1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_RewireGapJump1_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_RewireGapJump1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_RewireGapJump1_Test_vtable {
        destroy: JumpThreadingTest_RewireGapJump1_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_RewireGapJump1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_RewireGapJump1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_RewireGapJump1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_RewireGapJump1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 4;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        let j1 = TestCode::JumpWithGapMove(code, 3, 10);
        // B1
        let j2 = TestCode::JumpWithGapMove(code, 3, 10);
        // B2
        let j3 = TestCode::JumpWithGapMove(code, 3, 10);
        // B3
        TestCode::End(code);
        let mut forward: [i32; 4] = [0, 0, 0, 3];
        VerifyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        ApplyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        CheckJump(code, j1, 3);
        CheckNop(code, j2);
        CheckNop(code, j3);
        CheckAssemblyOrder(
            code,
            kBlockCount as i32,
            JumpThreadingTest_RewireGapJump1_Test_TestBody_assembly.p() as *mut i32,
        );
    }
}

pub static JumpThreadingTest_RewireGapJump1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_RewireGapJump1_Test_test_info_() {
    *JumpThreadingTest_RewireGapJump1_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6c35);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RewireGapJump1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1020,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                1020,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                1020,
            ),
            unique_ptr_6c35::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_RewireGapJump1_Test>>(TestFactoryImpl::<
                        JumpThreadingTest_RewireGapJump1_Test,
                    >::internal_new_94a9d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_RewireGapJump1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_RewireGapJump1_Test_TestBody_assembly: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 1, 1]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireGapJump2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_RewireGapJump2_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_RewireGapJump2_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_RewireGapJump2_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_RewireGapJump2_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_RewireGapJump2_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_RewireGapJump2_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_RewireGapJump2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_RewireGapJump2_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_RewireGapJump2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_RewireGapJump2_Test_vtable {
        destroy: JumpThreadingTest_RewireGapJump2_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_RewireGapJump2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_RewireGapJump2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_RewireGapJump2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_RewireGapJump2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 6;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        let j1 = TestCode::JumpWithGapMove(code, 4, 10);
        // B1
        let j2 = TestCode::JumpWithGapMove(code, 4, 10);
        // B2
        TestCode::Other(code);
        let j3 = TestCode::Jump(code, 3);
        // B3
        let j4 = TestCode::Jump(code, 1);
        // B4
        let j5 = TestCode::Jump(code, 5);
        // B5
        TestCode::End(code);
        let mut forward: [i32; 6] = [0, 0, 2, 0, 5, 5];
        VerifyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        ApplyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        CheckJump(code, j1, 5);
        CheckNop(code, j2);
        CheckJump(code, j3, 0);
        CheckNop(code, j4);
        CheckNop(code, j5);
        CheckAssemblyOrder(
            code,
            kBlockCount as i32,
            JumpThreadingTest_RewireGapJump2_Test_TestBody_assembly.p() as *mut i32,
        );
    }
}

pub static JumpThreadingTest_RewireGapJump2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_RewireGapJump2_Test_test_info_() {
    *JumpThreadingTest_RewireGapJump2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2e16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RewireGapJump2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1044,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                1044,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                1044,
            ),
            unique_ptr_2e16::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_RewireGapJump2_Test>>(TestFactoryImpl::<
                        JumpThreadingTest_RewireGapJump2_Test,
                    >::internal_new_17c84(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_RewireGapJump2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_RewireGapJump2_Test_TestBody_assembly: rt::Global<[i32; 6]> =
    rt::Global::new([0, 1, 1, 2, 2, 2]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_PropagateSwitchTarget_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTest_PropagateSwitchTarget_Test_vtable {
    pub destroy: unsafe fn(*mut JumpThreadingTest_PropagateSwitchTarget_Test),
    pub delete: unsafe fn(*mut JumpThreadingTest_PropagateSwitchTarget_Test),
    pub SetUp: unsafe fn(*mut JumpThreadingTest_PropagateSwitchTarget_Test),
    pub TearDown: unsafe fn(*mut JumpThreadingTest_PropagateSwitchTarget_Test),
    pub TestBody: unsafe fn(*mut JumpThreadingTest_PropagateSwitchTarget_Test),
    pub Setup: unsafe fn(*mut JumpThreadingTest_PropagateSwitchTarget_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static JumpThreadingTest_PropagateSwitchTarget_Test_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTest_PropagateSwitchTarget_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTest_PropagateSwitchTarget_Test_vtable {
        destroy: JumpThreadingTest_PropagateSwitchTarget_Test::dtor,
        delete: |p0| unsafe {
            JumpThreadingTest_PropagateSwitchTarget_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: JumpThreadingTest_PropagateSwitchTarget_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl JumpThreadingTest_PropagateSwitchTarget_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const JumpThreadingTest_PropagateSwitchTarget_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kBlockCount: usize = 6;
        rt::local!(code, TestCode);
        TestCode::ctor(
            code,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kBlockCount,
        );
        let _code = rt::guard(code);
        // B0
        TestCode::Switch_1_2_3_4(code);
        // B1
        let b1 = TestCode::Case(code);
        let j1 = TestCode::Jump(code, 5);
        // B2
        let b2 = TestCode::Case(code);
        let j2 = TestCode::Jump(code, 5);
        // B3
        let b3 = TestCode::Case(code);
        let j3 = TestCode::Jump(code, 5);
        // B4
        let b4 = TestCode::Case(code);
        let j4 = TestCode::Jump(code, 5);
        // B5
        let b5 = TestCode::End(code);
        // All cases should forward to the end B5 block and be turned into nops.

        let mut forward: [i32; 6] = [0, 5, 5, 5, 5, 5];
        VerifyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        ApplyForwarding(code, kBlockCount as i32, &raw mut forward as *mut i32);
        CheckNop(code, j1);
        CheckNop(code, j2);
        CheckNop(code, j3);
        CheckNop(code, j4);
        CheckAssemblyOrder(
            code,
            kBlockCount as i32,
            JumpThreadingTest_PropagateSwitchTarget_Test_TestBody_assembly.p() as *mut i32,
        );
        // If jump-threading elides a block, it should propagate the switch target
        // property.
        CheckBlockSwitchTarget(code, b1, false);
        CheckBlockSwitchTarget(code, b2, false);
        CheckBlockSwitchTarget(code, b3, false);
        CheckBlockSwitchTarget(code, b4, false);
        CheckBlockSwitchTarget(code, b5, true);
    }
}

pub static JumpThreadingTest_PropagateSwitchTarget_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_JumpThreadingTest_PropagateSwitchTarget_Test_test_info_() {
    *JumpThreadingTest_PropagateSwitchTarget_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f46);
        <basic_string<i8>>::ctor_0(t_1.p(), c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"PropagateSwitchTarget".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    1075,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                1075,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                1075,
            ),
            unique_ptr_6f46::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<JumpThreadingTest_PropagateSwitchTarget_Test>>(
                    TestFactoryImpl::<JumpThreadingTest_PropagateSwitchTarget_Test>::internal_new_c2215(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTest_PropagateSwitchTarget_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

pub static JumpThreadingTest_PropagateSwitchTarget_Test_TestBody_assembly: rt::Global<[i32; 6]> =
    rt::Global::new([0, 1, 1, 1, 1, 1]);
