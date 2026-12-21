// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/jump-threading-unittest.cc

use std::ptr;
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
use crate::src::base::logging::{check, check_eq, check_not_null, check_null, v8_fatal};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, GapPosition, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, LocationKind, RpoNumber,
};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition, FlagsMode};
use crate::src::compiler::backend::jump_threading::JumpThreading;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{InstructionBlocks, ZoneVector};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestCode {
    pub main_isolate: Ptr<Isolate>,
    pub main_zone: Ptr<Zone>,
    pub blocks: InstructionBlocks,
    pub sequence: InstructionSequence,
    pub rpo_number: RpoNumber,
    pub current: Ptr<InstructionBlock>,
}

impl TestCode {
    #[inline]
    pub unsafe fn destroy(&self) { self.sequence.destroy(); }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>, block_count: usize) {
        self.m().main_isolate = isolate;
        self.m().main_zone = zone;
        self.m().blocks = InstructionBlocks::new(self.main_zone());
        self.sequence.construct(self.main_isolate(), self.main_zone(), self.blocks.p());
        self.m().rpo_number = RpoNumber::from_int(0);
        self.m().current = Ptr::null();
        self.sequence.increase_rpo_for_testing(block_count);
    }

    #[inline]
    pub unsafe fn main_zone(&self) -> Ptr<Zone> { self.main_zone }

    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<Isolate> { self.main_isolate }

    #[inline]
    pub unsafe fn jump(&self, target: i32) -> i32 {
        self.start(false, false);
        let mut ops: [InstructionOperand; 1] = [self.use_rpo(target)];
        self.sequence.add_instruction(Instruction::make_with_output_count(
            self.main_zone(),
            ArchOpcode::ArchJmp as u32,
            0,
            Ptr::null(),
            1,
            ops.p().cast(),
            0,
            Ptr::null(),
        ));
        let pos = self.sequence.instructions().size().wrapping_sub(1) as i32;
        self.end();
        pos
    }

    #[inline]
    pub unsafe fn branch(&self, ttarget: i32, ftarget: i32) -> i32 {
        self.start(false, false);
        let mut ops: [InstructionOperand; 2] = [self.use_rpo(ttarget), self.use_rpo(ftarget)];
        let code: u32 =
            119 | FlagsModeField::encode(FlagsMode::Flags_branch) | FlagsConditionField::encode(FlagsCondition::Equal);
        self.sequence.add_instruction(Instruction::make_with_output_count(
            self.main_zone(),
            code,
            0,
            Ptr::null(),
            2,
            ops.p().cast(),
            0,
            Ptr::null(),
        ));
        let pos = self.sequence.instructions().size().wrapping_sub(1) as i32;
        self.end();
        pos
    }

    #[inline]
    pub unsafe fn return_(&self, size: i32, defer: bool, deconstruct_frame: bool) -> i32 {
        self.start(defer, deconstruct_frame);
        let mut ops: [InstructionOperand; 1] = [self.immediate(size)];
        self.sequence.add_instruction(Instruction::make_with_output_count(
            self.main_zone(),
            ArchOpcode::ArchRet as u32,
            0,
            Ptr::null(),
            1,
            ops.p().cast(),
            0,
            Ptr::null(),
        ));
        let pos = self.sequence.instructions().size().wrapping_sub(1) as i32;
        self.end();
        pos
    }

    #[inline]
    pub unsafe fn nop(&self) {
        self.start(false, false);
        self.sequence.add_instruction(Instruction::make(self.main_zone(), ArchOpcode::ArchNop as u32));
    }

    #[inline]
    pub unsafe fn switch(&self) -> i32 {
        self.start(false, false);
        let size: i32 = 4;
        let mut ops: [InstructionOperand; 4] =
            [self.immediate(1), self.immediate(2), self.immediate(3), self.immediate(4)];
        self.sequence.add_instruction(Instruction::make_with_output_count(
            self.main_zone(),
            ArchOpcode::ArchTableSwitch as u32,
            0,
            Ptr::null(),
            size as usize,
            ops.p().cast(),
            0,
            Ptr::null(),
        ));
        let pos = self.sequence.instructions().size().wrapping_sub(1) as i32;
        self.end();
        pos
    }

    #[inline]
    pub unsafe fn case(&self) -> RpoNumber {
        check_null!(self.current, c"(current_) == nullptr");
        self.start(false, false);
        check_not_null!(self.current, c"(current_) != nullptr");
        self.current.set_table_switch_target(true);
        self.rpo_number
    }

    #[inline]
    pub unsafe fn redundant_moves(&self) {
        self.start(false, false);
        self.sequence.add_instruction(Instruction::make(self.main_zone(), ArchOpcode::ArchNop as u32));
        let index = (self.sequence.instructions().size() as i32).wrapping_sub(1);
        self.add_gap_move(
            index,
            Ptr::to(&mut AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 13).base.base),
            Ptr::to(&mut AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 13).base.base),
        );
    }

    #[inline]
    pub unsafe fn non_redundant_moves(&self) {
        self.start(false, false);
        self.sequence.add_instruction(Instruction::make(self.main_zone(), ArchOpcode::ArchNop as u32));
        let index = (self.sequence.instructions().size() as i32).wrapping_sub(1);
        self.add_gap_move(
            index,
            Ptr::to(&mut ConstantOperand::new(11).base),
            Ptr::to(&mut AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 11).base.base),
        );
    }

    #[inline]
    pub unsafe fn jump_with_gap_move(&self, target: i32, id: i32) -> i32 {
        self.start(false, false);
        let mut ops: [InstructionOperand; 1] = [self.use_rpo(target)];
        self.sequence.add_instruction(Instruction::make_with_output_count(
            self.main_zone(),
            ArchOpcode::ArchJmp as u32,
            0,
            Ptr::null(),
            1,
            ops.p().cast(),
            0,
            Ptr::null(),
        ));
        let index = (self.sequence.instructions().size() as i32).wrapping_sub(1);
        let from = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, id).base.base;
        let to =
            AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, id.wrapping_add(1)).base.base;
        self.add_gap_move(index, from.p(), to.p());
        self.end();
        index
    }

    #[inline]
    pub unsafe fn other(&self) {
        self.start(false, false);
        self.sequence.add_instruction(Instruction::make(self.main_zone(), 155));
    }

    #[inline]
    pub unsafe fn end(&self) -> RpoNumber {
        self.start(false, false);
        let end = self.sequence.instructions().size() as i32;
        if self.current.code_start() == end {
            // Empty block.  Insert a nop.
            self.sequence.add_instruction(Instruction::make(self.main_zone(), ArchOpcode::ArchNop as u32));
        }
        self.sequence.end_block(self.current.rpo_number());
        self.m().current = Ptr::null();
        let rpo_number = self.rpo_number;
        self.m().rpo_number = RpoNumber::from_int(self.rpo_number.to_int().wrapping_add(1));
        rpo_number
    }

    #[inline]
    pub unsafe fn use_rpo(&self, num: i32) -> InstructionOperand {
        self.sequence.add_immediate(Ptr::to(&mut Constant::from_rpo_number(RpoNumber::from_int(num)))).base
    }

    #[inline]
    pub unsafe fn immediate(&self, num: i32) -> InstructionOperand {
        let mut t = rt::room!(Constant);
        self.sequence
            .add_immediate({
                t.construct(num);
                t.p()
            })
            .base
    }

    #[inline]
    pub unsafe fn start(&self, deferred: bool, deconstruct_frame: bool) {
        if self.current.is_null() {
            self.m().current = self.main_zone().make_instruction_block(
                self.main_zone(),
                self.rpo_number,
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                RpoNumber::invalid(),
                deferred,
                false,
            );
            if deconstruct_frame {
                self.current.mark_must_deconstruct_frame();
            }
            self.blocks.push_back_copy(self.current.p());
            self.sequence.start_block(self.rpo_number);
        }
    }

    #[inline]
    pub unsafe fn defer(&self) {
        check_null!(self.current, c"(current_) == nullptr");
        self.start(true, false);
    }

    #[inline]
    pub unsafe fn add_gap_move(&self, index: i32, from: Ptr<InstructionOperand>, to: Ptr<InstructionOperand>) {
        self.sequence
            .instruction_at(index)
            .get_or_create_parallel_move(GapPosition::START, self.main_zone())
            .add_move(from, to);
    }
}

impl rt::Destroy for TestCode {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestCode) { TestCode::destroy(&*this) }
}

pub unsafe fn verify_forwarding(code: Ptr<TestCode>, count: i32, expected: Ptr<i32>) {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(local_zone = Zone::construct(allocator, c"VerifyForwarding".p()));
    let mut result = ZoneVector::<RpoNumber>::new(local_zone);
    JumpThreading::compute_forwarding(local_zone, result.p(), code.sequence.p());
    check!(count == result.size() as i32, c"count == static_cast<int>(result.size())");
    for i in 0..count {
        check_eq!(
            *expected.offset(i as isize),
            result.index_mut(i as usize).to_int(),
            c"expected[i] == result[i].ToInt()"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwEmpty1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwEmpty1Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwEmpty1Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 3;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.end();
        verify_forwarding(code, block_count as i32, TEST_BODY_EXPECTED.p().cast());
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwEmpty1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    183,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                183,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                183,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwEmpty1Test>(
                    TestFactoryImpl::<JumpThreadingTestFwEmpty1Test>::new_jump_threading_test_fw_empty1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

impl JumpThreadingTestFwEmpty1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_EMPTY1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwEmpty1TestVtable {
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
pub struct JumpThreadingTestFwEmptyNTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwEmptyNTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwEmptyNTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 3;
        for i in 0..9i32 {
            rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
            // B0
            code.jump(1);
            // B1
            for _ in 0..i {
                code.nop();
            }
            code.jump(2);
            // B2
            code.end();
            verify_forwarding(
                code,
                block_count as i32,
                JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_BODY_EXPECTED.p().cast(),
            );
        }
    }
}

pub static JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_empty_n_test_test_info() {
    *JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwEmptyN".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    198,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                198,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                198,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwEmptyNTest>(
                    TestFactoryImpl::<JumpThreadingTestFwEmptyNTest>::new_jump_threading_test_fw_empty_n_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_EMPTY_N_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

impl JumpThreadingTestFwEmptyNTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_EMPTY_N_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwEmptyNTestVtable {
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
pub struct JumpThreadingTestFwNone1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwNone1Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwNone1Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 1;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_none1_test_test_info() {
    *JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwNone1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    216,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                216,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                216,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwNone1Test>(
                    TestFactoryImpl::<JumpThreadingTestFwNone1Test>::new_jump_threading_test_fw_none1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_NONE1_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 1]> = rt::Global::zeroed();

impl JumpThreadingTestFwNone1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_NONE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwNone1TestVtable {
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
pub struct JumpThreadingTestFwMoves1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwMoves1Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwMoves1Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 1;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.redundant_moves();
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves1_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwMoves1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    227,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                227,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                227,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwMoves1Test>(
                    TestFactoryImpl::<JumpThreadingTestFwMoves1Test>::new_jump_threading_test_fw_moves1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES1_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 1]> = rt::Global::zeroed();

impl JumpThreadingTestFwMoves1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_MOVES1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwMoves1TestVtable {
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
pub struct JumpThreadingTestFwMoves2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwMoves2Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwMoves2Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.redundant_moves();
        code.jump(1);
        // B1
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves2_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwMoves2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    239,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                239,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                239,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwMoves2Test>(
                    TestFactoryImpl::<JumpThreadingTestFwMoves2Test>::new_jump_threading_test_fw_moves2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES2_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwMoves2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_MOVES2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwMoves2TestVtable {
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
pub struct JumpThreadingTestFwMoves2bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwMoves2bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwMoves2bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.non_redundant_moves();
        code.jump(1);
        // B1
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves2b_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwMoves2b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    253,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                253,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                253,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwMoves2bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwMoves2bTest>::new_jump_threading_test_fw_moves2b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES2B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

impl JumpThreadingTestFwMoves2bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_MOVES2B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwMoves2bTestVtable {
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
pub struct JumpThreadingTestFwMoves3aTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwMoves3aTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwMoves3aTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump_with_gap_move(3, 10);
        // B1 (merge B1 into B0, because they have the same gap moves.)
        code.jump_with_gap_move(3, 10);
        // B2 (can not merge B2 into B0, because they have different gap moves.)
        code.jump_with_gap_move(3, 11);
        // B3
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves3a_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwMoves3a".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    267,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                267,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                267,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwMoves3aTest>(
                    TestFactoryImpl::<JumpThreadingTestFwMoves3aTest>::new_jump_threading_test_fw_moves3a_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES3A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 4]> = rt::Global::new([0, 0, 2, 3]);

impl JumpThreadingTestFwMoves3aTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_MOVES3A_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwMoves3aTestVtable {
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
pub struct JumpThreadingTestFwMoves3bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwMoves3bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwMoves3bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 7;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump_with_gap_move(6, 10);
        // B1
        code.jump(2);
        // B2
        code.jump(3);
        // B3
        code.jump_with_gap_move(6, 10);
        // B4
        code.jump(3);
        // B5
        code.jump(2);
        // B6
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_moves3b_test_test_info() {
    *JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwMoves3b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    284,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                284,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                284,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwMoves3bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwMoves3bTest>::new_jump_threading_test_fw_moves3b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_MOVES3B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 7]> =
    rt::Global::new([0, 0, 0, 0, 0, 0, 6]);

impl JumpThreadingTestFwMoves3bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_MOVES3B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwMoves3bTestVtable {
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
pub struct JumpThreadingTestFwOther2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwOther2Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwOther2Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.other();
        code.jump(1);
        // B1
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_other2_test_test_info() {
    *JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwOther2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    307,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                307,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                307,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwOther2Test>(
                    TestFactoryImpl::<JumpThreadingTestFwOther2Test>::new_jump_threading_test_fw_other2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_OTHER2_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

impl JumpThreadingTestFwOther2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_OTHER2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwOther2TestVtable {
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
pub struct JumpThreadingTestFwNone2aTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwNone2aTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwNone2aTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_none2a_test_test_info() {
    *JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwNone2a".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    321,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                321,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                321,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwNone2aTest>(
                    TestFactoryImpl::<JumpThreadingTestFwNone2aTest>::new_jump_threading_test_fw_none2a_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_NONE2A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwNone2aTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_NONE2A_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwNone2aTestVtable {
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
pub struct JumpThreadingTestFwNone2bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwNone2bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwNone2bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.end();
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_none2b_test_test_info() {
    *JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwNone2b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    334,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                334,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                334,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwNone2bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwNone2bTest>::new_jump_threading_test_fw_none2b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_NONE2B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwNone2bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_NONE2B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwNone2bTestVtable {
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
pub struct JumpThreadingTestFwLoop1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop1Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop1Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 1;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(0);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop1_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    347,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                347,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                347,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop1Test>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop1Test>::new_jump_threading_test_fw_loop1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP1_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 1]> = rt::Global::zeroed();

impl JumpThreadingTestFwLoop1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop1TestVtable {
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
pub struct JumpThreadingTestFwLoop2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop2Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop2Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(0);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    358,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                358,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                358,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop2Test>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2Test>::new_jump_threading_test_fw_loop2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::zeroed();

impl JumpThreadingTestFwLoop2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop2TestVtable {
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
pub struct JumpThreadingTestFwLoop3Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop3Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop3Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 3;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(0);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop3_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop3".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    371,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                371,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                371,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop3Test>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop3Test>::new_jump_threading_test_fw_loop3_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP3_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::zeroed();

impl JumpThreadingTestFwLoop3Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP3_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop3TestVtable {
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
pub struct JumpThreadingTestFwLoop1bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop1bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop1bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(1);
        verify_forwarding(code, 2, JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop1b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop1b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    386,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                386,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                386,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop1bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop1bTest>::new_jump_threading_test_fw_loop1b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP1B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([1, 1]);

impl JumpThreadingTestFwLoop1bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP1B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop1bTestVtable {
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
pub struct JumpThreadingTestFwLoop2bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop2bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop2bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 3;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(1);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop2b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    399,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                399,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                399,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop2bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2bTest>::new_jump_threading_test_fw_loop2b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 3]> = rt::Global::new([1, 1, 1]);

impl JumpThreadingTestFwLoop2bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP2B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop2bTestVtable {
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
pub struct JumpThreadingTestFwLoop3bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop3bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop3bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(3);
        // B3
        code.jump(1);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop3b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop3b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    414,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                414,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                414,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop3bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop3bTest>::new_jump_threading_test_fw_loop3b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP3B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 4]> = rt::Global::new([1, 1, 1, 1]);

impl JumpThreadingTestFwLoop3bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP3B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop3bTestVtable {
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
pub struct JumpThreadingTestFwLoop2_1aTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop2_1aTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop2_1aTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 5;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(3);
        // B3
        code.jump(1);
        // B4
        code.jump(2);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1a_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop2_1a".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    431,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                431,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                431,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop2_1aTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1aTest>::new_jump_threading_test_fw_loop2_1a_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([1, 1, 1, 1, 1]);

impl JumpThreadingTestFwLoop2_1aTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1A_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwLoop2_1aTestVtable {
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
pub struct JumpThreadingTestFwLoop2_1bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop2_1bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop2_1bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 5;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(4);
        // B3
        code.jump(1);
        // B4
        code.jump(2);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop2_1b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    450,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                450,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                450,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop2_1bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1bTest>::new_jump_threading_test_fw_loop2_1b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([2, 2, 2, 2, 2]);

impl JumpThreadingTestFwLoop2_1bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwLoop2_1bTestVtable {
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
pub struct JumpThreadingTestFwLoop2_1cTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop2_1cTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop2_1cTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 5;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(4);
        // B3
        code.jump(2);
        // B4
        code.jump(1);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1c_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop2_1c".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    469,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                469,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                469,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop2_1cTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1cTest>::new_jump_threading_test_fw_loop2_1c_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([1, 1, 1, 1, 1]);

impl JumpThreadingTestFwLoop2_1cTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1C_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwLoop2_1cTestVtable {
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
pub struct JumpThreadingTestFwLoop2_1dTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop2_1dTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop2_1dTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 5;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(1);
        // B3
        code.jump(1);
        // B4
        code.jump(1);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop2_1d_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop2_1d".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    488,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                488,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                488,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop2_1dTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop2_1dTest>::new_jump_threading_test_fw_loop2_1d_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 5]> =
    rt::Global::new([1, 1, 1, 1, 1]);

impl JumpThreadingTestFwLoop2_1dTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP2_1D_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwLoop2_1dTestVtable {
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
pub struct JumpThreadingTestFwLoop3_1aTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop3_1aTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop3_1aTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 6;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(1);
        // B1
        code.jump(2);
        // B2
        code.jump(3);
        // B3
        code.jump(2);
        // B4
        code.jump(1);
        // B5
        code.jump(0);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop3_1a_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop3_1a".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    507,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                507,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                507,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop3_1aTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop3_1aTest>::new_jump_threading_test_fw_loop3_1a_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 6]> =
    rt::Global::new([2, 2, 2, 2, 2, 2]);

impl JumpThreadingTestFwLoop3_1aTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP3_1A_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwLoop3_1aTestVtable {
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
pub struct JumpThreadingTestFwLoop4aTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop4aTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop4aTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 2;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump_with_gap_move(1, 10);
        // B1
        code.jump_with_gap_move(0, 10);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop4a_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop4a".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    528,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                528,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                528,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop4aTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop4aTest>::new_jump_threading_test_fw_loop4a_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP4A_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 2]> = rt::Global::new([0, 1]);

impl JumpThreadingTestFwLoop4aTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP4A_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop4aTestVtable {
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
pub struct JumpThreadingTestFwLoop4bTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwLoop4bTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwLoop4bTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.jump(3);
        // B1
        code.jump_with_gap_move(2, 10);
        // B2
        code.jump(0);
        // B3
        code.jump_with_gap_move(2, 10);
        verify_forwarding(code, block_count as i32, JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_BODY_EXPECTED.p().cast());
    }
}

pub static JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_loop4b_test_test_info() {
    *JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwLoop4b".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    541,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                541,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                541,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwLoop4bTest>(
                    TestFactoryImpl::<JumpThreadingTestFwLoop4bTest>::new_jump_threading_test_fw_loop4b_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static JUMP_THREADING_TEST_FW_LOOP4B_TEST_TEST_BODY_EXPECTED: rt::Global<[i32; 4]> = rt::Global::new([3, 3, 3, 3]);

impl JumpThreadingTestFwLoop4bTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_LOOP4B_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestFwLoop4bTestVtable {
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
pub struct JumpThreadingTestFwDiamondsTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwDiamondsTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwDiamondsTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        for i in 0..2i32 {
            for j in 0..2i32 {
                rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
                // B0
                code.branch(1, 2);
                // B1
                if i != 0 {
                    code.other();
                }
                code.jump(3);
                // B2
                if j != 0 {
                    code.other();
                }
                code.jump(3);
                // B3
                code.end();
                let mut expected: [i32; 4] = [0, if i != 0 { 1 } else { 3 }, if j != 0 { 2 } else { 3 }, 3];
                verify_forwarding(code, block_count as i32, expected.p().cast());
            }
        }
    }
}

pub static JUMP_THREADING_TEST_FW_DIAMONDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_diamonds_test_test_info() {
    *JUMP_THREADING_TEST_FW_DIAMONDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwDiamonds".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    558,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                558,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                558,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwDiamondsTest>(
                    TestFactoryImpl::<JumpThreadingTestFwDiamondsTest>::new_jump_threading_test_fw_diamonds_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JumpThreadingTestFwDiamondsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_DIAMONDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwDiamondsTestVtable {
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
pub struct JumpThreadingTestFwDiamonds2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwDiamonds2Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwDiamonds2Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 5;
        for i in 0..2i32 {
            for j in 0..2i32 {
                for k in 0..2i32 {
                    rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
                    // B0
                    code.branch(1, 2);
                    // B1
                    if i != 0 {
                        code.other();
                    }
                    code.jump(3);
                    // B2
                    if j != 0 {
                        code.other();
                    }
                    code.jump(3);
                    // B3
                    if k != 0 {
                        code.non_redundant_moves();
                    }
                    code.jump(4);
                    // B4
                    code.end();
                    let merge: i32 = if k != 0 { 3 } else { 4 };
                    let mut expected: [i32; 5] =
                        [0, if i != 0 { 1 } else { merge }, if j != 0 { 2 } else { merge }, merge, 4];
                    verify_forwarding(code, block_count as i32, expected.p().cast());
                }
            }
        }
    }
}

pub static JUMP_THREADING_TEST_FW_DIAMONDS2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_diamonds2_test_test_info() {
    *JUMP_THREADING_TEST_FW_DIAMONDS2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FwDiamonds2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    581,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                581,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                581,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwDiamonds2Test>(
                    TestFactoryImpl::<JumpThreadingTestFwDiamonds2Test>::new_jump_threading_test_fw_diamonds2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JumpThreadingTestFwDiamonds2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_DIAMONDS2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwDiamonds2TestVtable {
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
pub struct JumpThreadingTestFwDoubleDiamondsTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwDoubleDiamondsTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwDoubleDiamondsTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 7;
        for i in 0..2i32 {
            for j in 0..2i32 {
                for x in 0..2i32 {
                    for y in 0..2i32 {
                        rt::object!(
                            code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count)
                        );
                        // B0
                        code.branch(1, 2);
                        // B1
                        if i != 0 {
                            code.other();
                        }
                        code.jump(3);
                        // B2
                        if j != 0 {
                            code.other();
                        }
                        code.jump(3);
                        // B3
                        code.branch(4, 5);
                        // B4
                        if x != 0 {
                            code.other();
                        }
                        code.jump(6);
                        // B5
                        if y != 0 {
                            code.other();
                        }
                        code.jump(6);
                        // B6
                        code.end();
                        let mut expected: [i32; 7] = [
                            0,
                            if i != 0 { 1 } else { 3 },
                            if j != 0 { 2 } else { 3 },
                            3,
                            if x != 0 { 4 } else { 6 },
                            if y != 0 { 5 } else { 6 },
                            6,
                        ];
                        verify_forwarding(code, block_count as i32, expected.p().cast());
                    }
                }
            }
        }
    }
}

pub static JUMP_THREADING_TEST_FW_DOUBLE_DIAMONDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_double_diamonds_test_test_info() {
    *JUMP_THREADING_TEST_FW_DOUBLE_DIAMONDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"FwDoubleDiamonds".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 609)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 609), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 609), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwDoubleDiamondsTest>(TestFactoryImpl::<JumpThreadingTestFwDoubleDiamondsTest>::new_jump_threading_test_fw_double_diamonds_test())).0).release().cast())
    };
}

impl JumpThreadingTestFwDoubleDiamondsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_DOUBLE_DIAMONDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwDoubleDiamondsTestVtable {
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

pub unsafe fn run_permutations_recursive<const SIZE: i32, const N: usize>(
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
    outer: Ptr<i32>,
    start: i32,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    let mut permutation = rt::room::<[i32; N]>();
    for i in 0..SIZE {
        *permutation.p().cast::<i32>().offset(i as isize).m() = *outer.offset(i as isize);
    }
    let count: i32 = SIZE.wrapping_sub(start);
    if count == 0 {
        rt::known(run)(isolate.raw(), zone.raw(), permutation.p().raw() as *mut i32, SIZE);
        return;
    }
    for i in start..SIZE {
        *permutation.p().cast::<i32>().offset(start as isize).m() = *outer.offset(i as isize);
        *permutation.p().cast::<i32>().offset(i as isize).m() = *outer.offset(start as isize);
        run_permutations_recursive::<SIZE, N>(isolate, zone, permutation.p().cast(), start.wrapping_add(1), run);
        *permutation.p().cast::<i32>().offset(i as isize).m() = *outer.offset(i as isize);
        *permutation.p().cast::<i32>().offset(start as isize).m() = *outer.offset(start as isize);
    }
}

pub unsafe fn run_permutations_recursive_5(
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
    outer: Ptr<i32>,
    start: i32,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    rt::local!(permutation, [i32; 5]);
    for i in 0..5i32 {
        *permutation.cast::<i32>().offset(i as isize).m() = *outer.offset(i as isize);
    }
    let count: i32 = 5i32.wrapping_sub(start);
    if count == 0 {
        rt::known(run)(isolate.raw(), zone.raw(), permutation.raw() as *mut i32, 5);
        return;
    }
    for i in start..5 {
        *permutation.cast::<i32>().offset(start as isize).m() = *outer.offset(i as isize);
        *permutation.cast::<i32>().offset(i as isize).m() = *outer.offset(start as isize);
        run_permutations_recursive_5(isolate, zone, permutation.cast(), start.wrapping_add(1), run);
        *permutation.cast::<i32>().offset(i as isize).m() = *outer.offset(i as isize);
        *permutation.cast::<i32>().offset(start as isize).m() = *outer.offset(start as isize);
    }
}

pub unsafe fn run_all_permutations<const SIZE: i32, const N: usize>(
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    let mut permutation = rt::room::<[i32; N]>();
    for i in 0..SIZE {
        *permutation.p().cast::<i32>().offset(i as isize).m() = i;
    }
    run_permutations_recursive::<SIZE, N>(isolate, zone, permutation.p().cast(), 0, run);
}

pub unsafe fn run_all_permutations_5(
    isolate: Ptr<Isolate>,
    zone: Ptr<Zone>,
    run: Option<unsafe fn(*mut Isolate, *mut Zone, *mut i32, i32)>,
) {
    rt::local!(permutation, [i32; 5]);
    for i in 0..5i32 {
        *permutation.cast::<i32>().offset(i as isize).m() = i;
    }
    run_permutations_recursive_5(isolate, zone, permutation.cast(), 0, run);
}

pub unsafe fn print_permutation(permutation: Ptr<i32>, size: i32) {
    rt::printf(c"{ ".p(), rt::va!());
    for i in 0..size {
        if i > 0 {
            rt::printf(c", ".p(), rt::va!());
        }
        rt::printf(c"%d".p(), rt::va!(*permutation.offset(i as isize)));
    }
    rt::printf(c" }\n".p(), rt::va!());
}

pub unsafe fn find(x: i32, permutation: Ptr<i32>, size: i32) -> i32 {
    for i in 0..size {
        if *permutation.offset(i as isize) == x {
            return i;
        }
    }
    size
}

pub unsafe fn run_permuted_chain(isolate: Ptr<Isolate>, zone: Ptr<Zone>, permutation: Ptr<i32>, size: i32) {
    let block_count = size.wrapping_add(2);
    rt::object!(code = TestCode::construct(isolate, zone, block_count as usize));
    let mut cur: i32 = -1;
    for i in 0..size {
        code.jump(find(cur.wrapping_add(1), permutation, size).wrapping_add(1));
        cur = *permutation.offset(i as isize);
    }
    code.jump(find(cur.wrapping_add(1), permutation, size).wrapping_add(1));
    code.end();
    let mut expected: [i32; 7] = [
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
        size.wrapping_add(1),
    ];
    verify_forwarding(code, block_count, expected.p().cast());
}

pub unsafe fn run_permuted_chain_plain(p0: *mut Isolate, p1: *mut Zone, p2: *mut i32, p3: i32) {
    run_permuted_chain(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwPermutedChainTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwPermutedChainTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwPermutedChainTest {
    pub unsafe fn test_body(&self) {
        run_all_permutations::<3, 3>(TestWithIsolate::i_isolate(self), self.zone(), Some(run_permuted_chain_plain));
        run_all_permutations::<4, 4>(TestWithIsolate::i_isolate(self), self.zone(), Some(run_permuted_chain_plain));
        run_all_permutations_5(TestWithIsolate::i_isolate(self), self.zone(), Some(run_permuted_chain_plain));
    }
}

pub static JUMP_THREADING_TEST_FW_PERMUTED_CHAIN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_permuted_chain_test_test_info() {
    *JUMP_THREADING_TEST_FW_PERMUTED_CHAIN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"FwPermuted_chain".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 704)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 704), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 704), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwPermutedChainTest>(TestFactoryImpl::<JumpThreadingTestFwPermutedChainTest>::new_jump_threading_test_fw_permuted_chain_test())).0).release().cast())
    };
}

impl JumpThreadingTestFwPermutedChainTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_PERMUTED_CHAIN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwPermutedChainTestVtable {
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

pub unsafe fn run_permuted_diamond(isolate: Ptr<Isolate>, zone: Ptr<Zone>, permutation: Ptr<i32>, size: i32) {
    let block_count: usize = 6;
    rt::object!(code = TestCode::construct(isolate, zone, block_count));
    let br: i32 = 1i32.wrapping_add(find(0, permutation, size));
    code.jump(br);
    for i in 0..size {
        match *permutation.offset(i as isize) {
            0 => {
                code.branch(
                    1i32.wrapping_add(find(1, permutation, size)),
                    1i32.wrapping_add(find(2, permutation, size)),
                );
            }
            1 => {
                code.jump(1i32.wrapping_add(find(3, permutation, size)));
            }
            2 => {
                code.jump(1i32.wrapping_add(find(3, permutation, size)));
            }
            3 => {
                code.jump(5);
            }
            _ => {}
        }
    }
    code.end();
    let mut expected: [i32; 6] = [br, 5, 5, 5, 5, 5];
    *expected.p().cast::<i32>().offset(br as isize).m() = br;
    verify_forwarding(code, block_count as i32, expected.p().cast());
}

pub unsafe fn run_permuted_diamond_plain(p0: *mut Isolate, p1: *mut Zone, p2: *mut i32, p3: i32) {
    run_permuted_diamond(Ptr::new(p0), Ptr::new(p1), Ptr::new(p2), p3)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestFwPermutedDiamondTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestFwPermutedDiamondTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestFwPermutedDiamondTest {
    pub unsafe fn test_body(&self) {
        run_all_permutations::<4, 4>(TestWithIsolate::i_isolate(self), self.zone(), Some(run_permuted_diamond_plain));
    }
}

pub static JUMP_THREADING_TEST_FW_PERMUTED_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_fw_permuted_diamond_test_test_info() {
    *JUMP_THREADING_TEST_FW_PERMUTED_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"FwPermuted_diamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 740)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 740), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 740), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestFwPermutedDiamondTest>(TestFactoryImpl::<JumpThreadingTestFwPermutedDiamondTest>::new_jump_threading_test_fw_permuted_diamond_test())).0).release().cast())
    };
}

impl JumpThreadingTestFwPermutedDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JUMP_THREADING_TEST_FW_PERMUTED_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestFwPermutedDiamondTestVtable {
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

pub unsafe fn apply_forwarding(code: Ptr<TestCode>, size: i32, forward: Ptr<i32>) {
    code.sequence.recompute_assembly_order_for_testing();
    let vector = ZoneVector::<RpoNumber>::new(code.main_zone());
    for i in 0..size {
        vector.push_back(Ptr::to(&mut RpoNumber::from_int(*forward.offset(i as isize))));
    }
    JumpThreading::apply_forwarding(code.main_zone(), vector.p(), code.sequence.p());
}

pub unsafe fn check_jump(code: Ptr<TestCode>, pos: i32, target: i32) {
    let instr = code.sequence.instruction_at(pos);
    let _cmp = matches!(instr.arch_opcode(), ArchOpcode::ArchJmp);
    rt::check!(_cmp, v8_fatal, c"kArchJmp == instr->arch_opcode()");
    check_eq!(1, instr.input_count() as i32, c"1 == static_cast<int>(instr->InputCount())");
    check_eq!(0, instr.output_count() as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, instr.temp_count() as i32, c"0 == static_cast<int>(instr->TempCount())");
    check_eq!(
        target,
        code.sequence.input_rpo(instr, 0).to_int(),
        c"target == code->sequence_.InputRpo(instr, 0).ToInt()"
    );
}

pub unsafe fn check_ret(code: Ptr<TestCode>, pos: i32) {
    let instr = code.sequence.instruction_at(pos);
    let _cmp = matches!(instr.arch_opcode(), ArchOpcode::ArchRet);
    rt::check!(_cmp, v8_fatal, c"kArchRet == instr->arch_opcode()");
    check_eq!(1, instr.input_count() as i32, c"1 == static_cast<int>(instr->InputCount())");
    check_eq!(0, instr.output_count() as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, instr.temp_count() as i32, c"0 == static_cast<int>(instr->TempCount())");
}

pub unsafe fn check_nop(code: Ptr<TestCode>, pos: i32) {
    let instr = code.sequence.instruction_at(pos);
    let _cmp = matches!(instr.arch_opcode(), ArchOpcode::ArchNop);
    rt::check!(_cmp, v8_fatal, c"kArchNop == instr->arch_opcode()");
    check_eq!(0, instr.input_count() as i32, c"0 == static_cast<int>(instr->InputCount())");
    check_eq!(0, instr.output_count() as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, instr.temp_count() as i32, c"0 == static_cast<int>(instr->TempCount())");
}

pub unsafe fn check_branch(code: Ptr<TestCode>, pos: i32, t1: i32, t2: i32) {
    let instr = code.sequence.instruction_at(pos);
    check_eq!(2, instr.input_count() as i32, c"2 == static_cast<int>(instr->InputCount())");
    check_eq!(0, instr.output_count() as i32, c"0 == static_cast<int>(instr->OutputCount())");
    check_eq!(0, instr.temp_count() as i32, c"0 == static_cast<int>(instr->TempCount())");
    check_eq!(t1, code.sequence.input_rpo(instr, 0).to_int(), c"t1 == code->sequence_.InputRpo(instr, 0).ToInt()");
    check_eq!(t2, code.sequence.input_rpo(instr, 1).to_int(), c"t2 == code->sequence_.InputRpo(instr, 1).ToInt()");
}

pub unsafe fn check_block_switch_target(code: Ptr<TestCode>, rpo: RpoNumber, expect_switch_target: bool) {
    check_eq!(
        code.sequence.instruction_block_at_mut(rpo).is_table_switch_target(),
        expect_switch_target,
        c"code->sequence_.InstructionBlockAt(rpo)->IsTableSwitchTarget() == expect_switch_target"
    );
}

pub unsafe fn check_assembly_order(code: Ptr<TestCode>, size: i32, expected: Ptr<i32>) {
    let mut i: i32 = 0;
    let range = code.sequence.instruction_blocks();
    for block in rt::values(range.begin(), range.end()) {
        let _cmp = *expected.offset(i as isize) == block.ao_number().to_int();
        i = i.wrapping_add(1);
        rt::check!(_cmp, v8_fatal, c"expected[i++] == block->ao_number().ToInt()");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JumpThreadingTestRewire1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewire1Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewire1Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 3;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        let j1 = code.jump(1);
        // B1
        let j2 = code.jump(2);
        // B2
        code.end();
        apply_forwarding(code, block_count as i32, TEST_BODY_FORWARD.p().cast());
        check_jump(code, j1, 2);
        check_nop(code, j2);
        check_assembly_order(code, block_count as i32, TEST_BODY_ASSEMBLY.p().cast());
    }
}

pub static JUMP_THREADING_TEST_REWIRE1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire1_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Rewire1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    800,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                800,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                800,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewire1Test>(
                    TestFactoryImpl::<JumpThreadingTestRewire1Test>::new_jump_threading_test_rewire1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

pub static TEST_BODY_FORWARD: rt::Global<[i32; 3]> = rt::Global::new([2, 2, 2]);

pub static TEST_BODY_ASSEMBLY: rt::Global<[i32; 3]> = rt::Global::new([0, 1, 1]);

impl JumpThreadingTestRewire1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestRewire1TestVtable {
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
pub struct JumpThreadingTestRewire1DeferredTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewire1DeferredTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewire1DeferredTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        let j1 = code.jump(1);
        // B1
        let j2 = code.jump(2);
        // B2
        code.defer();
        let j3 = code.jump(3);
        // B3
        code.return_(0, false, false);
        apply_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_FORWARD.p().cast(),
        );
        check_jump(code, j1, 3);
        check_nop(code, j2);
        check_nop(code, j3);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_ASSEMBLY.p().cast(),
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire1_deferred_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"Rewire1_deferred".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 820)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 820), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 820), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewire1DeferredTest>(TestFactoryImpl::<JumpThreadingTestRewire1DeferredTest>::new_jump_threading_test_rewire1_deferred_test())).0).release().cast())
    };
}

pub static JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_FORWARD: rt::Global<[i32; 4]> =
    rt::Global::new([3, 3, 3, 3]);

pub static JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 1]);

impl JumpThreadingTestRewire1DeferredTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE1_DEFERRED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewire1DeferredTestVtable {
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
pub struct JumpThreadingTestRewire2DeferredTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewire2DeferredTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewire2DeferredTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.other();
        let j1 = code.jump(1);
        // B1
        code.defer();
        code.jump(2);
        // B2
        code.defer();
        let j2 = code.jump(3);
        // B3
        code.end();
        apply_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_FORWARD.p().cast(),
        );
        check_jump(code, j1, 1);
        check_jump(code, j2, 3);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_ASSEMBLY.p().cast(),
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire2_deferred_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"Rewire2_deferred".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 844)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 844), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 844), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewire2DeferredTest>(TestFactoryImpl::<JumpThreadingTestRewire2DeferredTest>::new_jump_threading_test_rewire2_deferred_test())).0).release().cast())
    };
}

pub static JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_FORWARD: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 3]);

pub static JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 2, 3, 1]);

impl JumpThreadingTestRewire2DeferredTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE2_DEFERRED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewire2DeferredTestVtable {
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
pub struct JumpThreadingTestRewireDeferredDiamondTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewireDeferredDiamondTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewireDeferredDiamondTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        let b1 = code.branch(1, 2);
        // B1
        code.jump(3);
        // B2
        code.defer();
        let j1 = code.jump(3);
        // B3
        code.return_(0, false, false);
        verify_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_FORWARD.p().cast(),
        );
        apply_forwarding(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_FORWARD.p().cast(),
        );
        check_branch(code, b1, 3, 3);
        check_nop(code, j1);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_ASSEMBLY.p().cast(),
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_deferred_diamond_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"Rewire_deferred_diamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 869)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 869), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 869), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewireDeferredDiamondTest>(TestFactoryImpl::<JumpThreadingTestRewireDeferredDiamondTest>::new_jump_threading_test_rewire_deferred_diamond_test())).0).release().cast())
    };
}

pub static JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_FORWARD: rt::Global<[i32; 4]> =
    rt::Global::new([0, 3, 3, 3]);

pub static JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 2, 1]);

impl JumpThreadingTestRewireDeferredDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE_DEFERRED_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewireDeferredDiamondTestVtable {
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
pub struct JumpThreadingTestRewireDiamondTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewireDiamondTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewireDiamondTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 5;
        for i in 0..2i32 {
            for j in 0..2i32 {
                rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
                // B0
                let j1 = code.jump(1);
                // B1
                let b1 = code.branch(2, 3);
                // B2
                let j2 = code.jump(4);
                // B3
                let j3 = code.jump(4);
                // B5
                code.end();
                let mut forward: [i32; 5] = [0, 1, if i != 0 { 4 } else { 2 }, if j != 0 { 4 } else { 3 }, 4];
                apply_forwarding(code, block_count as i32, forward.p().cast());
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
                        let p = assembly.p().cast::<i32>().offset(k as isize);
                        *p.m() = (*p).wrapping_sub(1);
                    }
                }
                if j != 0 {
                    for k in 4..5i32 {
                        let p = assembly.p().cast::<i32>().offset(k as isize);
                        *p.m() = (*p).wrapping_sub(1);
                    }
                }
                check_assembly_order(code, block_count as i32, assembly.p().cast());
            }
        }
    }
}

pub static JUMP_THREADING_TEST_REWIRE_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_diamond_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Rewire_diamond".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    893,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                893,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                893,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewireDiamondTest>(
                    TestFactoryImpl::<JumpThreadingTestRewireDiamondTest>::new_jump_threading_test_rewire_diamond_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JumpThreadingTestRewireDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewireDiamondTestVtable {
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
pub struct JumpThreadingTestRewireRetTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewireRetTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewireRetTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.branch(1, 2);
        // B1
        let j1 = code.return_(0, false, false);
        // B2
        let j2 = code.return_(0, false, false);
        // B3
        code.end();
        let mut forward: [i32; 4] = [0, 1, 1, 3];
        verify_forwarding(code, 4, forward.p().cast());
        apply_forwarding(code, 4, forward.p().cast());
        check_ret(code, j1);
        check_nop(code, j2);
    }
}

pub static JUMP_THREADING_TEST_REWIRE_RET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_ret_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_RET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RewireRet".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    936,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                936,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                936,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewireRetTest>(
                    TestFactoryImpl::<JumpThreadingTestRewireRetTest>::new_jump_threading_test_rewire_ret_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JumpThreadingTestRewireRetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE_RET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
        type_info: ptr::null(),
        slots: JumpThreadingTestRewireRetTestVtable {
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
pub struct JumpThreadingTestRewireRet1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewireRet1Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewireRet1Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.branch(1, 2);
        // B1
        let j1 = code.return_(0, false, false);
        // B2
        let j2 = code.return_(0, true, true);
        // B3
        code.end();
        let mut forward: [i32; 4] = [0, 1, 2, 3];
        verify_forwarding(code, block_count as i32, forward.p().cast());
        apply_forwarding(code, block_count as i32, forward.p().cast());
        check_ret(code, j1);
        check_ret(code, j2);
    }
}

pub static JUMP_THREADING_TEST_REWIRE_RET1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_ret1_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_RET1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RewireRet1".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    957,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                957,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                957,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewireRet1Test>(
                    TestFactoryImpl::<JumpThreadingTestRewireRet1Test>::new_jump_threading_test_rewire_ret1_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JumpThreadingTestRewireRet1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE_RET1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewireRet1TestVtable {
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
pub struct JumpThreadingTestRewireRet2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewireRet2Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewireRet2Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.branch(1, 2);
        // B1
        let j1 = code.return_(0, true, true);
        // B2
        let j2 = code.return_(0, true, true);
        // B3
        code.end();
        let mut forward: [i32; 4] = [0, 1, 1, 3];
        verify_forwarding(code, block_count as i32, forward.p().cast());
        apply_forwarding(code, block_count as i32, forward.p().cast());
        check_ret(code, j1);
        check_nop(code, j2);
    }
}

pub static JUMP_THREADING_TEST_REWIRE_RET2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_ret2_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_RET2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RewireRet2".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    978,
                ))
                .0,
            ),
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                978,
            ),
            SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/jump-threading-unittest.cc".p(),
                978,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewireRet2Test>(
                    TestFactoryImpl::<JumpThreadingTestRewireRet2Test>::new_jump_threading_test_rewire_ret2_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl JumpThreadingTestRewireRet2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE_RET2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewireRet2TestVtable {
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
pub struct JumpThreadingTestDifferentSizeRetTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestDifferentSizeRetTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestDifferentSizeRetTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.branch(1, 2);
        // B1
        let j1 = code.return_(0, false, false);
        // B2
        let j2 = code.return_(1, false, false);
        // B3
        code.end();
        let mut forward: [i32; 4] = [0, 1, 2, 3];
        verify_forwarding(code, block_count as i32, forward.p().cast());
        apply_forwarding(code, block_count as i32, forward.p().cast());
        check_ret(code, j1);
        check_ret(code, j2);
    }
}

pub static JUMP_THREADING_TEST_DIFFERENT_SIZE_RET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_different_size_ret_test_test_info() {
    *JUMP_THREADING_TEST_DIFFERENT_SIZE_RET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"DifferentSizeRet".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 999)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 999), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 999), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestDifferentSizeRetTest>(TestFactoryImpl::<JumpThreadingTestDifferentSizeRetTest>::new_jump_threading_test_different_size_ret_test())).0).release().cast())
    };
}

impl JumpThreadingTestDifferentSizeRetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JUMP_THREADING_TEST_DIFFERENT_SIZE_RET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestDifferentSizeRetTestVtable {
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
pub struct JumpThreadingTestRewireGapJump1Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewireGapJump1Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewireGapJump1Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 4;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        let j1 = code.jump_with_gap_move(3, 10);
        // B1
        let j2 = code.jump_with_gap_move(3, 10);
        // B2
        let j3 = code.jump_with_gap_move(3, 10);
        // B3
        code.end();
        let mut forward: [i32; 4] = [0, 0, 0, 3];
        verify_forwarding(code, block_count as i32, forward.p().cast());
        apply_forwarding(code, block_count as i32, forward.p().cast());
        check_jump(code, j1, 3);
        check_nop(code, j2);
        check_nop(code, j3);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_BODY_ASSEMBLY.p().cast(),
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_gap_jump1_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"RewireGapJump1".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1020)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 1020), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 1020), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewireGapJump1Test>(TestFactoryImpl::<JumpThreadingTestRewireGapJump1Test>::new_jump_threading_test_rewire_gap_jump1_test())).0).release().cast())
    };
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 4]> =
    rt::Global::new([0, 1, 1, 1]);

impl JumpThreadingTestRewireGapJump1Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE_GAP_JUMP1_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewireGapJump1TestVtable {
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
pub struct JumpThreadingTestRewireGapJump2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestRewireGapJump2Test, base: TestWithIsolateAndZone);

impl JumpThreadingTestRewireGapJump2Test {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 6;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        let j1 = code.jump_with_gap_move(4, 10);
        // B1
        let j2 = code.jump_with_gap_move(4, 10);
        // B2
        code.other();
        let j3 = code.jump(3);
        // B3
        let j4 = code.jump(1);
        // B4
        let j5 = code.jump(5);
        // B5
        code.end();
        let mut forward: [i32; 6] = [0, 0, 2, 0, 5, 5];
        verify_forwarding(code, block_count as i32, forward.p().cast());
        apply_forwarding(code, block_count as i32, forward.p().cast());
        check_jump(code, j1, 5);
        check_nop(code, j2);
        check_jump(code, j3, 0);
        check_nop(code, j4);
        check_nop(code, j5);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_BODY_ASSEMBLY.p().cast(),
        );
    }
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_rewire_gap_jump2_test_test_info() {
    *JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"RewireGapJump2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1044)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 1044), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 1044), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestRewireGapJump2Test>(TestFactoryImpl::<JumpThreadingTestRewireGapJump2Test>::new_jump_threading_test_rewire_gap_jump2_test())).0).release().cast())
    };
}

pub static JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 6]> =
    rt::Global::new([0, 1, 1, 2, 2, 2]);

impl JumpThreadingTestRewireGapJump2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(JUMP_THREADING_TEST_REWIRE_GAP_JUMP2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestRewireGapJump2TestVtable {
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
pub struct JumpThreadingTestPropagateSwitchTargetTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(JumpThreadingTestPropagateSwitchTargetTest, base: TestWithIsolateAndZone);

impl JumpThreadingTestPropagateSwitchTargetTest {
    pub unsafe fn test_body(&self) {
        let block_count: usize = 6;
        rt::object!(code = TestCode::construct(TestWithIsolate::i_isolate(self), self.zone(), block_count));
        // B0
        code.switch();
        // B1
        let b1 = code.case();
        let j1 = code.jump(5);
        // B2
        let b2 = code.case();
        let j2 = code.jump(5);
        // B3
        let b3 = code.case();
        let j3 = code.jump(5);
        // B4
        let b4 = code.case();
        let j4 = code.jump(5);
        // B5
        let b5 = code.end();
        // All cases should forward to the end B5 block and be turned into nops.

        let mut forward: [i32; 6] = [0, 5, 5, 5, 5, 5];
        verify_forwarding(code, block_count as i32, forward.p().cast());
        apply_forwarding(code, block_count as i32, forward.p().cast());
        check_nop(code, j1);
        check_nop(code, j2);
        check_nop(code, j3);
        check_nop(code, j4);
        check_assembly_order(
            code,
            block_count as i32,
            JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_BODY_ASSEMBLY.p().cast(),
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

pub static JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_jump_threading_test_propagate_switch_target_test_test_info() {
    *JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"JumpThreadingTest".p(), rt::zeroed!(allocator<i8>))).0), c"PropagateSwitchTarget".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 1075)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 1075), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/jump-threading-unittest.cc".p(), 1075), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrJumpThreadingTestPropagateSwitchTargetTest>(TestFactoryImpl::<JumpThreadingTestPropagateSwitchTargetTest>::new_jump_threading_test_propagate_switch_target_test())).0).release().cast())
    };
}

pub static JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_TEST_BODY_ASSEMBLY: rt::Global<[i32; 6]> =
    rt::Global::new([0, 1, 1, 1, 1, 1]);

impl JumpThreadingTestPropagateSwitchTargetTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(JUMP_THREADING_TEST_PROPAGATE_SWITCH_TARGET_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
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
    type_info: ptr::null(),
    slots: JumpThreadingTestPropagateSwitchTargetTestVtable {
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
