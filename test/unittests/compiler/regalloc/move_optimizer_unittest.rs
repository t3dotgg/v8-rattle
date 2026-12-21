// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/move-optimizer-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrMoveOptimizerTestClobberedDestinationsAreEliminatedTest,
    UniquePtrMoveOptimizerTestClobberedFPDestinationsAreEliminatedTest,
    UniquePtrMoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest,
    UniquePtrMoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest,
    UniquePtrMoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest,
    UniquePtrMoveOptimizerTestGapsCanMoveOverInstructionTest, UniquePtrMoveOptimizerTestGroupsExpensiveConstantsTest,
    UniquePtrMoveOptimizerTestKeepsCheapConstantsIndependentTest,
    UniquePtrMoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest,
    UniquePtrMoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest,
    UniquePtrMoveOptimizerTestRemovesRedundantTest, UniquePtrMoveOptimizerTestSimpleMergeCycleTest,
    UniquePtrMoveOptimizerTestSimpleMergeTest, UniquePtrMoveOptimizerTestSplitsConstantsTest,
    UniquePtrMoveOptimizerTestSubsetMovesMergeTest,
    UniquePtrMoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest, allocator, make_unique,
};
use crate::lib::ostream::{shl, shl_3};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_eq_2, unreachable, v8_fatal};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::AliasingKind;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, GapPosition, Instruction, InstructionOperand, LocationKind,
    ParallelMove,
};
use crate::src::compiler::backend::move_optimizer::MoveOptimizer;
use crate::src::compiler::backend::register_allocator_verifier::{BlockAssessments, FinalAssessment};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest, TestOperand, TestOperandType,
};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_instruction_operand, cmp_ne_impl_instruction_operand,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_move_optimizer_test;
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
pub struct MoveOptimizerTest {
    pub base: InstructionSequenceTest,
}

rt::derives!(MoveOptimizerTest, base: InstructionSequenceTest);

impl MoveOptimizerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InstructionSequenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionSequenceTest::destroy(self); }

    /// FP register indices which don't interfere under simple or complex aliasing.
    pub const F64_1: i32 = 0;

    pub const F64_2: i32 = 1;

    pub const F32_1: i32 = 4;

    pub const F32_2: i32 = 5;

    pub const S128_1: i32 = 2;

    pub const S128_2: i32 = 3;

    #[inline]
    pub unsafe fn last_instruction(&self) -> Ptr<Instruction> { *self.sequence().instructions().back() }

    /// Unlike const(), which encodes the virtual register only, this registers
    /// an actual constant value for it, as required by paths that inspect the
    /// value (such as the one-instruction-constant heuristic on arm64). Unlike
    /// InstructionSequenceTest::define_constant(), it emits no instruction.
    #[inline]
    pub unsafe fn const_with_value(&self, value: i32) -> TestOperand {
        let virtual_register = self.sequence().next_virtual_register();
        self.sequence().add_constant(virtual_register, {
            rt::local!(v = Constant::construct(value));
            *v
        });
        InstructionSequenceTest::const_(virtual_register)
    }

    #[inline]
    pub unsafe fn add_move(&self, instr: Ptr<Instruction>, from: TestOperand, to: TestOperand, pos: GapPosition) {
        let parallel_move = instr.get_or_create_parallel_move(pos, self.zone());
        parallel_move.add_move(Ptr::to(&mut self.convert_move_arg(from)), Ptr::to(&mut self.convert_move_arg(to)));
    }

    #[inline]
    pub unsafe fn non_redundant_size(&self, moves: Ptr<ParallelMove>) -> i32 {
        let mut i: i32 = 0;
        for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
            if move_.is_redundant() {
                continue;
            }
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn contains(&self, moves: Ptr<ParallelMove>, from_op: TestOperand, to_op: TestOperand) -> bool {
        let from = self.convert_move_arg(from_op);
        let to = self.convert_move_arg(to_op);
        for move_ in rt::values(moves.begin_mut(), moves.end_mut()) {
            if move_.is_redundant() {
                continue;
            }
            if move_.source_mut().equals(from.p()) && move_.destination_mut().equals(to.p()) {
                return true;
            }
        }
        false
    }

    /// TODO(dcarney): add a verifier.
    #[inline]
    pub unsafe fn optimize(&self) {
        self.wire_blocks();
        if V8_FLAGS.trace_turbo.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(
                shl::<_, 59>(
                    t,
                    Ptr::new(rt::literal(b"----- Instruction sequence before move optimization -----\n\0")),
                ),
                self.sequence(),
            );
        }
        rt::local!(move_optimizer = MoveOptimizer::construct(self.zone(), self.sequence()));
        move_optimizer.run();
        if V8_FLAGS.trace_turbo.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3(
                shl::<_, 58>(t, Ptr::new(rt::literal(b"----- Instruction sequence after move optimization -----\n\0"))),
                self.sequence(),
            );
        }
    }

    #[inline]
    pub unsafe fn does_register_allocation(&self) -> bool { false }

    #[inline]
    pub unsafe fn convert_move_arg(&self, op: TestOperand) -> InstructionOperand {
        let _cmp = InstructionSequenceTest::NO_VALUE == op.vreg.value;
        rt::check!(_cmp, v8_fatal, c"kNoValue == op.vreg_.value_");
        let _cmp = InstructionSequenceTest::NO_VALUE != op.value;
        rt::check!(_cmp, v8_fatal, c"kNoValue != op.value_");
        match op.type_ {
            TestOperandType::Constant => return ConstantOperand::new(op.value).base,
            TestOperandType::FixedSlot => {
                let rep: MachineRepresentation =
                    if op.rep == InstructionSequenceTest::NO_REP { MachineRepresentation::Word32 } else { op.rep };
                return AllocatedOperand::new(LocationKind::STACK_SLOT, rep, op.value).base.base;
            }
            TestOperandType::FixedRegister => {
                let rep = self.get_canonical_rep(op);
                check!(
                    0 <= op.value && op.value < self.get_num_regs(rep),
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                return AllocatedOperand::new(LocationKind::REGISTER, rep, op.value).base.base;
            }
            _ => {}
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest),
    pub delete: unsafe fn(*mut MoveOptimizerTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTest),
    pub setup: unsafe fn(*mut MoveOptimizerTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_VTABLE: rt::Const<(rt::VTable<MoveOptimizerTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MoveOptimizerTestVtable {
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
            does_register_allocation: |p0| unsafe { (*p0).does_register_allocation() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestRemovesRedundantTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestRemovesRedundantTest, base: MoveOptimizerTest);

impl MoveOptimizerTestRemovesRedundantTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let first_instr = self.emit_nop();
        let last_instr = self.emit_nop();
        self.add_move(
            first_instr,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            last_instr,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.add_move(
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.end_block(InstructionSequenceTest::last());
        self.optimize();
        check_eq!(
            0,
            self.non_redundant_size(*first_instr.parallel_moves_mut().add(0)),
            c"0 == NonRedundantSize(first_instr->parallel_moves()[0])"
        );
        let move_ = *last_instr.parallel_moves_mut().add(0);
        check_eq!(4, self.non_redundant_size(move_), c"4 == NonRedundantSize(move)");
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Reg(1))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"RemovesRedundant".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 107)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 107), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 107), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestRemovesRedundantTest>(TestFactoryImpl::<MoveOptimizerTestRemovesRedundantTest>::new_move_optimizer_test_removes_redundant_test())).0).release().cast())
    };
}

impl MoveOptimizerTestRemovesRedundantTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_REMOVES_REDUNDANT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestRemovesRedundantTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestRemovesRedundantTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestRemovesRedundantTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestRemovesRedundantTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestRemovesRedundantTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestRemovesRedundantTest),
    pub setup: unsafe fn(*mut MoveOptimizerTestRemovesRedundantTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestRemovesRedundantTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_REMOVES_REDUNDANT_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestRemovesRedundantTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestRemovesRedundantTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSplitsConstantsTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestSplitsConstantsTest, base: MoveOptimizerTest);

impl MoveOptimizerTestSplitsConstantsTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let gap = self.last_instruction();
        self.add_move(
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::slot_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::slot_i32(2, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.optimize();
        let mut move_ = *gap.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(move_), c"1 == NonRedundantSize(move)");
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::const_(1),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Const(1), Reg(0))"
        );
        move_ = *gap.parallel_moves_mut().add(1);
        check_eq!(3, self.non_redundant_size(move_), c"3 == NonRedundantSize(move)");
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Slot(0))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Slot(1))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(2, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Slot(2))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SPLITS_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_splits_constants_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SPLITS_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitsConstants".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 135)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 135), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 135), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestSplitsConstantsTest>(TestFactoryImpl::<MoveOptimizerTestSplitsConstantsTest>::new_move_optimizer_test_splits_constants_test())).0).release().cast())
    };
}

impl MoveOptimizerTestSplitsConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_SPLITS_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSplitsConstantsTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestSplitsConstantsTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestSplitsConstantsTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestSplitsConstantsTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestSplitsConstantsTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestSplitsConstantsTest),
    pub setup: unsafe fn(*mut MoveOptimizerTestSplitsConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestSplitsConstantsTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_SPLITS_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestSplitsConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestSplitsConstantsTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestKeepsCheapConstantsIndependentTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestKeepsCheapConstantsIndependentTest, base: MoveOptimizerTest);

impl MoveOptimizerTestKeepsCheapConstantsIndependentTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let gap = self.last_instruction();
        let cheap = self.const_with_value(1);
        self.add_move(
            gap,
            cheap,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap,
            cheap,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.optimize();
        let move_ = *gap.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(move_), c"1 == NonRedundantSize(move)");
        check!(
            self.contains(move_, cheap, InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)),
            c"Contains(move, cheap, Reg(0))"
        );
        let follow = *gap.parallel_moves_mut().add(1);
        check_eq!(1, self.non_redundant_size(follow), c"1 == NonRedundantSize(follow)");
        check!(
            self.contains(
                follow,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(follow, Reg(0), Reg(1))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_KEEPS_CHEAP_CONSTANTS_INDEPENDENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_keeps_cheap_constants_independent_test_test_info() {
    *MOVE_OPTIMIZER_TEST_KEEPS_CHEAP_CONSTANTS_INDEPENDENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"KeepsCheapConstantsIndependent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 158), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestKeepsCheapConstantsIndependentTest>(TestFactoryImpl::<MoveOptimizerTestKeepsCheapConstantsIndependentTest>::new_move_optimizer_test_keeps_cheap_constants_independent_test())).0).release().cast())
    };
}

impl MoveOptimizerTestKeepsCheapConstantsIndependentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_KEEPS_CHEAP_CONSTANTS_INDEPENDENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestKeepsCheapConstantsIndependentTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestKeepsCheapConstantsIndependentTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestKeepsCheapConstantsIndependentTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestKeepsCheapConstantsIndependentTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestKeepsCheapConstantsIndependentTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestKeepsCheapConstantsIndependentTest),
    pub setup:
        unsafe fn(*mut MoveOptimizerTestKeepsCheapConstantsIndependentTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestKeepsCheapConstantsIndependentTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_KEEPS_CHEAP_CONSTANTS_INDEPENDENT_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestKeepsCheapConstantsIndependentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestKeepsCheapConstantsIndependentTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGroupsExpensiveConstantsTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestGroupsExpensiveConstantsTest, base: MoveOptimizerTest);

impl MoveOptimizerTestGroupsExpensiveConstantsTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let gap = self.last_instruction();
        // 0x12345678 is no single MOVZ/MOVN/ORR-immediate on arm64, so grouping
        // still pays off: materialize once, then copy.
        let expensive = self.const_with_value(0x12345678);
        self.add_move(
            gap,
            expensive,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap,
            expensive,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.optimize();
        let move_ = *gap.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(move_), c"1 == NonRedundantSize(move)");
        check!(
            self.contains(move_, expensive, InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)),
            c"Contains(move, expensive, Reg(0))"
        );
        let follow = *gap.parallel_moves_mut().add(1);
        check_eq!(1, self.non_redundant_size(follow), c"1 == NonRedundantSize(follow)");
        check!(
            self.contains(
                follow,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(follow, Reg(0), Reg(1))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_GROUPS_EXPENSIVE_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_groups_expensive_constants_test_test_info() {
    *MOVE_OPTIMIZER_TEST_GROUPS_EXPENSIVE_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"GroupsExpensiveConstants".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 187)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 187), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 187), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestGroupsExpensiveConstantsTest>(TestFactoryImpl::<MoveOptimizerTestGroupsExpensiveConstantsTest>::new_move_optimizer_test_groups_expensive_constants_test())).0).release().cast())
    };
}

impl MoveOptimizerTestGroupsExpensiveConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_GROUPS_EXPENSIVE_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGroupsExpensiveConstantsTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestGroupsExpensiveConstantsTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestGroupsExpensiveConstantsTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestGroupsExpensiveConstantsTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestGroupsExpensiveConstantsTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestGroupsExpensiveConstantsTest),
    pub setup: unsafe fn(*mut MoveOptimizerTestGroupsExpensiveConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestGroupsExpensiveConstantsTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_GROUPS_EXPENSIVE_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestGroupsExpensiveConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestGroupsExpensiveConstantsTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSimpleMergeTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestSimpleMergeTest, base: MoveOptimizerTest);

impl MoveOptimizerTestSimpleMergeTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let last = self.last_instruction();
        self.optimize();
        let move_ = *last.parallel_moves_mut().add(0);
        check_eq!(4, self.non_redundant_size(move_), c"4 == NonRedundantSize(move)");
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Reg(1))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_simple_merge_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleMerge".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    208,
                ))
                .0,
            ),
            get_type_id_move_optimizer_test(),
            SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(),
                208,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(),
                208,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestSimpleMergeTest>(
                    TestFactoryImpl::<MoveOptimizerTestSimpleMergeTest>::new_move_optimizer_test_simple_merge_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl MoveOptimizerTestSimpleMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSimpleMergeTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestSimpleMergeTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestSimpleMergeTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestSimpleMergeTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestSimpleMergeTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestSimpleMergeTest),
    pub setup: unsafe fn(*mut MoveOptimizerTestSimpleMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestSimpleMergeTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestSimpleMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestSimpleMergeTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSimpleMergeCycleTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestSimpleMergeCycleTest, base: MoveOptimizerTest);

impl MoveOptimizerTestSimpleMergeCycleTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let gap_0 = self.last_instruction();
        self.add_move(
            gap_0,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap_0,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            gap_0,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            gap_0,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.add_move(
            self.last_instruction(),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let gap_1 = self.last_instruction();
        self.add_move(
            gap_1,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap_1,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.add_move(
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        self.add_move(
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.add_move(
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let last = self.last_instruction();
        self.optimize();
        check!(gap_0.are_moves_redundant(), c"gap_0->AreMovesRedundant()");
        check!(gap_1.are_moves_redundant(), c"gap_1->AreMovesRedundant()");
        let move_ = *last.parallel_moves_mut().add(0);
        check_eq!(8, self.non_redundant_size(move_), c"8 == NonRedundantSize(move)");
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Reg(1))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(1), Reg(0))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_2, kSimd128), FPReg(kS128_1, kSimd128))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_2, kFloat64), FPReg(kF64_1, kFloat64))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
        check!(
            self.contains(
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_2, kFloat32), FPReg(kF32_1, kFloat32))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_CYCLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_simple_merge_cycle_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_CYCLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleMergeCycle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 243)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 243), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 243), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestSimpleMergeCycleTest>(TestFactoryImpl::<MoveOptimizerTestSimpleMergeCycleTest>::new_move_optimizer_test_simple_merge_cycle_test())).0).release().cast())
    };
}

impl MoveOptimizerTestSimpleMergeCycleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_CYCLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSimpleMergeCycleTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestSimpleMergeCycleTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestSimpleMergeCycleTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestSimpleMergeCycleTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestSimpleMergeCycleTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestSimpleMergeCycleTest),
    pub setup: unsafe fn(*mut MoveOptimizerTestSimpleMergeCycleTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestSimpleMergeCycleTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_CYCLE_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestSimpleMergeCycleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestSimpleMergeCycleTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGapsCanMoveOverInstructionTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestGapsCanMoveOverInstructionTest, base: MoveOptimizerTest);

impl MoveOptimizerTestGapsCanMoveOverInstructionTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let const_index: i32 = 1;
        self.define_constant(const_index);
        let ctant_def = self.last_instruction();
        self.add_move(
            ctant_def,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        let last = self.emit_nop();
        self.add_move(
            last,
            InstructionSequenceTest::const_(const_index),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            last,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.end_block(InstructionSequenceTest::last());
        self.optimize();
        let inst1_start = ctant_def.get_parallel_move_mut(GapPosition::START);
        let inst1_end = ctant_def.get_parallel_move_mut(GapPosition::END);
        let last_start = last.get_parallel_move_mut(GapPosition::START);
        check!(
            inst1_start.is_null() || self.non_redundant_size(inst1_start) == 0,
            c"inst1_start == nullptr || NonRedundantSize(inst1_start) == 0"
        );
        check!(
            inst1_end.is_null() || self.non_redundant_size(inst1_end) == 0,
            c"inst1_end == nullptr || NonRedundantSize(inst1_end) == 0"
        );
        check_eq_2!(2, last_start.size(), c"2 == last_start->size()");
        let mut redundants: i32 = 0;
        let mut assignment: i32 = 0;
        for move_ in rt::values(last_start.begin_mut(), last_start.end_mut()) {
            if move_.is_redundant() {
                redundants = redundants.wrapping_add(1);
            } else {
                assignment = assignment.wrapping_add(1);
                check!(move_.destination_mut().is_register(), c"move->destination().IsRegister()");
                check!(move_.source_mut().is_constant(), c"move->source().IsConstant()");
            }
        }
        check_eq!(1, redundants, c"1 == redundants");
        check_eq!(1, assignment, c"1 == assignment");
    }
}

pub static MOVE_OPTIMIZER_TEST_GAPS_CAN_MOVE_OVER_INSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_gaps_can_move_over_instruction_test_test_info() {
    *MOVE_OPTIMIZER_TEST_GAPS_CAN_MOVE_OVER_INSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"GapsCanMoveOverInstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 294)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 294), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 294), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestGapsCanMoveOverInstructionTest>(TestFactoryImpl::<MoveOptimizerTestGapsCanMoveOverInstructionTest>::new_move_optimizer_test_gaps_can_move_over_instruction_test())).0).release().cast())
    };
}

impl MoveOptimizerTestGapsCanMoveOverInstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_GAPS_CAN_MOVE_OVER_INSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGapsCanMoveOverInstructionTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestGapsCanMoveOverInstructionTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestGapsCanMoveOverInstructionTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestGapsCanMoveOverInstructionTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestGapsCanMoveOverInstructionTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestGapsCanMoveOverInstructionTest),
    pub setup: unsafe fn(*mut MoveOptimizerTestGapsCanMoveOverInstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestGapsCanMoveOverInstructionTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_GAPS_CAN_MOVE_OVER_INSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestGapsCanMoveOverInstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestGapsCanMoveOverInstructionTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSubsetMovesMergeTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestSubsetMovesMergeTest, base: MoveOptimizerTest);

impl MoveOptimizerTestSubsetMovesMergeTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let last_move_b1 = self.last_instruction();
        self.add_move(
            last_move_b1,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            last_move_b1,
            InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(3, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let last_move_b2 = self.last_instruction();
        self.add_move(
            last_move_b2,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            last_move_b2,
            InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let last = self.last_instruction();
        self.optimize();
        let last_move = *last.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(last_move), c"1 == NonRedundantSize(last_move)");
        check!(
            self.contains(
                last_move,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(last_move, Reg(0), Reg(1))"
        );
        let b1_move = *last_move_b1.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(b1_move), c"1 == NonRedundantSize(b1_move)");
        check!(
            self.contains(
                b1_move,
                InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(3, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(2), Reg(3))"
        );
        let b2_move = *last_move_b2.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(b2_move), c"1 == NonRedundantSize(b2_move)");
        check!(
            self.contains(
                b2_move,
                InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b2_move, Reg(4), Reg(5))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SUBSET_MOVES_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_subset_moves_merge_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SUBSET_MOVES_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"SubsetMovesMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 331)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 331), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 331), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestSubsetMovesMergeTest>(TestFactoryImpl::<MoveOptimizerTestSubsetMovesMergeTest>::new_move_optimizer_test_subset_moves_merge_test())).0).release().cast())
    };
}

impl MoveOptimizerTestSubsetMovesMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_SUBSET_MOVES_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSubsetMovesMergeTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestSubsetMovesMergeTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestSubsetMovesMergeTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestSubsetMovesMergeTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestSubsetMovesMergeTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestSubsetMovesMergeTest),
    pub setup: unsafe fn(*mut MoveOptimizerTestSubsetMovesMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestSubsetMovesMergeTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_SUBSET_MOVES_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestSubsetMovesMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestSubsetMovesMergeTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest, base: MoveOptimizerTest);

impl MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let last_move_b1 = self.last_instruction();
        self.add_move(
            last_move_b1,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            last_move_b1,
            InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            last_move_b1,
            InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let last_move_b2 = self.last_instruction();
        self.add_move(
            last_move_b2,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            last_move_b2,
            InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let last = self.last_instruction();
        self.optimize();
        let last_move = *last.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(last_move), c"1 == NonRedundantSize(last_move)");
        check!(
            self.contains(
                last_move,
                InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(last_move, Reg(4), Reg(5))"
        );
        let b1_move = *last_move_b1.parallel_moves_mut().add(0);
        check_eq!(2, self.non_redundant_size(b1_move), c"2 == NonRedundantSize(b1_move)");
        check!(
            self.contains(
                b1_move,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(0), Reg(1))"
        );
        check!(
            self.contains(
                b1_move,
                InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(2), Reg(0))"
        );
        let b2_move = *last_move_b2.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(b2_move), c"1 == NonRedundantSize(b2_move)");
        check!(
            self.contains(
                b1_move,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(0), Reg(1))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_GAP_CONFLICT_SUBSET_MOVES_DO_NOT_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_gap_conflict_subset_moves_do_not_merge_test_test_info() {
    *MOVE_OPTIMIZER_TEST_GAP_CONFLICT_SUBSET_MOVES_DO_NOT_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"GapConflictSubsetMovesDoNotMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 367)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 367), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 367), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest>(TestFactoryImpl::<MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest>::new_move_optimizer_test_gap_conflict_subset_moves_do_not_merge_test())).0).release().cast())
    };
}

impl MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_GAP_CONFLICT_SUBSET_MOVES_DO_NOT_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest),
    pub setup:
        unsafe fn(*mut MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_GAP_CONFLICT_SUBSET_MOVES_DO_NOT_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedDestinationsAreEliminatedTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestClobberedDestinationsAreEliminatedTest, base: MoveOptimizerTest);

impl MoveOptimizerTestClobberedDestinationsAreEliminatedTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.emit_nop();
        let first_instr = self.last_instruction();
        self.add_move(
            first_instr,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.emit_oi(InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP), 0, Ptr::null());
        let last_instr = self.last_instruction();
        self.end_block(InstructionSequenceTest::fall_through());
        self.optimize();
        let first_move = *first_instr.parallel_moves_mut().add(0);
        check_eq!(0, self.non_redundant_size(first_move), c"0 == NonRedundantSize(first_move)");
        let last_move = *last_instr.parallel_moves_mut().add(0);
        check_eq!(0, self.non_redundant_size(last_move), c"0 == NonRedundantSize(last_move)");
    }
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_clobbered_destinations_are_eliminated_test_test_info() {
    *MOVE_OPTIMIZER_TEST_CLOBBERED_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClobberedDestinationsAreEliminated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 405)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 405), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 405), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestClobberedDestinationsAreEliminatedTest>(TestFactoryImpl::<MoveOptimizerTestClobberedDestinationsAreEliminatedTest>::new_move_optimizer_test_clobbered_destinations_are_eliminated_test())).0).release().cast())
    };
}

impl MoveOptimizerTestClobberedDestinationsAreEliminatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_CLOBBERED_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedDestinationsAreEliminatedTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestClobberedDestinationsAreEliminatedTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestClobberedDestinationsAreEliminatedTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestClobberedDestinationsAreEliminatedTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestClobberedDestinationsAreEliminatedTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestClobberedDestinationsAreEliminatedTest),
    pub setup:
        unsafe fn(*mut MoveOptimizerTestClobberedDestinationsAreEliminatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestClobberedDestinationsAreEliminatedTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestClobberedDestinationsAreEliminatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestClobberedDestinationsAreEliminatedTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest, base: MoveOptimizerTest);

impl MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.emit_nop();
        let first_instr = self.last_instruction();
        self.add_move(
            first_instr,
            InstructionSequenceTest::fp_reg(4, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            // We clobber q0 below. This is aliased by d0, d1, s0, s1, s2, and s3.
            // Add moves to registers s2 and s3.
            self.add_move(
                first_instr,
                InstructionSequenceTest::fp_reg(10, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(0, InstructionSequenceTest::FLOAT32),
                GapPosition::START,
            );
            self.add_move(
                first_instr,
                InstructionSequenceTest::fp_reg(11, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(1, InstructionSequenceTest::FLOAT32),
                GapPosition::START,
            );
        }
        // Clobbers output register 0.
        self.emit_oi(InstructionSequenceTest::fp_reg(0, InstructionSequenceTest::SIMD128), 0, Ptr::null());
        let last_instr = self.last_instruction();
        self.end_block(InstructionSequenceTest::fall_through());
        self.optimize();
        let first_move = *first_instr.parallel_moves_mut().add(0);
        check_eq!(0, self.non_redundant_size(first_move), c"0 == NonRedundantSize(first_move)");
        let last_move = *last_instr.parallel_moves_mut().add(0);
        check_eq!(0, self.non_redundant_size(last_move), c"0 == NonRedundantSize(last_move)");
    }
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_FP_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_clobbered_fp_destinations_are_eliminated_test_test_info() {
    *MOVE_OPTIMIZER_TEST_CLOBBERED_FP_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClobberedFPDestinationsAreEliminated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 422)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 422), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 422), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestClobberedFPDestinationsAreEliminatedTest>(TestFactoryImpl::<MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest>::new_move_optimizer_test_clobbered_fp_destinations_are_eliminated_test())).0).release().cast())
    };
}

impl MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_CLOBBERED_FP_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedFPDestinationsAreEliminatedTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest),
    pub setup:
        unsafe fn(*mut MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_FP_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestClobberedFPDestinationsAreEliminatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestClobberedFPDestinationsAreEliminatedTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest, base: MoveOptimizerTest);

impl MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest {
    pub unsafe fn test_body(&self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        self.start_block(false);
        let first_instr = self.emit_nop();
        let last_instr = self.emit_nop();
        self.add_move(
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        for i in 0..simd128_slots {
            self.add_move(
                first_instr,
                InstructionSequenceTest::reg_i32(i % 2, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(i, InstructionSequenceTest::NO_REP),
                GapPosition::START,
            );
        }
        self.add_move(
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.end_block(InstructionSequenceTest::last());
        self.optimize();
        let first_move = *first_instr.parallel_moves_mut().add(0);
        check!(
            first_move.is_null() || self.non_redundant_size(first_move) == 0,
            c"first_move == nullptr || NonRedundantSize(first_move) == 0"
        );
        let last_move = *last_instr.parallel_moves_mut().add(0);
        check_eq!(2, self.non_redundant_size(last_move), c"2 == NonRedundantSize(last_move)");
        check!(
            self.contains(
                last_move,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(last_move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            self.contains(
                last_move,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(last_move, FPReg(kS128_1, kSimd128), Slot(kSimd128Slots - 1, kSimd128))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_COMPRESSES_MULTI_SLOT_STACK_DESTINATION_OVER_MULTIPLE_NARROW_SLOTS_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_compresses_multi_slot_stack_destination_over_multiple_narrow_slots_test_test_info()
 {
    *MOVE_OPTIMIZER_TEST_COMPRESSES_MULTI_SLOT_STACK_DESTINATION_OVER_MULTIPLE_NARROW_SLOTS_TEST_TEST_INFO
        .start()
        .m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompressesMultiSlotStackDestinationOverMultipleNarrowSlots".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 447)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 447), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 447), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest>(TestFactoryImpl::<MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest>::new_move_optimizer_test_compresses_multi_slot_stack_destination_over_multiple_narrow_slots_test())).0).release().cast())
    };
}

impl MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MOVE_OPTIMIZER_TEST_COMPRESSES_MULTI_SLOT_STACK_DESTINATION_OVER_MULTIPLE_NARROW_SLOTS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest),
    pub setup: unsafe fn(
        *mut MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation:
        unsafe fn(*const MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_COMPRESSES_MULTI_SLOT_STACK_DESTINATION_OVER_MULTIPLE_NARROW_SLOTS_TEST_VTABLE:
    rt::Const<(rt::VTable<MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTestVtable {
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
            does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest, base: MoveOptimizerTest);

impl MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest {
    pub unsafe fn test_body(&self) {
        let simd128_slots: i32 = 2;
        self.start_block(false);
        let first_instr = self.emit_nop();
        for i in 0..simd128_slots {
            self.add_move(
                first_instr,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(i, InstructionSequenceTest::NO_REP),
                GapPosition::START,
            );
        }
        self.emit_oi(
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            0,
            Ptr::null(),
        );
        let last_instr = self.last_instruction();
        self.end_block(InstructionSequenceTest::fall_through());
        self.optimize();
        let first_move = *first_instr.parallel_moves_mut().add(0);
        check_eq!(0, self.non_redundant_size(first_move), c"0 == NonRedundantSize(first_move)");
        let last_move = *last_instr.parallel_moves_mut().add(0);
        check_eq!(0, self.non_redundant_size(last_move), c"0 == NonRedundantSize(last_move)");
    }
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_MULTI_SLOT_STACK_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_clobbered_multi_slot_stack_destinations_are_eliminated_test_test_info() {
    *MOVE_OPTIMIZER_TEST_CLOBBERED_MULTI_SLOT_STACK_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"ClobberedMultiSlotStackDestinationsAreEliminated".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 477)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 477), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 477), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest>(TestFactoryImpl::<MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest>::new_move_optimizer_test_clobbered_multi_slot_stack_destinations_are_eliminated_test())).0).release().cast())
    };
}

impl MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MOVE_OPTIMIZER_TEST_CLOBBERED_MULTI_SLOT_STACK_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest),
    pub setup: unsafe fn(
        *mut MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation:
        unsafe fn(*const MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_MULTI_SLOT_STACK_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest, base: MoveOptimizerTest);

impl MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest {
    pub unsafe fn test_body(&self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        self.start_block(false);
        self.emit_oi(
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            0,
            Ptr::null(),
        );
        let write_instr = self.last_instruction();
        self.add_move(
            write_instr,
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        let after_instr = self.emit_nop();
        self.end_block(InstructionSequenceTest::last());
        self.optimize();
        // Reading Slot(0) must happen before write_instr overwrites
        // Slot(0..kSimd128Slots-1), so the move cannot migrate down to after_instr.
        let write_move = *write_instr.parallel_moves_mut().add(0);
        check_eq!(1, self.non_redundant_size(write_move), c"1 == NonRedundantSize(write_move)");
        check!(
            self.contains(
                write_move,
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(write_move, Slot(0), Reg(0))"
        );
        let after_move = *after_instr.parallel_moves_mut().add(0);
        check!(
            after_move.is_null() || self.non_redundant_size(after_move) == 0,
            c"after_move == nullptr || NonRedundantSize(after_move) == 0"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_MULTI_SLOT_STACK_WRITE_BLOCKS_OVERLAPPING_READ_MIGRATION_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_multi_slot_stack_write_blocks_overlapping_read_migration_test_test_info() {
    *MOVE_OPTIMIZER_TEST_MULTI_SLOT_STACK_WRITE_BLOCKS_OVERLAPPING_READ_MIGRATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MultiSlotStackWriteBlocksOverlappingReadMigration".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 497)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 497), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 497), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest>(TestFactoryImpl::<MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest>::new_move_optimizer_test_multi_slot_stack_write_blocks_overlapping_read_migration_test())).0).release().cast())
    };
}

impl MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MOVE_OPTIMIZER_TEST_MULTI_SLOT_STACK_WRITE_BLOCKS_OVERLAPPING_READ_MIGRATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest),
    pub setup: unsafe fn(
        *mut MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation:
        unsafe fn(*const MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_MULTI_SLOT_STACK_WRITE_BLOCKS_OVERLAPPING_READ_MIGRATION_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest, base: MoveOptimizerTest);

impl MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest {
    pub unsafe fn test_body(&self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let b1_last = self.last_instruction();
        self.add_move(
            b1_last,
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.add_move(
            b1_last,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        let b2_last = self.last_instruction();
        self.add_move(
            b2_last,
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        self.start_block(false);
        self.end_block(InstructionSequenceTest::last());
        let merge_last = self.last_instruction();
        self.optimize();
        // Slot(0) -> reg(0) cannot be hoisted into the merge block because b1_last
        // overwrites Slot(0..kSimd128Slots-1) in parallel with reading Slot(0).
        let merge_move = *merge_last.parallel_moves_mut().add(0);
        check!(
            merge_move.is_null() || self.non_redundant_size(merge_move) == 0,
            c"merge_move == nullptr || NonRedundantSize(merge_move) == 0"
        );
        check!(
            self.contains(
                *b1_last.parallel_moves_mut().add(0),
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_last->parallel_moves()[0], Slot(0), Reg(0))"
        );
        check!(
            self.contains(
                *b2_last.parallel_moves_mut().add(0),
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b2_last->parallel_moves()[0], Slot(0), Reg(0))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_MERGE_CONFLICT_WITH_OVERLAPPING_MULTI_SLOT_STACK_MOVE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_merge_conflict_with_overlapping_multi_slot_stack_move_test_test_info() {
    *MOVE_OPTIMIZER_TEST_MERGE_CONFLICT_WITH_OVERLAPPING_MULTI_SLOT_STACK_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"MergeConflictWithOverlappingMultiSlotStackMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 521)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 521), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 521), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest>(TestFactoryImpl::<MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest>::new_move_optimizer_test_merge_conflict_with_overlapping_multi_slot_stack_move_test())).0).release().cast())
    };
}

impl MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(MOVE_OPTIMIZER_TEST_MERGE_CONFLICT_WITH_OVERLAPPING_MULTI_SLOT_STACK_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest),
    pub setup: unsafe fn(
        *mut MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation:
        unsafe fn(*const MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_MERGE_CONFLICT_WITH_OVERLAPPING_MULTI_SLOT_STACK_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest {
    pub base: MoveOptimizerTest,
}

rt::derives!(MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest, base: MoveOptimizerTest);

impl MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest {
    pub unsafe fn test_body(&self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        self.wire_blocks();
        rt::object!(assessments = BlockAssessments::construct(self.zone(), 0, self.sequence()));
        let q0 =
            AllocatedOperand::new(LocationKind::REGISTER, InstructionSequenceTest::SIMD128, MoveOptimizerTest::S128_1)
                .base
                .base;
        let r0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 0).base.base;
        let slot0 = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, 0).base.base;
        let wide_slot =
            AllocatedOperand::new(LocationKind::STACK_SLOT, InstructionSequenceTest::SIMD128, simd128_slots - 1)
                .base
                .base;
        assessments.add_definition(q0, 10);
        assessments.add_definition(r0, 11);
        for i in 0..simd128_slots {
            let narrow = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i).base.base;
            assessments.add_definition(narrow, 20 + i);
        }
        // Overwriting with a multi-slot move must drop all covered narrower slots.
        let wide_pm = self.zone().make(ParallelMove::new(self.zone()));
        wide_pm.add_move(q0.p(), wide_slot.p());
        assessments.perform_parallel_moves(wide_pm);
        let _cmp =
            cmp_eq_impl_instruction_operand(assessments.map_mut().end_mut(), assessments.map_mut().find_mut(slot0.p()));
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() == assessments.map().find(slot0)");
        let wide_it = assessments.map_mut().find_mut(wide_slot.p());
        let _cmp = cmp_ne_impl_instruction_operand(assessments.map_mut().end_mut(), wide_it);
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() != wide_it");
        check_eq!(
            10,
            FinalAssessment::cast(wide_it.arrow().second).virtual_register(),
            c"10 == FinalAssessment::cast(wide_it->second)->virtual_register()"
        );
        // Subsequently writing a narrower overlapping slot (index 0) must drop the
        // wider assessment anchored at index kSimd128Slots - 1.
        let narrow_pm = self.zone().make(ParallelMove::new(self.zone()));
        narrow_pm.add_move(r0.p(), slot0.p());
        assessments.perform_parallel_moves(narrow_pm);
        let _cmp = cmp_eq_impl_instruction_operand(
            assessments.map_mut().end_mut(),
            assessments.map_mut().find_mut(wide_slot.p()),
        );
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() == assessments.map().find(wide_slot)");
        let slot0_it = assessments.map_mut().find_mut(slot0.p());
        let _cmp = cmp_ne_impl_instruction_operand(assessments.map_mut().end_mut(), slot0_it);
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() != slot0_it");
        check_eq!(
            11,
            FinalAssessment::cast(slot0_it.arrow().second).virtual_register(),
            c"11 == FinalAssessment::cast(slot0_it->second)->virtual_register()"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_VERIFIER_DROPS_OVERLAPPING_MULTI_SLOT_STACK_ASSESSMENTS_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_verifier_drops_overlapping_multi_slot_stack_assessments_test_test_info() {
    *MOVE_OPTIMIZER_TEST_VERIFIER_DROPS_OVERLAPPING_MULTI_SLOT_STACK_ASSESSMENTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"MoveOptimizerTest".p(), rt::zeroed!(allocator<i8>))).0), c"VerifierDropsOverlappingMultiSlotStackAssessments".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 554)).0), get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 554), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".p(), 554), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrMoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest>(TestFactoryImpl::<MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest>::new_move_optimizer_test_verifier_drops_overlapping_multi_slot_stack_assessments_test())).0).release().cast())
    };
}

impl MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        MoveOptimizerTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(
            MOVE_OPTIMIZER_TEST_VERIFIER_DROPS_OVERLAPPING_MULTI_SLOT_STACK_ASSESSMENTS_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { MoveOptimizerTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTestVtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest),
    pub delete: unsafe fn(*mut MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest),
    pub set_up: unsafe fn(*mut MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest),
    pub tear_down: unsafe fn(*mut MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest),
    pub test_body: unsafe fn(*mut MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest),
    pub setup: unsafe fn(
        *mut MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation:
        unsafe fn(*const MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest) -> bool,
}

pub static MOVE_OPTIMIZER_TEST_VERIFIER_DROPS_OVERLAPPING_MULTI_SLOT_STACK_ASSESSMENTS_TEST_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTestVtable {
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
        does_register_allocation: |p0| unsafe { Ptr::new(p0 as *mut MoveOptimizerTest).does_register_allocation() },
    },
},));
