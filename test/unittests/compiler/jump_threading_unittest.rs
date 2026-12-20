// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/jump-threading-unittest.cc

use crate::lib::memory::{
    UniquePtrJumpThreadingTestDifferentSizeRetTest, UniquePtrJumpThreadingTestFwDiamonds2Test,
    UniquePtrJumpThreadingTestFwDiamondsTest, UniquePtrJumpThreadingTestFwDoubleDiamondsTest,
    UniquePtrJumpThreadingTestFwEmpty1Test, UniquePtrJumpThreadingTestFwEmptyNTest,
    UniquePtrJumpThreadingTestFwLoop1Test, UniquePtrJumpThreadingTestFwLoop1bTest,
    UniquePtrJumpThreadingTestFwLoop2Test, UniquePtrJumpThreadingTestFwLoop2_1aTest,
    UniquePtrJumpThreadingTestFwLoop2_1bTest, UniquePtrJumpThreadingTestFwLoop2_1cTest,
    UniquePtrJumpThreadingTestFwLoop2_1dTest, UniquePtrJumpThreadingTestFwLoop2bTest,
    UniquePtrJumpThreadingTestFwLoop3Test, UniquePtrJumpThreadingTestFwLoop3_1aTest,
    UniquePtrJumpThreadingTestFwLoop3bTest, UniquePtrJumpThreadingTestFwLoop4aTest,
    UniquePtrJumpThreadingTestFwLoop4bTest, UniquePtrJumpThreadingTestFwMoves1Test,
    UniquePtrJumpThreadingTestFwMoves2Test, UniquePtrJumpThreadingTestFwMoves2bTest,
    UniquePtrJumpThreadingTestFwMoves3aTest, UniquePtrJumpThreadingTestFwMoves3bTest,
    UniquePtrJumpThreadingTestFwNone1Test, UniquePtrJumpThreadingTestFwNone2aTest,
    UniquePtrJumpThreadingTestFwNone2bTest, UniquePtrJumpThreadingTestFwOther2Test,
    UniquePtrJumpThreadingTestFwPermutedChainTest, UniquePtrJumpThreadingTestFwPermutedDiamondTest,
    UniquePtrJumpThreadingTestPropagateSwitchTargetTest, UniquePtrJumpThreadingTestRewire1DeferredTest,
    UniquePtrJumpThreadingTestRewire1Test, UniquePtrJumpThreadingTestRewire2DeferredTest,
    UniquePtrJumpThreadingTestRewireDeferredDiamondTest, UniquePtrJumpThreadingTestRewireDiamondTest,
    UniquePtrJumpThreadingTestRewireGapJump1Test, UniquePtrJumpThreadingTestRewireGapJump2Test,
    UniquePtrJumpThreadingTestRewireRet1Test, UniquePtrJumpThreadingTestRewireRet2Test,
    UniquePtrJumpThreadingTestRewireRetTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::bit_field::{FlagsConditionField, FlagsModeField};
use crate::src::base::logging::{check, check_eq, check_eq_4, check_not_null, check_null, cmp_eq_impl_i32, v8_fatal};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, GapPosition, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, LocationKind, ParallelMove, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition, FlagsMode};
use crate::src::compiler::backend::jump_threading::JumpThreading;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{InstructionBlocks, Instructions, ZoneVector};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_arch_opcode;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCode {
    pub main_isolate: *mut Isolate,
    pub main_zone: *mut Zone,
    pub blocks: InstructionBlocks,
    pub sequence: InstructionSequence,
    pub rpo_number: RpoNumber,
    pub current: *mut InstructionBlock,
}

impl TestCode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionSequence::destroy(&raw mut (*this).sequence); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone, block_count: usize) {
        (*this).main_isolate = isolate;
        (*this).main_zone = zone;
        (*this).blocks = InstructionBlocks::new(Self::main_zone(this));
        InstructionSequence::construct(
            &raw mut (*this).sequence,
            Self::main_isolate(this),
            Self::main_zone(this),
            &raw mut (*this).blocks,
        );
        (*this).rpo_number = RpoNumber::from_int(0);
        (*this).current = std::ptr::null_mut::<InstructionBlock>();
        InstructionSequence::increase_rpo_for_testing(&raw mut (*this).sequence, block_count);
    }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).main_zone }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).main_isolate }

    #[inline]
    pub unsafe fn jump(this: *mut Self, target: i32) -> i32 {
        Self::start(this, false, false);
        let mut ops: [InstructionOperand; 1] = [Self::use_rpo(this, target)];
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make_with_output_count(
                Self::main_zone(this),
                ArchOpcode::ArchJmp as u32,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                1,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let pos =
            Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)).wrapping_sub(1) as i32;
        Self::end(this);
        pos
    }

    #[inline]
    pub unsafe fn branch(this: *mut Self, ttarget: i32, ftarget: i32) -> i32 {
        Self::start(this, false, false);
        let mut ops: [InstructionOperand; 2] = [Self::use_rpo(this, ttarget), Self::use_rpo(this, ftarget)];
        let code: u32 =
            119 | FlagsModeField::encode(FlagsMode::Flags_branch) | FlagsConditionField::encode(FlagsCondition::Equal);
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make_with_output_count(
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
        let pos =
            Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)).wrapping_sub(1) as i32;
        Self::end(this);
        pos
    }

    #[inline]
    pub unsafe fn return_(this: *mut Self, size: i32, defer: bool, deconstruct_frame: bool) -> i32 {
        Self::start(this, defer, deconstruct_frame);
        let mut ops: [InstructionOperand; 1] = [Self::immediate(this, size)];
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make_with_output_count(
                Self::main_zone(this),
                ArchOpcode::ArchRet as u32,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                1,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let pos =
            Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)).wrapping_sub(1) as i32;
        Self::end(this);
        pos
    }

    #[inline]
    pub unsafe fn nop(this: *mut Self) {
        Self::start(this, false, false);
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make(Self::main_zone(this), ArchOpcode::ArchNop as u32),
        );
    }

    #[inline]
    pub unsafe fn switch(this: *mut Self) -> i32 {
        Self::start(this, false, false);
        let size: i32 = 4;
        let mut ops: [InstructionOperand; 4] =
            [Self::immediate(this, 1), Self::immediate(this, 2), Self::immediate(this, 3), Self::immediate(this, 4)];
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make_with_output_count(
                Self::main_zone(this),
                ArchOpcode::ArchTableSwitch as u32,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                size as usize,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let pos =
            Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)).wrapping_sub(1) as i32;
        Self::end(this);
        pos
    }

    #[inline]
    pub unsafe fn case(this: *mut Self) -> RpoNumber {
        check_null!((*this).current, c"(current_) == nullptr");
        Self::start(this, false, false);
        check_not_null!((*this).current, c"(current_) != nullptr");
        InstructionBlock::set_table_switch_target((*this).current, true);
        (*this).rpo_number
    }

    #[inline]
    pub unsafe fn redundant_moves(this: *mut Self) {
        Self::start(this, false, false);
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make(Self::main_zone(this), ArchOpcode::ArchNop as u32),
        );
        let index =
            (Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)) as i32).wrapping_sub(1);
        Self::add_gap_move(
            this,
            index,
            &AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 13).base.base,
            &AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 13).base.base,
        );
    }

    #[inline]
    pub unsafe fn non_redundant_moves(this: *mut Self) {
        Self::start(this, false, false);
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make(Self::main_zone(this), ArchOpcode::ArchNop as u32),
        );
        let index =
            (Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)) as i32).wrapping_sub(1);
        Self::add_gap_move(
            this,
            index,
            &ConstantOperand::new(11).base,
            &AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 11).base.base,
        );
    }

    #[inline]
    pub unsafe fn jump_with_gap_move(this: *mut Self, target: i32, id: i32) -> i32 {
        Self::start(this, false, false);
        let mut ops: [InstructionOperand; 1] = [Self::use_rpo(this, target)];
        InstructionSequence::add_instruction(
            &raw mut (*this).sequence,
            Instruction::make_with_output_count(
                Self::main_zone(this),
                ArchOpcode::ArchJmp as u32,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
                1,
                &raw mut ops as *mut InstructionOperand,
                0,
                std::ptr::null_mut::<InstructionOperand>(),
            ),
        );
        let index =
            (Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)) as i32).wrapping_sub(1);
        let from = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, id).base.base;
        let to =
            AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, id.wrapping_add(1)).base.base;
        Self::add_gap_move(this, index, &raw const from, &raw const to);
        Self::end(this);
        index
    }

    #[inline]
    pub unsafe fn other(this: *mut Self) {
        Self::start(this, false, false);
        InstructionSequence::add_instruction(&raw mut (*this).sequence, Instruction::make(Self::main_zone(this), 155));
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> RpoNumber {
        Self::start(this, false, false);
        let end = Instructions::size(InstructionSequence::instructions(&raw const (*this).sequence)) as i32;
        if InstructionBlock::code_start((*this).current) == end {
            // Empty block.  Insert a nop.
            InstructionSequence::add_instruction(
                &raw mut (*this).sequence,
                Instruction::make(Self::main_zone(this), ArchOpcode::ArchNop as u32),
            );
        }
        InstructionSequence::end_block(&raw mut (*this).sequence, InstructionBlock::rpo_number((*this).current));
        (*this).current = std::ptr::null_mut::<InstructionBlock>();
        let rpo_number = (*this).rpo_number;
        (*this).rpo_number = RpoNumber::from_int((*this).rpo_number.to_int().wrapping_add(1));
        rpo_number
    }

    #[inline]
    pub unsafe fn use_rpo(this: *mut Self, num: i32) -> InstructionOperand {
        InstructionSequence::add_immediate(
            &raw mut (*this).sequence,
            &Constant::from_rpo_number(RpoNumber::from_int(num)),
        )
        .base
    }

    #[inline]
    pub unsafe fn immediate(this: *mut Self, num: i32) -> InstructionOperand {
        let mut t = rt::room!(Constant);
        Constant::construct(&raw mut t, num);
        InstructionSequence::add_immediate(&raw mut (*this).sequence, &raw mut t).base
    }

    #[inline]
    pub unsafe fn start(this: *mut Self, deferred: bool, deconstruct_frame: bool) {
        if (*this).current.is_null() {
            (*this).current = Zone::make_instruction_block(
                Self::main_zone(this),
                Self::main_zone(this),
                (*this).rpo_number,
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                deferred,
                false,
            );
            if deconstruct_frame {
                InstructionBlock::mark_must_deconstruct_frame((*this).current);
            }
            InstructionBlocks::push_back_copy(&raw mut (*this).blocks, &raw const (*this).current);
            InstructionSequence::start_block(&raw mut (*this).sequence, (*this).rpo_number);
        }
    }

    #[inline]
    pub unsafe fn defer(this: *mut Self) {
        check_null!((*this).current, c"(current_) == nullptr");
        Self::start(this, true, false);
    }

    #[inline]
    pub unsafe fn add_gap_move(
        this: *mut Self,
        index: i32,
        from: *const InstructionOperand,
        to: *const InstructionOperand,
    ) {
        ParallelMove::add_move(
            Instruction::get_or_create_parallel_move(
                InstructionSequence::instruction_at(&raw const (*this).sequence, index),
                GapPosition::START,
                Self::main_zone(this),
            ),
            from,
            to,
        );
    }
}

impl rt::Destroy for TestCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCode) { TestCode::destroy(this) }
}

pub unsafe fn verify_forwarding(code: *mut TestCode, count: i32, expected: *mut i32) {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(local_zone = Zone::construct(allocator, c"VerifyForwarding".as_ptr()));
    let mut result = ZoneVector::<RpoNumber>::new(local_zone);
    JumpThreading::compute_forwarding(local_zone, &raw mut result, &raw mut (*code).sequence);
    check!(
        count == ZoneVector::<RpoNumber>::size(&raw const result) as i32,
        c"count == static_cast<int>(result.size())"
    );
    for i in 0..count {
        check_eq!(
            *expected.offset(i as isize),
            (*ZoneVector::<RpoNumber>::index_mut(&raw mut result, i as usize)).to_int(),
            c"expected[i] == result[i].ToInt()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwEmpty1Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwEmpty1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 3;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::end(code);
        verify_forwarding(code, block_count as i32, TEST_BODY_EXPECTED.p() as *mut i32);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwEmpty1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                183,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                183,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                183,
            ),
            UniquePtrJumpThreadingTestFwEmpty1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwEmpty1Test>,
                    UniquePtrJumpThreadingTestFwEmpty1Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwEmpty1Test>::new_jump_threading_test_fw_empty1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

impl JumpThreadingTestFwEmpty1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_EMPTY1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwEmpty1TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwEmpty1Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwEmpty1Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwEmpty1Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwEmpty1Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwEmpty1Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwEmpty1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_EMPTY1_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwEmpty1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwEmpty1TestVtable {
            destroy: JumpThreadingTestFwEmpty1Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwEmpty1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwEmpty1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwEmptyNTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwEmptyNTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 3;
        for i in 0..9i32 {
            rt::object!(
                code = TestCode::construct(
                    TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                    TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                    block_count
                )
            );
            // B0
            TestCode::jump(code, 1);
            // B1
            for _ in 0..i {
                TestCode::nop(code);
            }
            TestCode::jump(code, 2);
            // B2
            TestCode::end(code);
            verify_forwarding(
                code,
                block_count as i32,
                JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
            );
        }
    }
}

pub static JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_empty_n_test_test_info() {
    *JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwEmptyN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                198,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                198,
            ),
            UniquePtrJumpThreadingTestFwEmptyNTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwEmptyNTest>,
                    UniquePtrJumpThreadingTestFwEmptyNTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwEmptyNTest>::new_jump_threading_test_fw_empty_n_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

impl JumpThreadingTestFwEmptyNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_EMPTY_N_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwEmptyNTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwEmptyNTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwEmptyNTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwEmptyNTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwEmptyNTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwEmptyNTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwEmptyNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_EMPTY_N_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwEmptyNTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwEmptyNTestVtable {
            destroy: JumpThreadingTestFwEmptyNTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwEmptyNTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwEmptyNTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwNone1Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwNone1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 1;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_none1_test_test_info() {
    *JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwNone1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                216,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                216,
            ),
            UniquePtrJumpThreadingTestFwNone1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwNone1Test>,
                    UniquePtrJumpThreadingTestFwNone1Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwNone1Test>::new_jump_threading_test_fw_none1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 1]> = rt::Global::zeroed();

impl JumpThreadingTestFwNone1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_NONE1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwNone1TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwNone1Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwNone1Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwNone1Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwNone1Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwNone1Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwNone1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_NONE1_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwNone1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwNone1TestVtable {
            destroy: JumpThreadingTestFwNone1Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwNone1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwNone1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves1Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwMoves1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 1;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::redundant_moves(code);
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves1_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwMoves1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                227,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                227,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                227,
            ),
            UniquePtrJumpThreadingTestFwMoves1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwMoves1Test>,
                    UniquePtrJumpThreadingTestFwMoves1Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwMoves1Test>::new_jump_threading_test_fw_moves1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 1]> = rt::Global::zeroed();

impl JumpThreadingTestFwMoves1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_MOVES1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves1TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwMoves1Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwMoves1Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwMoves1Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwMoves1Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwMoves1Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwMoves1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_MOVES1_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwMoves1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwMoves1TestVtable {
            destroy: JumpThreadingTestFwMoves1Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwMoves1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwMoves1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves2Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwMoves2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::redundant_moves(code);
        TestCode::jump(code, 1);
        // B1
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves2_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwMoves2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                239,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                239,
            ),
            UniquePtrJumpThreadingTestFwMoves2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwMoves2Test>,
                    UniquePtrJumpThreadingTestFwMoves2Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwMoves2Test>::new_jump_threading_test_fw_moves2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwMoves2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_MOVES2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves2TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwMoves2Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwMoves2Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwMoves2Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwMoves2Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwMoves2Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwMoves2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_MOVES2_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwMoves2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwMoves2TestVtable {
            destroy: JumpThreadingTestFwMoves2Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwMoves2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwMoves2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves2bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwMoves2bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::non_redundant_moves(code);
        TestCode::jump(code, 1);
        // B1
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves2b_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwMoves2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                253,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                253,
            ),
            UniquePtrJumpThreadingTestFwMoves2bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwMoves2bTest>,
                    UniquePtrJumpThreadingTestFwMoves2bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwMoves2bTest>::new_jump_threading_test_fw_moves2b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

impl JumpThreadingTestFwMoves2bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_MOVES2B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves2bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwMoves2bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwMoves2bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwMoves2bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwMoves2bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwMoves2bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwMoves2bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_MOVES2B_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwMoves2bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwMoves2bTestVtable {
            destroy: JumpThreadingTestFwMoves2bTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwMoves2bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwMoves2bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves3aTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwMoves3aTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump_with_gap_move(code, 3, 10);
        // B1 (merge B1 into B0, because they have the same gap moves.)
        TestCode::jump_with_gap_move(code, 3, 10);
        // B2 (can not merge B2 into B0, because they have different gap moves.)
        TestCode::jump_with_gap_move(code, 3, 11);
        // B3
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves3a_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwMoves3a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                267,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                267,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                267,
            ),
            UniquePtrJumpThreadingTestFwMoves3aTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwMoves3aTest>,
                    UniquePtrJumpThreadingTestFwMoves3aTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwMoves3aTest>::new_jump_threading_test_fw_moves3a_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 4]> = rt::Global::new([0, 0, 2, 3]);

impl JumpThreadingTestFwMoves3aTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_MOVES3A_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves3aTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwMoves3aTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwMoves3aTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwMoves3aTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwMoves3aTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwMoves3aTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwMoves3aTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_MOVES3A_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwMoves3aTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwMoves3aTestVtable {
            destroy: JumpThreadingTestFwMoves3aTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwMoves3aTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwMoves3aTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves3bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwMoves3bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 7;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump_with_gap_move(code, 6, 10);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 3);
        // B3
        TestCode::jump_with_gap_move(code, 6, 10);
        // B4
        TestCode::jump(code, 3);
        // B5
        TestCode::jump(code, 2);
        // B6
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves3b_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwMoves3b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                284,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                284,
            ),
            UniquePtrJumpThreadingTestFwMoves3bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwMoves3bTest>,
                    UniquePtrJumpThreadingTestFwMoves3bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwMoves3bTest>::new_jump_threading_test_fw_moves3b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 7]> =
    rt::Global::new([0, 0, 0, 0, 0, 0, 6]);

impl JumpThreadingTestFwMoves3bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_MOVES3B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwMoves3bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwMoves3bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwMoves3bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwMoves3bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwMoves3bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwMoves3bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwMoves3bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_MOVES3B_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwMoves3bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwMoves3bTestVtable {
            destroy: JumpThreadingTestFwMoves3bTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwMoves3bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwMoves3bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwOther2Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwOther2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::other(code);
        TestCode::jump(code, 1);
        // B1
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_other2_test_test_info() {
    *JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwOther2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                307,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                307,
            ),
            UniquePtrJumpThreadingTestFwOther2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwOther2Test>,
                    UniquePtrJumpThreadingTestFwOther2Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwOther2Test>::new_jump_threading_test_fw_other2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

impl JumpThreadingTestFwOther2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_OTHER2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwOther2TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwOther2Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwOther2Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwOther2Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwOther2Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwOther2Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwOther2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_OTHER2_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwOther2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwOther2TestVtable {
            destroy: JumpThreadingTestFwOther2Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwOther2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwOther2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwNone2aTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwNone2aTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_none2a_test_test_info() {
    *JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwNone2a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                321,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                321,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                321,
            ),
            UniquePtrJumpThreadingTestFwNone2aTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwNone2aTest>,
                    UniquePtrJumpThreadingTestFwNone2aTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwNone2aTest>::new_jump_threading_test_fw_none2a_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwNone2aTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_NONE2A_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwNone2aTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwNone2aTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwNone2aTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwNone2aTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwNone2aTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwNone2aTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwNone2aTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_NONE2A_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwNone2aTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwNone2aTestVtable {
            destroy: JumpThreadingTestFwNone2aTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwNone2aTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwNone2aTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwNone2bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwNone2bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::end(code);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_none2b_test_test_info() {
    *JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwNone2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                334,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                334,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                334,
            ),
            UniquePtrJumpThreadingTestFwNone2bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwNone2bTest>,
                    UniquePtrJumpThreadingTestFwNone2bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwNone2bTest>::new_jump_threading_test_fw_none2b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwNone2bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_NONE2B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwNone2bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwNone2bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwNone2bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwNone2bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwNone2bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwNone2bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwNone2bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_NONE2B_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwNone2bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwNone2bTestVtable {
            destroy: JumpThreadingTestFwNone2bTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwNone2bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwNone2bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop1Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 1;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 0);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop1_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                347,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                347,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                347,
            ),
            UniquePtrJumpThreadingTestFwLoop1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop1Test>,
                    UniquePtrJumpThreadingTestFwLoop1Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop1Test>::new_jump_threading_test_fw_loop1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 1]> = rt::Global::zeroed();

impl JumpThreadingTestFwLoop1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop1TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop1Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop1Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop1Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop1Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop1Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP1_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop1TestVtable {
            destroy: JumpThreadingTestFwLoop1Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 0);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                358,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                358,
            ),
            UniquePtrJumpThreadingTestFwLoop2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop2Test>,
                    UniquePtrJumpThreadingTestFwLoop2Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2Test>::new_jump_threading_test_fw_loop2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::zeroed();

impl JumpThreadingTestFwLoop2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop2Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop2Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop2Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop2Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop2Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP2_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop2TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop2TestVtable {
            destroy: JumpThreadingTestFwLoop2Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop2Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop2Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop3Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop3Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 3;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 0);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop3_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop3".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                371,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrJumpThreadingTestFwLoop3Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop3Test>,
                    UniquePtrJumpThreadingTestFwLoop3Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop3Test>::new_jump_threading_test_fw_loop3_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::zeroed();

impl JumpThreadingTestFwLoop3Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP3_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop3TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop3Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop3Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop3Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop3Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop3Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop3Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP3_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop3TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop3TestVtable {
            destroy: JumpThreadingTestFwLoop3Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop3Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop3Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop1bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop1bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 1);
        verify_forwarding(code, 2, JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_BODY_EXPECTED.p() as *mut i32);
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop1b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop1b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                386,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                386,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                386,
            ),
            UniquePtrJumpThreadingTestFwLoop1bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop1bTest>,
                    UniquePtrJumpThreadingTestFwLoop1bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop1bTest>::new_jump_threading_test_fw_loop1b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwLoop1bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP1B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop1bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop1bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop1bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop1bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop1bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop1bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop1bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP1B_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop1bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop1bTestVtable {
            destroy: JumpThreadingTestFwLoop1bTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop1bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop1bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop2bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 3;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 1);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop2b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                399,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                399,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                399,
            ),
            UniquePtrJumpThreadingTestFwLoop2bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop2bTest>,
                    UniquePtrJumpThreadingTestFwLoop2bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2bTest>::new_jump_threading_test_fw_loop2b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::new([1, 1, 1]);

impl JumpThreadingTestFwLoop2bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP2B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop2bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop2bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop2bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop2bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop2bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop2bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP2B_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop2bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop2bTestVtable {
            destroy: JumpThreadingTestFwLoop2bTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop2bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop2bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop3bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop3bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 3);
        // B3
        TestCode::jump(code, 1);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop3b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop3b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                414,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                414,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                414,
            ),
            UniquePtrJumpThreadingTestFwLoop3bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop3bTest>,
                    UniquePtrJumpThreadingTestFwLoop3bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop3bTest>::new_jump_threading_test_fw_loop3b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 4]> = rt::Global::new([1, 1, 1, 1]);

impl JumpThreadingTestFwLoop3bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP3B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop3bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop3bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop3bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop3bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop3bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop3bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop3bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP3B_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop3bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop3bTestVtable {
            destroy: JumpThreadingTestFwLoop3bTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop3bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop3bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1aTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop2_1aTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 5;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 3);
        // B3
        TestCode::jump(code, 1);
        // B4
        TestCode::jump(code, 2);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1a_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop2_1a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                431,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                431,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                431,
            ),
            UniquePtrJumpThreadingTestFwLoop2_1aTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop2_1aTest>,
                    UniquePtrJumpThreadingTestFwLoop2_1aTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1aTest>::new_jump_threading_test_fw_loop2_1a_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([1, 1, 1, 1, 1]);

impl JumpThreadingTestFwLoop2_1aTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1aTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop2_1aTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop2_1aTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop2_1aTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop2_1aTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop2_1aTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop2_1aTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestFwLoop2_1aTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwLoop2_1aTestVtable {
        destroy: JumpThreadingTestFwLoop2_1aTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwLoop2_1aTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwLoop2_1aTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop2_1bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 5;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 4);
        // B3
        TestCode::jump(code, 1);
        // B4
        TestCode::jump(code, 2);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop2_1b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                450,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrJumpThreadingTestFwLoop2_1bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop2_1bTest>,
                    UniquePtrJumpThreadingTestFwLoop2_1bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1bTest>::new_jump_threading_test_fw_loop2_1b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([2, 2, 2, 2, 2]);

impl JumpThreadingTestFwLoop2_1bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop2_1bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop2_1bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop2_1bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop2_1bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop2_1bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop2_1bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestFwLoop2_1bTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwLoop2_1bTestVtable {
        destroy: JumpThreadingTestFwLoop2_1bTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwLoop2_1bTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwLoop2_1bTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1cTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop2_1cTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 5;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 4);
        // B3
        TestCode::jump(code, 2);
        // B4
        TestCode::jump(code, 1);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1c_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop2_1c".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                469,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                469,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                469,
            ),
            UniquePtrJumpThreadingTestFwLoop2_1cTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop2_1cTest>,
                    UniquePtrJumpThreadingTestFwLoop2_1cTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1cTest>::new_jump_threading_test_fw_loop2_1c_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([1, 1, 1, 1, 1]);

impl JumpThreadingTestFwLoop2_1cTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1cTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop2_1cTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop2_1cTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop2_1cTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop2_1cTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop2_1cTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop2_1cTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestFwLoop2_1cTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwLoop2_1cTestVtable {
        destroy: JumpThreadingTestFwLoop2_1cTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwLoop2_1cTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwLoop2_1cTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1dTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop2_1dTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 5;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 1);
        // B3
        TestCode::jump(code, 1);
        // B4
        TestCode::jump(code, 1);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1d_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop2_1d".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                488,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                488,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                488,
            ),
            UniquePtrJumpThreadingTestFwLoop2_1dTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop2_1dTest>,
                    UniquePtrJumpThreadingTestFwLoop2_1dTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1dTest>::new_jump_threading_test_fw_loop2_1d_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([1, 1, 1, 1, 1]);

impl JumpThreadingTestFwLoop2_1dTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop2_1dTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop2_1dTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop2_1dTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop2_1dTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop2_1dTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop2_1dTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop2_1dTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestFwLoop2_1dTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwLoop2_1dTestVtable {
        destroy: JumpThreadingTestFwLoop2_1dTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwLoop2_1dTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwLoop2_1dTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop3_1aTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop3_1aTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 6;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 1);
        // B1
        TestCode::jump(code, 2);
        // B2
        TestCode::jump(code, 3);
        // B3
        TestCode::jump(code, 2);
        // B4
        TestCode::jump(code, 1);
        // B5
        TestCode::jump(code, 0);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop3_1a_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop3_1a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                507,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                507,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                507,
            ),
            UniquePtrJumpThreadingTestFwLoop3_1aTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop3_1aTest>,
                    UniquePtrJumpThreadingTestFwLoop3_1aTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop3_1aTest>::new_jump_threading_test_fw_loop3_1a_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 6]> =
    rt::Global::new([2, 2, 2, 2, 2, 2]);

impl JumpThreadingTestFwLoop3_1aTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop3_1aTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop3_1aTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop3_1aTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop3_1aTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop3_1aTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop3_1aTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop3_1aTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestFwLoop3_1aTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwLoop3_1aTestVtable {
        destroy: JumpThreadingTestFwLoop3_1aTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwLoop3_1aTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwLoop3_1aTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop4aTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop4aTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 2;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump_with_gap_move(code, 1, 10);
        // B1
        TestCode::jump_with_gap_move(code, 0, 10);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop4a_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop4a".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                528,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                528,
            ),
            UniquePtrJumpThreadingTestFwLoop4aTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop4aTest>,
                    UniquePtrJumpThreadingTestFwLoop4aTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop4aTest>::new_jump_threading_test_fw_loop4a_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

impl JumpThreadingTestFwLoop4aTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP4A_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop4aTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop4aTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop4aTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop4aTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop4aTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop4aTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop4aTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP4A_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop4aTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop4aTestVtable {
            destroy: JumpThreadingTestFwLoop4aTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop4aTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop4aTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop4bTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwLoop4bTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::jump(code, 3);
        // B1
        TestCode::jump_with_gap_move(code, 2, 10);
        // B2
        TestCode::jump(code, 0);
        // B3
        TestCode::jump_with_gap_move(code, 2, 10);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_BODY_EXPECTED.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop4b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwLoop4b".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                541,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                541,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                541,
            ),
            UniquePtrJumpThreadingTestFwLoop4bTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwLoop4bTest>,
                    UniquePtrJumpThreadingTestFwLoop4bTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwLoop4bTest>::new_jump_threading_test_fw_loop4b_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 4]> = rt::Global::new([3, 3, 3, 3]);

impl JumpThreadingTestFwLoop4bTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_LOOP4B_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwLoop4bTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwLoop4bTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwLoop4bTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwLoop4bTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwLoop4bTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwLoop4bTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwLoop4bTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_LOOP4B_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestFwLoop4bTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestFwLoop4bTestVtable {
            destroy: JumpThreadingTestFwLoop4bTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestFwLoop4bTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestFwLoop4bTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwDiamondsTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwDiamondsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        for i in 0..2i32 {
            for j in 0..2i32 {
                rt::object!(
                    code = TestCode::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        block_count
                    )
                );
                // B0
                TestCode::branch(code, 1, 2);
                // B1
                if i != 0 {
                    TestCode::other(code);
                }
                TestCode::jump(code, 3);
                // B2
                if j != 0 {
                    TestCode::other(code);
                }
                TestCode::jump(code, 3);
                // B3
                TestCode::end(code);
                let mut expected: [i32; 4] = [0, if i != 0 { 1 } else { 3 }, if j != 0 { 2 } else { 3 }, 3];
                verify_forwarding(code, block_count as i32, &raw mut expected as *mut i32);
            }
        }
    }
}

pub static JUMP_THREADING_TEST_FW_DIAMONDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_diamonds_test_test_info() {
    *JUMP_THREADING_TEST_FW_DIAMONDS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwDiamonds".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                558,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                558,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                558,
            ),
            UniquePtrJumpThreadingTestFwDiamondsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwDiamondsTest>,
                    UniquePtrJumpThreadingTestFwDiamondsTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwDiamondsTest>::new_jump_threading_test_fw_diamonds_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTestFwDiamondsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_DIAMONDS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwDiamondsTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwDiamondsTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwDiamondsTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwDiamondsTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwDiamondsTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwDiamondsTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwDiamondsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_DIAMONDS_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestFwDiamondsTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwDiamondsTestVtable {
        destroy: JumpThreadingTestFwDiamondsTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwDiamondsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwDiamondsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwDiamonds2Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwDiamonds2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 5;
        for i in 0..2i32 {
            for j in 0..2i32 {
                for k in 0..2i32 {
                    rt::object!(
                        code = TestCode::construct(
                            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                            block_count
                        )
                    );
                    // B0
                    TestCode::branch(code, 1, 2);
                    // B1
                    if i != 0 {
                        TestCode::other(code);
                    }
                    TestCode::jump(code, 3);
                    // B2
                    if j != 0 {
                        TestCode::other(code);
                    }
                    TestCode::jump(code, 3);
                    // B3
                    if k != 0 {
                        TestCode::non_redundant_moves(code);
                    }
                    TestCode::jump(code, 4);
                    // B4
                    TestCode::end(code);
                    let merge: i32 = if k != 0 { 3 } else { 4 };
                    let mut expected: [i32; 5] =
                        [0, if i != 0 { 1 } else { merge }, if j != 0 { 2 } else { merge }, merge, 4];
                    verify_forwarding(code, block_count as i32, &raw mut expected as *mut i32);
                }
            }
        }
    }
}

pub static JUMP_THREADING_TEST_FW_DIAMONDS2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_diamonds2_test_test_info() {
    *JUMP_THREADING_TEST_FW_DIAMONDS2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FwDiamonds2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                581,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                581,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                581,
            ),
            UniquePtrJumpThreadingTestFwDiamonds2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestFwDiamonds2Test>,
                    UniquePtrJumpThreadingTestFwDiamonds2Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestFwDiamonds2Test>::new_jump_threading_test_fw_diamonds2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTestFwDiamonds2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_DIAMONDS2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwDiamonds2TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwDiamonds2Test),
    pub delete: unsafe fn(*mut JumpThreadingTestFwDiamonds2Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwDiamonds2Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwDiamonds2Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwDiamonds2Test),
    pub setup: unsafe fn(*mut JumpThreadingTestFwDiamonds2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_DIAMONDS2_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestFwDiamonds2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwDiamonds2TestVtable {
        destroy: JumpThreadingTestFwDiamonds2Test::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwDiamonds2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwDiamonds2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwDoubleDiamondsTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwDoubleDiamondsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 7;
        for i in 0..2i32 {
            for j in 0..2i32 {
                for x in 0..2i32 {
                    for y in 0..2i32 {
                        rt::object!(
                            code = TestCode::construct(
                                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                                block_count
                            )
                        );
                        // B0
                        TestCode::branch(code, 1, 2);
                        // B1
                        if i != 0 {
                            TestCode::other(code);
                        }
                        TestCode::jump(code, 3);
                        // B2
                        if j != 0 {
                            TestCode::other(code);
                        }
                        TestCode::jump(code, 3);
                        // B3
                        TestCode::branch(code, 4, 5);
                        // B4
                        if x != 0 {
                            TestCode::other(code);
                        }
                        TestCode::jump(code, 6);
                        // B5
                        if y != 0 {
                            TestCode::other(code);
                        }
                        TestCode::jump(code, 6);
                        // B6
                        TestCode::end(code);
                        let mut expected: [i32; 7] = [
                            0,
                            if i != 0 { 1 } else { 3 },
                            if j != 0 { 2 } else { 3 },
                            3,
                            if x != 0 { 4 } else { 6 },
                            if y != 0 { 5 } else { 6 },
                            6,
                        ];
                        verify_forwarding(code, block_count as i32, &raw mut expected as *mut i32);
                    }
                }
            }
        }
    }
}

pub static JUMP_THREADING_TEST_FW_DOUBLE_DIAMONDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_double_diamonds_test_test_info() {
    *JUMP_THREADING_TEST_FW_DOUBLE_DIAMONDS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FwDoubleDiamonds".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 609)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 609), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 609), UniquePtrJumpThreadingTestFwDoubleDiamondsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestFwDoubleDiamondsTest>, UniquePtrJumpThreadingTestFwDoubleDiamondsTest>(TestFactoryImpl::<JumpThreadingTestFwDoubleDiamondsTest>::new_jump_threading_test_fw_double_diamonds_test())).0) as *mut TestFactoryBase)
    };
}

impl JumpThreadingTestFwDoubleDiamondsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_DOUBLE_DIAMONDS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwDoubleDiamondsTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwDoubleDiamondsTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwDoubleDiamondsTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwDoubleDiamondsTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwDoubleDiamondsTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwDoubleDiamondsTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwDoubleDiamondsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_DOUBLE_DIAMONDS_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestFwDoubleDiamondsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwDoubleDiamondsTestVtable {
        destroy: JumpThreadingTestFwDoubleDiamondsTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwDoubleDiamondsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwDoubleDiamondsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_permutations_recursive<const N: usize, const SIZE: i32>(
    isolate: *mut Isolate,
    zone: *mut Zone,
    outer: *mut i32,
    start: i32,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    let mut permutation = rt::room::<[i32; N]>();
    for i in 0..SIZE {
        *(&raw mut permutation as *mut i32).offset(i as isize) = *outer.offset(i as isize);
    }
    let count: i32 = SIZE.wrapping_sub(start);
    if count == 0 {
        rt::known(run)(isolate, zone, &raw mut permutation as *mut i32, SIZE);
        return;
    }
    for i in start..SIZE {
        *(&raw mut permutation as *mut i32).offset(start as isize) = *outer.offset(i as isize);
        *(&raw mut permutation as *mut i32).offset(i as isize) = *outer.offset(start as isize);
        run_permutations_recursive::<N, SIZE>(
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

pub unsafe fn run_permutations_recursive_5(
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
        run_permutations_recursive_5(isolate, zone, permutation as *mut i32, start.wrapping_add(1), run);
        *(permutation as *mut i32).offset(i as isize) = *outer.offset(i as isize);
        *(permutation as *mut i32).offset(start as isize) = *outer.offset(start as isize);
    }
}

pub unsafe fn run_all_permutations<const N: usize, const SIZE: i32>(
    isolate: *mut Isolate,
    zone: *mut Zone,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    let mut permutation = rt::room::<[i32; N]>();
    for i in 0..SIZE {
        *(&raw mut permutation as *mut i32).offset(i as isize) = i;
    }
    run_permutations_recursive::<N, SIZE>(isolate, zone, &raw mut permutation as *mut i32, 0, run);
}

pub unsafe fn run_all_permutations_5(
    isolate: *mut Isolate,
    zone: *mut Zone,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    rt::local!(permutation, [i32; 5]);
    for i in 0..5i32 {
        *(permutation as *mut i32).offset(i as isize) = i;
    }
    run_permutations_recursive_5(isolate, zone, permutation as *mut i32, 0, run);
}

pub unsafe fn print_permutation(permutation: *mut i32, size: i32) {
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

pub unsafe fn run_permuted_chain(isolate: *mut Isolate, zone: *mut Zone, permutation: *mut i32, size: i32) {
    let block_count = size.wrapping_add(2);
    rt::object!(code = TestCode::construct(isolate, zone, block_count as usize));
    let mut cur: i32 = -1;
    for i in 0..size {
        TestCode::jump(code, find(cur.wrapping_add(1), permutation, size).wrapping_add(1));
        cur = *permutation.offset(i as isize);
    }
    TestCode::jump(code, find(cur.wrapping_add(1), permutation, size).wrapping_add(1));
    TestCode::end(code);
    let mut expected: [i32; 7] = [
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
    ];
    verify_forwarding(code, block_count, &raw mut expected as *mut i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwPermutedChainTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwPermutedChainTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_all_permutations::<3, 3>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Some(run_permuted_chain),
        );
        run_all_permutations::<4, 4>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Some(run_permuted_chain),
        );
        run_all_permutations_5(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Some(run_permuted_chain),
        );
    }
}

pub static JUMP_THREADING_TEST_FW_PERMUTED_CHAIN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_permuted_chain_test_test_info() {
    *JUMP_THREADING_TEST_FW_PERMUTED_CHAIN_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FwPermuted_chain".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 704)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 704), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 704), UniquePtrJumpThreadingTestFwPermutedChainTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestFwPermutedChainTest>, UniquePtrJumpThreadingTestFwPermutedChainTest>(TestFactoryImpl::<JumpThreadingTestFwPermutedChainTest>::new_jump_threading_test_fw_permuted_chain_test())).0) as *mut TestFactoryBase)
    };
}

impl JumpThreadingTestFwPermutedChainTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_PERMUTED_CHAIN_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwPermutedChainTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwPermutedChainTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwPermutedChainTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwPermutedChainTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwPermutedChainTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwPermutedChainTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwPermutedChainTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_PERMUTED_CHAIN_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestFwPermutedChainTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwPermutedChainTestVtable {
        destroy: JumpThreadingTestFwPermutedChainTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwPermutedChainTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwPermutedChainTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn run_permuted_diamond(isolate: *mut Isolate, zone: *mut Zone, permutation: *mut i32, size: i32) {
    let block_count: usize = 6;
    rt::object!(code = TestCode::construct(isolate, zone, block_count));
    let br: i32 = 1i32.wrapping_add(find(0, permutation, size));
    TestCode::jump(code, br);
    for i in 0..size {
        match *permutation.offset(i as isize) {
            0 => {
                TestCode::branch(
                    code,
                    1i32.wrapping_add(find(1, permutation, size)),
                    1i32.wrapping_add(find(2, permutation, size)),
                );
            }
            1 => {
                TestCode::jump(code, 1i32.wrapping_add(find(3, permutation, size)));
            }
            2 => {
                TestCode::jump(code, 1i32.wrapping_add(find(3, permutation, size)));
            }
            3 => {
                TestCode::jump(code, 5);
            }
            _ => {}
        }
    }
    TestCode::end(code);
    let mut expected: [i32; 6] = [br, 5, 5, 5, 5, 5];
    *(&raw mut expected as *mut i32).offset(br as isize) = br;
    verify_forwarding(code, block_count as i32, &raw mut expected as *mut i32);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwPermutedDiamondTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestFwPermutedDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        run_all_permutations::<4, 4>(
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            Some(run_permuted_diamond),
        );
    }
}

pub static JUMP_THREADING_TEST_FW_PERMUTED_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_permuted_diamond_test_test_info() {
    *JUMP_THREADING_TEST_FW_PERMUTED_DIAMOND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FwPermuted_diamond".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 740)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 740), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 740), UniquePtrJumpThreadingTestFwPermutedDiamondTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestFwPermutedDiamondTest>, UniquePtrJumpThreadingTestFwPermutedDiamondTest>(TestFactoryImpl::<JumpThreadingTestFwPermutedDiamondTest>::new_jump_threading_test_fw_permuted_diamond_test())).0) as *mut TestFactoryBase)
    };
}

impl JumpThreadingTestFwPermutedDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_FW_PERMUTED_DIAMOND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwPermutedDiamondTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestFwPermutedDiamondTest),
    pub delete: unsafe fn(*mut JumpThreadingTestFwPermutedDiamondTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestFwPermutedDiamondTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestFwPermutedDiamondTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestFwPermutedDiamondTest),
    pub setup: unsafe fn(*mut JumpThreadingTestFwPermutedDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_FW_PERMUTED_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestFwPermutedDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestFwPermutedDiamondTestVtable {
        destroy: JumpThreadingTestFwPermutedDiamondTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestFwPermutedDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestFwPermutedDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn apply_forwarding(code: *mut TestCode, size: i32, forward: *mut i32) {
    InstructionSequence::recompute_assembly_order_for_testing(&raw mut (*code).sequence);
    let mut vector = ZoneVector::<RpoNumber>::new(TestCode::main_zone(code));
    for i in 0..size {
        ZoneVector::<RpoNumber>::push_back(&raw mut vector, &mut RpoNumber::from_int(*forward.offset(i as isize)));
    }
    JumpThreading::apply_forwarding(TestCode::main_zone(code), &raw const vector, &raw mut (*code).sequence);
}

pub unsafe fn check_jump(code: *mut TestCode, pos: i32, target: i32) {
    let instr = InstructionSequence::instruction_at(&raw const (*code).sequence, pos);
    let _cmp = cmp_eq_impl_arch_opcode(ArchOpcode::ArchJmp, Instruction::arch_opcode(instr));
    rt::check!(_cmp, v8_fatal, c"kArchJmp == instr->arch_opcode()");
    check_eq!(1, Instruction::input_count(instr) as i32, c"1 == static_cast<int>(instr->InputCount())");
    check_eq!(0, Instruction::output_count(instr) as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, Instruction::temp_count(instr) as i32, c"0 == static_cast<int>(instr->TempCount())");
    check_eq!(
        target,
        InstructionSequence::input_rpo(&raw mut (*code).sequence, instr, 0).to_int(),
        c"target == code->sequence_.InputRpo(instr, 0).ToInt()"
    );
}

pub unsafe fn check_ret(code: *mut TestCode, pos: i32) {
    let instr = InstructionSequence::instruction_at(&raw const (*code).sequence, pos);
    let _cmp = cmp_eq_impl_arch_opcode(ArchOpcode::ArchRet, Instruction::arch_opcode(instr));
    rt::check!(_cmp, v8_fatal, c"kArchRet == instr->arch_opcode()");
    check_eq!(1, Instruction::input_count(instr) as i32, c"1 == static_cast<int>(instr->InputCount())");
    check_eq!(0, Instruction::output_count(instr) as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, Instruction::temp_count(instr) as i32, c"0 == static_cast<int>(instr->TempCount())");
}

pub unsafe fn check_nop(code: *mut TestCode, pos: i32) {
    let instr = InstructionSequence::instruction_at(&raw const (*code).sequence, pos);
    let _cmp = cmp_eq_impl_arch_opcode(ArchOpcode::ArchNop, Instruction::arch_opcode(instr));
    rt::check!(_cmp, v8_fatal, c"kArchNop == instr->arch_opcode()");
    check_eq!(0, Instruction::input_count(instr) as i32, c"0 == static_cast<int>(instr->InputCount())");
    check_eq!(0, Instruction::output_count(instr) as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, Instruction::temp_count(instr) as i32, c"0 == static_cast<int>(instr->TempCount())");
}

pub unsafe fn check_branch(code: *mut TestCode, pos: i32, t1: i32, t2: i32) {
    let instr = InstructionSequence::instruction_at(&raw const (*code).sequence, pos);
    check_eq!(2, Instruction::input_count(instr) as i32, c"2 == static_cast<int>(instr->InputCount())");
    check_eq!(0, Instruction::output_count(instr) as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, Instruction::temp_count(instr) as i32, c"0 == static_cast<int>(instr->TempCount())");
    check_eq!(
        t1,
        InstructionSequence::input_rpo(&raw mut (*code).sequence, instr, 0).to_int(),
        c"t1 == code->sequence_.InputRpo(instr, 0).ToInt()"
    );
    check_eq!(
        t2,
        InstructionSequence::input_rpo(&raw mut (*code).sequence, instr, 1).to_int(),
        c"t2 == code->sequence_.InputRpo(instr, 1).ToInt()"
    );
}

pub unsafe fn check_block_switch_target(code: *mut TestCode, rpo: RpoNumber, expect_switch_target: bool) {
    check_eq_4!(
        InstructionBlock::is_table_switch_target(InstructionSequence::instruction_block_at_mut(
            &raw mut (*code).sequence,
            rpo
        )),
        expect_switch_target,
        c"code->sequence_.InstructionBlockAt(rpo)->IsTableSwitchTarget() == expect_switch_target"
    );
}

pub unsafe fn check_assembly_order(code: *mut TestCode, size: i32, expected: *mut i32) {
    let mut i: i32 = 0;
    let range = InstructionSequence::instruction_blocks(&raw const (*code).sequence);
    for block in rt::values(InstructionBlocks::begin(range), InstructionBlocks::end(range)) {
        let _cmp = cmp_eq_impl_i32(*expected.offset(i as isize), InstructionBlock::ao_number(block).to_int());
        i = i.wrapping_add(1);
        rt::check!(_cmp, v8_fatal, c"expected[i++] == block->ao_number().ToInt()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewire1Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewire1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 3;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        let j1 = TestCode::jump(code, 1);
        // B1
        let j2 = TestCode::jump(code, 2);
        // B2
        TestCode::end(code);
        apply_forwarding(code, block_count as i32, TEST_BODY_FORWARD.p() as *mut i32);
        check_jump(code, j1, 2);
        check_nop(code, j2);
        check_assembly_order(code, block_count as i32, TEST_BODY_ASSEMBLY.p() as *mut i32);
    }
}

pub static JUMP_THREADING_TEST_REWIRE1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire1_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Rewire1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                800,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                800,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                800,
            ),
            UniquePtrJumpThreadingTestRewire1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestRewire1Test>,
                    UniquePtrJumpThreadingTestRewire1Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestRewire1Test>::new_jump_threading_test_rewire1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

pub static TEST_BODY_FORWARD: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

pub static TEST_BODY_ASSEMBLY: rt::Global<[i32; 3]> = rt::Global::new([0, 1, 1]);

impl JumpThreadingTestRewire1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewire1TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewire1Test),
    pub delete: unsafe fn(*mut JumpThreadingTestRewire1Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewire1Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewire1Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewire1Test),
    pub setup: unsafe fn(*mut JumpThreadingTestRewire1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE1_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestRewire1TestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestRewire1TestVtable {
            destroy: JumpThreadingTestRewire1Test::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestRewire1Test::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestRewire1Test::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewire1DeferredTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewire1DeferredTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        let j1 = TestCode::jump(code, 1);
        // B1
        let j2 = TestCode::jump(code, 2);
        // B2
        TestCode::defer(code);
        let j3 = TestCode::jump(code, 3);
        // B3
        TestCode::return_(code, 0, false, false);
        apply_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_FORWARD.p() as *mut i32,
        );
        check_jump(code, j1, 3);
        check_nop(code, j2);
        check_nop(code, j3);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_ASSEMBLY.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire1_deferred_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Rewire1_deferred".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 820)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 820), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 820), UniquePtrJumpThreadingTestRewire1DeferredTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestRewire1DeferredTest>, UniquePtrJumpThreadingTestRewire1DeferredTest>(TestFactoryImpl::<JumpThreadingTestRewire1DeferredTest>::new_jump_threading_test_rewire1_deferred_test())).0) as *mut TestFactoryBase)
    };
}

pub static JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_FORWARD: rt::Global<[i32; 4]> =
    rt::Global::new([3, 3, 3, 3]);

pub static JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 1]);

impl JumpThreadingTestRewire1DeferredTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewire1DeferredTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewire1DeferredTest),
    pub delete: unsafe fn(*mut JumpThreadingTestRewire1DeferredTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewire1DeferredTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewire1DeferredTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewire1DeferredTest),
    pub setup: unsafe fn(*mut JumpThreadingTestRewire1DeferredTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestRewire1DeferredTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewire1DeferredTestVtable {
        destroy: JumpThreadingTestRewire1DeferredTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewire1DeferredTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewire1DeferredTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewire2DeferredTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewire2DeferredTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::other(code);
        let j1 = TestCode::jump(code, 1);
        // B1
        TestCode::defer(code);
        TestCode::jump(code, 2);
        // B2
        TestCode::defer(code);
        let j2 = TestCode::jump(code, 3);
        // B3
        TestCode::end(code);
        apply_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_FORWARD.p() as *mut i32,
        );
        check_jump(code, j1, 1);
        check_jump(code, j2, 3);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_ASSEMBLY.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire2_deferred_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Rewire2_deferred".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 844)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 844), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 844), UniquePtrJumpThreadingTestRewire2DeferredTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestRewire2DeferredTest>, UniquePtrJumpThreadingTestRewire2DeferredTest>(TestFactoryImpl::<JumpThreadingTestRewire2DeferredTest>::new_jump_threading_test_rewire2_deferred_test())).0) as *mut TestFactoryBase)
    };
}

pub static JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_FORWARD: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 3]);

pub static JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 2, 3, 1]);

impl JumpThreadingTestRewire2DeferredTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewire2DeferredTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewire2DeferredTest),
    pub delete: unsafe fn(*mut JumpThreadingTestRewire2DeferredTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewire2DeferredTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewire2DeferredTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewire2DeferredTest),
    pub setup: unsafe fn(*mut JumpThreadingTestRewire2DeferredTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestRewire2DeferredTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewire2DeferredTestVtable {
        destroy: JumpThreadingTestRewire2DeferredTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewire2DeferredTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewire2DeferredTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireDeferredDiamondTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewireDeferredDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        let b1 = TestCode::branch(code, 1, 2);
        // B1
        TestCode::jump(code, 3);
        // B2
        TestCode::defer(code);
        let j1 = TestCode::jump(code, 3);
        // B3
        TestCode::return_(code, 0, false, false);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_FORWARD.p() as *mut i32,
        );
        apply_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_FORWARD.p() as *mut i32,
        );
        check_branch(code, b1, 3, 3);
        check_nop(code, j1);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_ASSEMBLY.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_deferred_diamond_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Rewire_deferred_diamond".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 869)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 869), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 869), UniquePtrJumpThreadingTestRewireDeferredDiamondTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestRewireDeferredDiamondTest>, UniquePtrJumpThreadingTestRewireDeferredDiamondTest>(TestFactoryImpl::<JumpThreadingTestRewireDeferredDiamondTest>::new_jump_threading_test_rewire_deferred_diamond_test())).0) as *mut TestFactoryBase)
    };
}

pub static JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_FORWARD: rt::Global<[i32; 4]> =
    rt::Global::new([0, 3, 3, 3]);

pub static JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 1]);

impl JumpThreadingTestRewireDeferredDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireDeferredDiamondTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewireDeferredDiamondTest),
    pub delete: unsafe fn(*mut JumpThreadingTestRewireDeferredDiamondTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewireDeferredDiamondTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewireDeferredDiamondTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewireDeferredDiamondTest),
    pub setup: unsafe fn(*mut JumpThreadingTestRewireDeferredDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestRewireDeferredDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewireDeferredDiamondTestVtable {
        destroy: JumpThreadingTestRewireDeferredDiamondTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewireDeferredDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewireDeferredDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireDiamondTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewireDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 5;
        for i in 0..2i32 {
            for j in 0..2i32 {
                rt::object!(
                    code = TestCode::construct(
                        TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                        TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                        block_count
                    )
                );
                // B0
                let j1 = TestCode::jump(code, 1);
                // B1
                let b1 = TestCode::branch(code, 2, 3);
                // B2
                let j2 = TestCode::jump(code, 4);
                // B3
                let j3 = TestCode::jump(code, 4);
                // B5
                TestCode::end(code);
                let mut forward: [i32; 5] = [0, 1, if i != 0 { 4 } else { 2 }, if j != 0 { 4 } else { 3 }, 4];
                apply_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
                check_jump(code, j1, 1);
                check_branch(code, b1, if i != 0 { 4 } else { 2 }, if j != 0 { 4 } else { 3 });
                if i != 0 {
                    check_nop(code, j2);
                } else {
                    check_jump(code, j2, 4);
                }
                if j != 0 {
                    check_nop(code, j3);
                } else {
                    check_jump(code, j3, 4);
                }
                let mut assembly: [i32; 5] = [0, 1, 2, 3, 4];
                if i != 0 {
                    for k in 3..5i32 {
                        let p = (&raw mut assembly as *mut i32).offset(k as isize);
                        *p = (*p).wrapping_sub(1);
                    }
                }
                if j != 0 {
                    for k in 4..5i32 {
                        let p = (&raw mut assembly as *mut i32).offset(k as isize);
                        *p = (*p).wrapping_sub(1);
                    }
                }
                check_assembly_order(code, block_count as i32, &raw mut assembly as *mut i32);
            }
        }
    }
}

pub static JUMP_THREADING_TEST_REWIRE_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_diamond_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_DIAMOND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Rewire_diamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                893,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                893,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                893,
            ),
            UniquePtrJumpThreadingTestRewireDiamondTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestRewireDiamondTest>,
                    UniquePtrJumpThreadingTestRewireDiamondTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestRewireDiamondTest>::new_jump_threading_test_rewire_diamond_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTestRewireDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE_DIAMOND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireDiamondTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewireDiamondTest),
    pub delete: unsafe fn(*mut JumpThreadingTestRewireDiamondTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewireDiamondTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewireDiamondTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewireDiamondTest),
    pub setup: unsafe fn(*mut JumpThreadingTestRewireDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestRewireDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewireDiamondTestVtable {
        destroy: JumpThreadingTestRewireDiamondTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewireDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewireDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireRetTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewireRetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::branch(code, 1, 2);
        // B1
        let j1 = TestCode::return_(code, 0, false, false);
        // B2
        let j2 = TestCode::return_(code, 0, false, false);
        // B3
        TestCode::end(code);
        let mut forward: [i32; 4] = [0, 1, 1, 3];
        verify_forwarding(code, 4, &raw mut forward as *mut i32);
        apply_forwarding(code, 4, &raw mut forward as *mut i32);
        check_ret(code, j1);
        check_nop(code, j2);
    }
}

pub static JUMP_THREADING_TEST_REWIRE_RET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_ret_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_RET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RewireRet".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                936,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                936,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                936,
            ),
            UniquePtrJumpThreadingTestRewireRetTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestRewireRetTest>,
                    UniquePtrJumpThreadingTestRewireRetTest,
                >(
                    TestFactoryImpl::<JumpThreadingTestRewireRetTest>::new_jump_threading_test_rewire_ret_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTestRewireRetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE_RET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireRetTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewireRetTest),
    pub delete: unsafe fn(*mut JumpThreadingTestRewireRetTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewireRetTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewireRetTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewireRetTest),
    pub setup: unsafe fn(*mut JumpThreadingTestRewireRetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE_RET_TEST_VTABLE: rt::Const<(rt::VTable<JumpThreadingTestRewireRetTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JumpThreadingTestRewireRetTestVtable {
            destroy: JumpThreadingTestRewireRetTest::destroy,
            delete: |p0| unsafe {
                JumpThreadingTestRewireRetTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: JumpThreadingTestRewireRetTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireRet1Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewireRet1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::branch(code, 1, 2);
        // B1
        let j1 = TestCode::return_(code, 0, false, false);
        // B2
        let j2 = TestCode::return_(code, 0, true, true);
        // B3
        TestCode::end(code);
        let mut forward: [i32; 4] = [0, 1, 2, 3];
        verify_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        apply_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        check_ret(code, j1);
        check_ret(code, j2);
    }
}

pub static JUMP_THREADING_TEST_REWIRE_RET1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_ret1_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_RET1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RewireRet1".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                957,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                957,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                957,
            ),
            UniquePtrJumpThreadingTestRewireRet1Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestRewireRet1Test>,
                    UniquePtrJumpThreadingTestRewireRet1Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestRewireRet1Test>::new_jump_threading_test_rewire_ret1_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTestRewireRet1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE_RET1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireRet1TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewireRet1Test),
    pub delete: unsafe fn(*mut JumpThreadingTestRewireRet1Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewireRet1Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewireRet1Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewireRet1Test),
    pub setup: unsafe fn(*mut JumpThreadingTestRewireRet1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE_RET1_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestRewireRet1TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewireRet1TestVtable {
        destroy: JumpThreadingTestRewireRet1Test::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewireRet1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewireRet1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireRet2Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewireRet2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::branch(code, 1, 2);
        // B1
        let j1 = TestCode::return_(code, 0, true, true);
        // B2
        let j2 = TestCode::return_(code, 0, true, true);
        // B3
        TestCode::end(code);
        let mut forward: [i32; 4] = [0, 1, 1, 3];
        verify_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        apply_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        check_ret(code, j1);
        check_nop(code, j2);
    }
}

pub static JUMP_THREADING_TEST_REWIRE_RET2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_ret2_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_RET2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"RewireRet2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                978,
            ))
            .0,
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                978,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(),
                978,
            ),
            UniquePtrJumpThreadingTestRewireRet2Test::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<JumpThreadingTestRewireRet2Test>,
                    UniquePtrJumpThreadingTestRewireRet2Test,
                >(
                    TestFactoryImpl::<JumpThreadingTestRewireRet2Test>::new_jump_threading_test_rewire_ret2_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl JumpThreadingTestRewireRet2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE_RET2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireRet2TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewireRet2Test),
    pub delete: unsafe fn(*mut JumpThreadingTestRewireRet2Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewireRet2Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewireRet2Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewireRet2Test),
    pub setup: unsafe fn(*mut JumpThreadingTestRewireRet2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE_RET2_TEST_VTABLE: rt::Const<
    (rt::VTable<JumpThreadingTestRewireRet2TestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewireRet2TestVtable {
        destroy: JumpThreadingTestRewireRet2Test::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewireRet2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewireRet2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestDifferentSizeRetTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestDifferentSizeRetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::branch(code, 1, 2);
        // B1
        let j1 = TestCode::return_(code, 0, false, false);
        // B2
        let j2 = TestCode::return_(code, 1, false, false);
        // B3
        TestCode::end(code);
        let mut forward: [i32; 4] = [0, 1, 2, 3];
        verify_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        apply_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        check_ret(code, j1);
        check_ret(code, j2);
    }
}

pub static JUMP_THREADING_TEST_DIFFERENT_SIZE_RET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_different_size_ret_test_test_info() {
    *JUMP_THREADING_TEST_DIFFERENT_SIZE_RET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DifferentSizeRet".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 999)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 999), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 999), UniquePtrJumpThreadingTestDifferentSizeRetTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestDifferentSizeRetTest>, UniquePtrJumpThreadingTestDifferentSizeRetTest>(TestFactoryImpl::<JumpThreadingTestDifferentSizeRetTest>::new_jump_threading_test_different_size_ret_test())).0) as *mut TestFactoryBase)
    };
}

impl JumpThreadingTestDifferentSizeRetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_DIFFERENT_SIZE_RET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestDifferentSizeRetTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestDifferentSizeRetTest),
    pub delete: unsafe fn(*mut JumpThreadingTestDifferentSizeRetTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestDifferentSizeRetTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestDifferentSizeRetTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestDifferentSizeRetTest),
    pub setup: unsafe fn(*mut JumpThreadingTestDifferentSizeRetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_DIFFERENT_SIZE_RET_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestDifferentSizeRetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestDifferentSizeRetTestVtable {
        destroy: JumpThreadingTestDifferentSizeRetTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestDifferentSizeRetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestDifferentSizeRetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireGapJump1Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewireGapJump1Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 4;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        let j1 = TestCode::jump_with_gap_move(code, 3, 10);
        // B1
        let j2 = TestCode::jump_with_gap_move(code, 3, 10);
        // B2
        let j3 = TestCode::jump_with_gap_move(code, 3, 10);
        // B3
        TestCode::end(code);
        let mut forward: [i32; 4] = [0, 0, 0, 3];
        verify_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        apply_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        check_jump(code, j1, 3);
        check_nop(code, j2);
        check_nop(code, j3);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_BODY_ASSEMBLY.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_gap_jump1_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RewireGapJump1".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1020)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 1020), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 1020), UniquePtrJumpThreadingTestRewireGapJump1Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestRewireGapJump1Test>, UniquePtrJumpThreadingTestRewireGapJump1Test>(TestFactoryImpl::<JumpThreadingTestRewireGapJump1Test>::new_jump_threading_test_rewire_gap_jump1_test())).0) as *mut TestFactoryBase)
    };
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 1, 1]);

impl JumpThreadingTestRewireGapJump1Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireGapJump1TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewireGapJump1Test),
    pub delete: unsafe fn(*mut JumpThreadingTestRewireGapJump1Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewireGapJump1Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewireGapJump1Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewireGapJump1Test),
    pub setup: unsafe fn(*mut JumpThreadingTestRewireGapJump1Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestRewireGapJump1TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewireGapJump1TestVtable {
        destroy: JumpThreadingTestRewireGapJump1Test::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewireGapJump1Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewireGapJump1Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireGapJump2Test {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestRewireGapJump2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 6;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        let j1 = TestCode::jump_with_gap_move(code, 4, 10);
        // B1
        let j2 = TestCode::jump_with_gap_move(code, 4, 10);
        // B2
        TestCode::other(code);
        let j3 = TestCode::jump(code, 3);
        // B3
        let j4 = TestCode::jump(code, 1);
        // B4
        let j5 = TestCode::jump(code, 5);
        // B5
        TestCode::end(code);
        let mut forward: [i32; 6] = [0, 0, 2, 0, 5, 5];
        verify_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        apply_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        check_jump(code, j1, 5);
        check_nop(code, j2);
        check_jump(code, j3, 0);
        check_nop(code, j4);
        check_nop(code, j5);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_BODY_ASSEMBLY.p() as *mut i32,
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_gap_jump2_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RewireGapJump2".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1044)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 1044), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 1044), UniquePtrJumpThreadingTestRewireGapJump2Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestRewireGapJump2Test>, UniquePtrJumpThreadingTestRewireGapJump2Test>(TestFactoryImpl::<JumpThreadingTestRewireGapJump2Test>::new_jump_threading_test_rewire_gap_jump2_test())).0) as *mut TestFactoryBase)
    };
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 6]> =
    rt::Global::new([0, 1, 1, 2, 2, 2]);

impl JumpThreadingTestRewireGapJump2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewireGapJump2TestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestRewireGapJump2Test),
    pub delete: unsafe fn(*mut JumpThreadingTestRewireGapJump2Test),
    pub set_up: unsafe fn(*mut JumpThreadingTestRewireGapJump2Test),
    pub tear_down: unsafe fn(*mut JumpThreadingTestRewireGapJump2Test),
    pub test_body: unsafe fn(*mut JumpThreadingTestRewireGapJump2Test),
    pub setup: unsafe fn(*mut JumpThreadingTestRewireGapJump2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestRewireGapJump2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestRewireGapJump2TestVtable {
        destroy: JumpThreadingTestRewireGapJump2Test::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestRewireGapJump2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestRewireGapJump2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestPropagateSwitchTargetTest {
    pub base: TestWithIsolateAndZone,
}

impl JumpThreadingTestPropagateSwitchTargetTest {
    pub unsafe fn test_body(this: *mut Self) {
        let block_count: usize = 6;
        rt::object!(
            code = TestCode::construct(
                TestWithIsolate::i_isolate(this as *const TestWithIsolate),
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                block_count
            )
        );
        // B0
        TestCode::switch(code);
        // B1
        let b1 = TestCode::case(code);
        let j1 = TestCode::jump(code, 5);
        // B2
        let b2 = TestCode::case(code);
        let j2 = TestCode::jump(code, 5);
        // B3
        let b3 = TestCode::case(code);
        let j3 = TestCode::jump(code, 5);
        // B4
        let b4 = TestCode::case(code);
        let j4 = TestCode::jump(code, 5);
        // B5
        let b5 = TestCode::end(code);
        // All cases should forward to the end B5 block and be turned into nops.

        let mut forward: [i32; 6] = [0, 5, 5, 5, 5, 5];
        verify_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        apply_forwarding(code, block_count as i32, &raw mut forward as *mut i32);
        check_nop(code, j1);
        check_nop(code, j2);
        check_nop(code, j3);
        check_nop(code, j4);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_BODY_ASSEMBLY.p() as *mut i32,
        );
        // If jump-threading elides a block, it should propagate the switch target
        // property.
        check_block_switch_target(code, b1, false);
        check_block_switch_target(code, b2, false);
        check_block_switch_target(code, b3, false);
        check_block_switch_target(code, b4, false);
        check_block_switch_target(code, b5, true);
    }
}

pub static JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_propagate_switch_target_test_test_info() {
    *JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"JumpThreadingTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"PropagateSwitchTarget".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 1075)).0, get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 1075), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".as_ptr(), 1075), UniquePtrJumpThreadingTestPropagateSwitchTargetTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<JumpThreadingTestPropagateSwitchTargetTest>, UniquePtrJumpThreadingTestPropagateSwitchTargetTest>(TestFactoryImpl::<JumpThreadingTestPropagateSwitchTargetTest>::new_jump_threading_test_propagate_switch_target_test())).0) as *mut TestFactoryBase)
    };
}

pub static JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 6]> =
    rt::Global::new([0, 1, 1, 1, 1, 1]);

impl JumpThreadingTestPropagateSwitchTargetTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithIsolateAndZone::construct(this as *mut TestWithIsolateAndZone);
        *(this as *mut *const rt::Table) = rt::table!(JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithIsolateAndZone::destroy(this as *mut TestWithIsolateAndZone); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestPropagateSwitchTargetTestVtable {
    pub destroy: unsafe fn(*mut JumpThreadingTestPropagateSwitchTargetTest),
    pub delete: unsafe fn(*mut JumpThreadingTestPropagateSwitchTargetTest),
    pub set_up: unsafe fn(*mut JumpThreadingTestPropagateSwitchTargetTest),
    pub tear_down: unsafe fn(*mut JumpThreadingTestPropagateSwitchTargetTest),
    pub test_body: unsafe fn(*mut JumpThreadingTestPropagateSwitchTargetTest),
    pub setup: unsafe fn(*mut JumpThreadingTestPropagateSwitchTargetTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_VTABLE: rt::Const<(
    rt::VTable<JumpThreadingTestPropagateSwitchTargetTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JumpThreadingTestPropagateSwitchTargetTestVtable {
        destroy: JumpThreadingTestPropagateSwitchTargetTest::destroy,
        delete: |p0| unsafe {
            JumpThreadingTestPropagateSwitchTargetTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: JumpThreadingTestPropagateSwitchTargetTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
