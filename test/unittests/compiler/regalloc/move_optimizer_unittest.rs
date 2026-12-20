// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/move-optimizer-unittest.cc

use crate::lib::map::{MapIteratorAssessment, MapPairZoneAllocator};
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
use crate::lib::tree::TreeNodeAssessment;
use crate::src::base::logging::{
    check, check_eq, cmp_eq_impl_i32, cmp_eq_impl_i32_usize, cmp_ne_impl_3, unreachable, v8_fatal,
};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::AliasingKind;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, GapPosition, Instruction, InstructionOperand, InstructionSequence,
    LocationKind, MoveOperands, ParallelMove,
};
use crate::src::compiler::backend::move_optimizer::MoveOptimizer;
use crate::src::compiler::backend::register_allocator_verifier::{
    Assessment, BlockAssessments, FinalAssessment, OperandAsKeyLess,
};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{Instructions, ZoneVector};
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest, TestOperand, TestOperandType,
};
use crate::test_::unittests::copies::src::base::logging::{
    cmp_eq_impl_instruction_operand, cmp_ne_impl_instruction_operand,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_move_optimizer_test;
use crate::test_::unittests::test_utils::TestWithIsolateAndZone;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest {
    pub base: InstructionSequenceTest,
}

impl MoveOptimizerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InstructionSequenceTest::construct(this as *mut InstructionSequenceTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionSequenceTest::destroy(this as *mut InstructionSequenceTest); }

    /// FP register indices which don't interfere under simple or complex aliasing.
    pub const F64_1: i32 = 0;

    pub const F64_2: i32 = 1;

    pub const F32_1: i32 = 4;

    pub const F32_2: i32 = 5;

    pub const S128_1: i32 = 2;

    pub const S128_2: i32 = 3;

    #[inline]
    pub unsafe fn last_instruction(this: *mut Self) -> *mut Instruction {
        *Instructions::back(InstructionSequence::instructions(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        )))
    }

    /// Unlike const(), which encodes the virtual register only, this registers
    /// an actual constant value for it, as required by paths that inspect the
    /// value (such as the one-instruction-constant heuristic on arm64). Unlike
    /// InstructionSequenceTest::define_constant(), it emits no instruction.
    #[inline]
    pub unsafe fn const_with_value(this: *mut Self, value: i32) -> TestOperand {
        let virtual_register = InstructionSequence::next_virtual_register(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        InstructionSequence::add_constant(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            virtual_register,
            {
                rt::local!(v = Constant::construct(value));
                *v
            },
        );
        InstructionSequenceTest::const_(virtual_register)
    }

    #[inline]
    pub unsafe fn add_move(
        this: *mut Self,
        instr: *mut Instruction,
        from: TestOperand,
        to: TestOperand,
        pos: GapPosition,
    ) {
        let parallel_move = Instruction::get_or_create_parallel_move(
            instr,
            pos,
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
        );
        ParallelMove::add_move(parallel_move, &Self::convert_move_arg(this, from), &Self::convert_move_arg(this, to));
    }

    #[inline]
    pub unsafe fn non_redundant_size(this: *mut Self, moves: *mut ParallelMove) -> i32 {
        let mut i: i32 = 0;
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_mut(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_mut(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_redundant(move_) {
                continue;
            }
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn contains(
        this: *mut Self,
        moves: *mut ParallelMove,
        from_op: TestOperand,
        to_op: TestOperand,
    ) -> bool {
        let from = Self::convert_move_arg(this, from_op);
        let to = Self::convert_move_arg(this, to_op);
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_mut(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_mut(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_redundant(move_) {
                continue;
            }
            if InstructionOperand::equals(MoveOperands::source_mut(move_), &raw const from)
                && InstructionOperand::equals(MoveOperands::destination_mut(move_), &raw const to)
            {
                return true;
            }
        }
        false
    }

    /// TODO(dcarney): add a verifier.
    #[inline]
    pub unsafe fn optimize(this: *mut Self) {
        InstructionSequenceTest::wire_blocks(this as *mut InstructionSequenceTest);
        if V8_FLAGS.trace_turbo.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_3::<StdoutStream, *const InstructionSequence>(
                    shl::<StdoutStream, 59>(
                        t.live(),
                        rt::literal(b"----- Instruction sequence before move optimization -----\n\0"),
                    ),
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                );
            }
        }
        rt::local!(
            move_optimizer = MoveOptimizer::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest)
            )
        );
        MoveOptimizer::run(move_optimizer);
        if V8_FLAGS.trace_turbo.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_3::<StdoutStream, *const InstructionSequence>(
                    shl::<StdoutStream, 58>(
                        t.live(),
                        rt::literal(b"----- Instruction sequence after move optimization -----\n\0"),
                    ),
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn does_register_allocation(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn convert_move_arg(this: *mut Self, op: TestOperand) -> InstructionOperand {
        let _cmp = cmp_eq_impl_i32(InstructionSequenceTest::NO_VALUE, op.vreg.value);
        rt::check!(_cmp, v8_fatal, c"kNoValue == op.vreg_.value_");
        let _cmp = cmp_ne_impl_3(InstructionSequenceTest::NO_VALUE, op.value);
        rt::check!(_cmp, v8_fatal, c"kNoValue != op.value_");
        match op.type_ {
            TestOperandType::Constant => return ConstantOperand::new(op.value).base,
            TestOperandType::FixedSlot => {
                let rep: MachineRepresentation =
                    if op.rep == InstructionSequenceTest::NO_REP { MachineRepresentation::Word32 } else { op.rep };
                return AllocatedOperand::new(LocationKind::STACK_SLOT, rep, op.value).base.base;
            }
            TestOperandType::FixedRegister => {
                let rep = InstructionSequenceTest::get_canonical_rep(this as *mut InstructionSequenceTest, op);
                check!(
                    0 <= op.value
                        && op.value < InstructionSequenceTest::get_num_regs(this as *mut InstructionSequenceTest, rep),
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
        type_info: std::ptr::null(),
        slots: MoveOptimizerTestVtable {
            destroy: MoveOptimizerTest::destroy,
            delete: |p0| unsafe {
                MoveOptimizerTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            does_register_allocation: MoveOptimizerTest::does_register_allocation,
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestRemovesRedundantTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestRemovesRedundantTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let first_instr = InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        let last_instr = InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        check_eq!(
            0,
            MoveOptimizerTest::non_redundant_size(
                this as *mut MoveOptimizerTest,
                *Instruction::parallel_moves_mut(first_instr).add(0)
            ),
            c"0 == NonRedundantSize(first_instr->parallel_moves()[0])"
        );
        let move_ = *Instruction::parallel_moves_mut(last_instr).add(0);
        check_eq!(
            4,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, move_),
            c"4 == NonRedundantSize(move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Reg(1))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RemovesRedundant".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 107)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 107), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 107), UniquePtrMoveOptimizerTestRemovesRedundantTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestRemovesRedundantTest>, UniquePtrMoveOptimizerTestRemovesRedundantTest>(TestFactoryImpl::<MoveOptimizerTestRemovesRedundantTest>::new_move_optimizer_test_removes_redundant_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestRemovesRedundantTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_REMOVES_REDUNDANT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestRemovesRedundantTestVtable {
        destroy: MoveOptimizerTestRemovesRedundantTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestRemovesRedundantTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestRemovesRedundantTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSplitsConstantsTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestSplitsConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let gap = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::slot_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::const_(1),
            InstructionSequenceTest::slot_i32(2, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let mut move_ = *Instruction::parallel_moves_mut(gap).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, move_),
            c"1 == NonRedundantSize(move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::const_(1),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Const(1), Reg(0))"
        );
        move_ = *Instruction::parallel_moves_mut(gap).add(1);
        check_eq!(
            3,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, move_),
            c"3 == NonRedundantSize(move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Slot(0))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Slot(1))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(2, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Slot(2))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SPLITS_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_splits_constants_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SPLITS_CONSTANTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SplitsConstants".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 135)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 135), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 135), UniquePtrMoveOptimizerTestSplitsConstantsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestSplitsConstantsTest>, UniquePtrMoveOptimizerTestSplitsConstantsTest>(TestFactoryImpl::<MoveOptimizerTestSplitsConstantsTest>::new_move_optimizer_test_splits_constants_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestSplitsConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_SPLITS_CONSTANTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestSplitsConstantsTestVtable {
        destroy: MoveOptimizerTestSplitsConstantsTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestSplitsConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestSplitsConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestKeepsCheapConstantsIndependentTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestKeepsCheapConstantsIndependentTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let gap = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        let cheap = MoveOptimizerTest::const_with_value(this as *mut MoveOptimizerTest, 1);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            cheap,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            cheap,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let move_ = *Instruction::parallel_moves_mut(gap).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, move_),
            c"1 == NonRedundantSize(move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                cheap,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, cheap, Reg(0))"
        );
        let follow = *Instruction::parallel_moves_mut(gap).add(1);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, follow),
            c"1 == NonRedundantSize(follow)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                follow,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(follow, Reg(0), Reg(1))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_KEEPS_CHEAP_CONSTANTS_INDEPENDENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_keeps_cheap_constants_independent_test_test_info() {
    *MOVE_OPTIMIZER_TEST_KEEPS_CHEAP_CONSTANTS_INDEPENDENT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"KeepsCheapConstantsIndependent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                158,
            ))
            .0,
            get_type_id_move_optimizer_test(),
            SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrMoveOptimizerTestKeepsCheapConstantsIndependentTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MoveOptimizerTestKeepsCheapConstantsIndependentTest>,
                    UniquePtrMoveOptimizerTestKeepsCheapConstantsIndependentTest,
                >(TestFactoryImpl::<
                    MoveOptimizerTestKeepsCheapConstantsIndependentTest,
                >::new_move_optimizer_test_keeps_cheap_constants_independent_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTestKeepsCheapConstantsIndependentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_KEEPS_CHEAP_CONSTANTS_INDEPENDENT_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestKeepsCheapConstantsIndependentTestVtable {
        destroy: MoveOptimizerTestKeepsCheapConstantsIndependentTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestKeepsCheapConstantsIndependentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestKeepsCheapConstantsIndependentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGroupsExpensiveConstantsTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestGroupsExpensiveConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let gap = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        // 0x12345678 is no single MOVZ/MOVN/ORR-immediate on arm64, so grouping
        // still pays off: materialize once, then copy.
        let expensive = MoveOptimizerTest::const_with_value(this as *mut MoveOptimizerTest, 0x12345678);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            expensive,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap,
            expensive,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let move_ = *Instruction::parallel_moves_mut(gap).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, move_),
            c"1 == NonRedundantSize(move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                expensive,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, expensive, Reg(0))"
        );
        let follow = *Instruction::parallel_moves_mut(gap).add(1);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, follow),
            c"1 == NonRedundantSize(follow)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                follow,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(follow, Reg(0), Reg(1))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_GROUPS_EXPENSIVE_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_groups_expensive_constants_test_test_info() {
    *MOVE_OPTIMIZER_TEST_GROUPS_EXPENSIVE_CONSTANTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GroupsExpensiveConstants".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 187)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 187), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 187), UniquePtrMoveOptimizerTestGroupsExpensiveConstantsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestGroupsExpensiveConstantsTest>, UniquePtrMoveOptimizerTestGroupsExpensiveConstantsTest>(TestFactoryImpl::<MoveOptimizerTestGroupsExpensiveConstantsTest>::new_move_optimizer_test_groups_expensive_constants_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestGroupsExpensiveConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_GROUPS_EXPENSIVE_CONSTANTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestGroupsExpensiveConstantsTestVtable {
        destroy: MoveOptimizerTestGroupsExpensiveConstantsTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestGroupsExpensiveConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestGroupsExpensiveConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSimpleMergeTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestSimpleMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let last = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let move_ = *Instruction::parallel_moves_mut(last).add(0);
        check_eq!(
            4,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, move_),
            c"4 == NonRedundantSize(move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Reg(1))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_simple_merge_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SimpleMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                208,
            ))
            .0,
            get_type_id_move_optimizer_test(),
            SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                208,
            ),
            UniquePtrMoveOptimizerTestSimpleMergeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MoveOptimizerTestSimpleMergeTest>,
                    UniquePtrMoveOptimizerTestSimpleMergeTest,
                >(
                    TestFactoryImpl::<MoveOptimizerTestSimpleMergeTest>::new_move_optimizer_test_simple_merge_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTestSimpleMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestSimpleMergeTestVtable {
        destroy: MoveOptimizerTestSimpleMergeTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestSimpleMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestSimpleMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSimpleMergeCycleTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestSimpleMergeCycleTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let gap_0 = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let gap_1 = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let last = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        check!(Instruction::are_moves_redundant(gap_0), c"gap_0->AreMovesRedundant()");
        check!(Instruction::are_moves_redundant(gap_1), c"gap_1->AreMovesRedundant()");
        let move_ = *Instruction::parallel_moves_mut(last).add(0);
        check_eq!(
            8,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, move_),
            c"8 == NonRedundantSize(move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(0), Reg(1))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(move, Reg(1), Reg(0))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(move, FPReg(kS128_2, kSimd128), FPReg(kS128_1, kSimd128))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_2, InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F64_1, InstructionSequenceTest::FLOAT64)
            ),
            c"Contains(move, FPReg(kF64_2, kFloat64), FPReg(kF64_1, kFloat64))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_2, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::F32_1, InstructionSequenceTest::FLOAT32)
            ),
            c"Contains(move, FPReg(kF32_2, kFloat32), FPReg(kF32_1, kFloat32))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_CYCLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_simple_merge_cycle_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_CYCLE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SimpleMergeCycle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 243)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 243), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 243), UniquePtrMoveOptimizerTestSimpleMergeCycleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestSimpleMergeCycleTest>, UniquePtrMoveOptimizerTestSimpleMergeCycleTest>(TestFactoryImpl::<MoveOptimizerTestSimpleMergeCycleTest>::new_move_optimizer_test_simple_merge_cycle_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestSimpleMergeCycleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_SIMPLE_MERGE_CYCLE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestSimpleMergeCycleTestVtable {
        destroy: MoveOptimizerTestSimpleMergeCycleTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestSimpleMergeCycleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestSimpleMergeCycleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGapsCanMoveOverInstructionTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestGapsCanMoveOverInstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let const_index: i32 = 1;
        InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, const_index);
        let ctant_def = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            ctant_def,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        let last = InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last,
            InstructionSequenceTest::const_(const_index),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let inst1_start = Instruction::get_parallel_move_mut(ctant_def, GapPosition::START);
        let inst1_end = Instruction::get_parallel_move_mut(ctant_def, GapPosition::END);
        let last_start = Instruction::get_parallel_move_mut(last, GapPosition::START);
        check!(
            inst1_start.is_null()
                || MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, inst1_start) == 0,
            c"inst1_start == nullptr || NonRedundantSize(inst1_start) == 0"
        );
        check!(
            inst1_end.is_null()
                || MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, inst1_end) == 0,
            c"inst1_end == nullptr || NonRedundantSize(inst1_end) == 0"
        );
        let _cmp = cmp_eq_impl_i32_usize(
            2,
            ZoneVector::<*mut MoveOperands>::size(last_start as *const ZoneVector<*mut MoveOperands>),
        );
        rt::check!(_cmp, v8_fatal, c"2 == last_start->size()");
        let mut redundants: i32 = 0;
        let mut assignment: i32 = 0;
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin_mut(last_start as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end_mut(last_start as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::is_redundant(move_) {
                redundants = redundants.wrapping_add(1);
            } else {
                assignment = assignment.wrapping_add(1);
                check!(
                    InstructionOperand::is_register(MoveOperands::destination_mut(move_)),
                    c"move->destination().IsRegister()"
                );
                check!((*MoveOperands::source_mut(move_)).is_constant(), c"move->source().IsConstant()");
            }
        }
        check_eq!(1, redundants, c"1 == redundants");
        check_eq!(1, assignment, c"1 == assignment");
    }
}

pub static MOVE_OPTIMIZER_TEST_GAPS_CAN_MOVE_OVER_INSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_gaps_can_move_over_instruction_test_test_info() {
    *MOVE_OPTIMIZER_TEST_GAPS_CAN_MOVE_OVER_INSTRUCTION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GapsCanMoveOverInstruction".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 294)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 294), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 294), UniquePtrMoveOptimizerTestGapsCanMoveOverInstructionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestGapsCanMoveOverInstructionTest>, UniquePtrMoveOptimizerTestGapsCanMoveOverInstructionTest>(TestFactoryImpl::<MoveOptimizerTestGapsCanMoveOverInstructionTest>::new_move_optimizer_test_gaps_can_move_over_instruction_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestGapsCanMoveOverInstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_GAPS_CAN_MOVE_OVER_INSTRUCTION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestGapsCanMoveOverInstructionTestVtable {
        destroy: MoveOptimizerTestGapsCanMoveOverInstructionTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestGapsCanMoveOverInstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestGapsCanMoveOverInstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestSubsetMovesMergeTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestSubsetMovesMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let last_move_b1 = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(3, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let last_move_b2 = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let last = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let last_move = *Instruction::parallel_moves_mut(last).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, last_move),
            c"1 == NonRedundantSize(last_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(last_move, Reg(0), Reg(1))"
        );
        let b1_move = *Instruction::parallel_moves_mut(last_move_b1).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, b1_move),
            c"1 == NonRedundantSize(b1_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(3, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(2), Reg(3))"
        );
        let b2_move = *Instruction::parallel_moves_mut(last_move_b2).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, b2_move),
            c"1 == NonRedundantSize(b2_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                b2_move,
                InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b2_move, Reg(4), Reg(5))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_SUBSET_MOVES_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_subset_moves_merge_test_test_info() {
    *MOVE_OPTIMIZER_TEST_SUBSET_MOVES_MERGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SubsetMovesMerge".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 331)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 331), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 331), UniquePtrMoveOptimizerTestSubsetMovesMergeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestSubsetMovesMergeTest>, UniquePtrMoveOptimizerTestSubsetMovesMergeTest>(TestFactoryImpl::<MoveOptimizerTestSubsetMovesMergeTest>::new_move_optimizer_test_subset_moves_merge_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestSubsetMovesMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(MOVE_OPTIMIZER_TEST_SUBSET_MOVES_MERGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestSubsetMovesMergeTestVtable {
        destroy: MoveOptimizerTestSubsetMovesMergeTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestSubsetMovesMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestSubsetMovesMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let last_move_b1 = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let last_move_b2 = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let last = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let last_move = *Instruction::parallel_moves_mut(last).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, last_move),
            c"1 == NonRedundantSize(last_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::reg_i32(4, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(5, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(last_move, Reg(4), Reg(5))"
        );
        let b1_move = *Instruction::parallel_moves_mut(last_move_b1).add(0);
        check_eq!(
            2,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, b1_move),
            c"2 == NonRedundantSize(b1_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(0), Reg(1))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(2), Reg(0))"
        );
        let b2_move = *Instruction::parallel_moves_mut(last_move_b2).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, b2_move),
            c"1 == NonRedundantSize(b2_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_move, Reg(0), Reg(1))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_GAP_CONFLICT_SUBSET_MOVES_DO_NOT_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_gap_conflict_subset_moves_do_not_merge_test_test_info() {
    *MOVE_OPTIMIZER_TEST_GAP_CONFLICT_SUBSET_MOVES_DO_NOT_MERGE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"GapConflictSubsetMovesDoNotMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                367,
            ))
            .0,
            get_type_id_move_optimizer_test(),
            SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                367,
            ),
            UniquePtrMoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest>,
                    UniquePtrMoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest,
                >(TestFactoryImpl::<
                    MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest,
                >::new_move_optimizer_test_gap_conflict_subset_moves_do_not_merge_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_GAP_CONFLICT_SUBSET_MOVES_DO_NOT_MERGE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTestVtable {
        destroy: MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestGapConflictSubsetMovesDoNotMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedDestinationsAreEliminatedTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestClobberedDestinationsAreEliminatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        let first_instr = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        InstructionSequenceTest::emit_oi(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            0,
            std::ptr::null_mut::<TestOperand>(),
        );
        let last_instr = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves_mut(first_instr).add(0);
        check_eq!(
            0,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, first_move),
            c"0 == NonRedundantSize(first_move)"
        );
        let last_move = *Instruction::parallel_moves_mut(last_instr).add(0);
        check_eq!(
            0,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, last_move),
            c"0 == NonRedundantSize(last_move)"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_clobbered_destinations_are_eliminated_test_test_info() {
    *MOVE_OPTIMIZER_TEST_CLOBBERED_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"ClobberedDestinationsAreEliminated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                405,
            ))
            .0,
            get_type_id_move_optimizer_test(),
            SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                405,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                405,
            ),
            UniquePtrMoveOptimizerTestClobberedDestinationsAreEliminatedTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<MoveOptimizerTestClobberedDestinationsAreEliminatedTest>,
                    UniquePtrMoveOptimizerTestClobberedDestinationsAreEliminatedTest,
                >(TestFactoryImpl::<
                    MoveOptimizerTestClobberedDestinationsAreEliminatedTest,
                >::new_move_optimizer_test_clobbered_destinations_are_eliminated_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTestClobberedDestinationsAreEliminatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_CLOBBERED_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestClobberedDestinationsAreEliminatedTestVtable {
        destroy: MoveOptimizerTestClobberedDestinationsAreEliminatedTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestClobberedDestinationsAreEliminatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestClobberedDestinationsAreEliminatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        let first_instr = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::fp_reg(4, InstructionSequenceTest::FLOAT64),
            InstructionSequenceTest::fp_reg(1, InstructionSequenceTest::FLOAT64),
            GapPosition::START,
        );
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            // We clobber q0 below. This is aliased by d0, d1, s0, s1, s2, and s3.
            // Add moves to registers s2 and s3.
            MoveOptimizerTest::add_move(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::fp_reg(10, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(0, InstructionSequenceTest::FLOAT32),
                GapPosition::START,
            );
            MoveOptimizerTest::add_move(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::fp_reg(11, InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::fp_reg(1, InstructionSequenceTest::FLOAT32),
                GapPosition::START,
            );
        }
        // Clobbers output register 0.
        InstructionSequenceTest::emit_oi(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fp_reg(0, InstructionSequenceTest::SIMD128),
            0,
            std::ptr::null_mut::<TestOperand>(),
        );
        let last_instr = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves_mut(first_instr).add(0);
        check_eq!(
            0,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, first_move),
            c"0 == NonRedundantSize(first_move)"
        );
        let last_move = *Instruction::parallel_moves_mut(last_instr).add(0);
        check_eq!(
            0,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, last_move),
            c"0 == NonRedundantSize(last_move)"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_FP_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_clobbered_fp_destinations_are_eliminated_test_test_info() {
    *MOVE_OPTIMIZER_TEST_CLOBBERED_FP_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ClobberedFPDestinationsAreEliminated".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 422)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 422), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 422), UniquePtrMoveOptimizerTestClobberedFPDestinationsAreEliminatedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest>, UniquePtrMoveOptimizerTestClobberedFPDestinationsAreEliminatedTest>(TestFactoryImpl::<MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest>::new_move_optimizer_test_clobbered_fp_destinations_are_eliminated_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_CLOBBERED_FP_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestClobberedFPDestinationsAreEliminatedTestVtable {
        destroy: MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestClobberedFPDestinationsAreEliminatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let first_instr = InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        let last_instr = InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        for i in 0..simd128_slots {
            MoveOptimizerTest::add_move(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::reg_i32(i % 2, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(i, InstructionSequenceTest::NO_REP),
                GapPosition::START,
            );
        }
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves_mut(first_instr).add(0);
        check!(
            first_move.is_null()
                || MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, first_move) == 0,
            c"first_move == nullptr || NonRedundantSize(first_move) == 0"
        );
        let last_move = *Instruction::parallel_moves_mut(last_instr).add(0);
        check_eq!(
            2,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, last_move),
            c"2 == NonRedundantSize(last_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_2, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(last_move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128)
            ),
            c"Contains(last_move, FPReg(kS128_1, kSimd128), Slot(kSimd128Slots - 1, kSimd128))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_COMPRESSES_MULTI_SLOT_STACK_DESTINATION_OVER_MULTIPLE_NARROW_SLOTS_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_compresses_multi_slot_stack_destination_over_multiple_narrow_slots_test_test_info()
 {
    *MOVE_OPTIMIZER_TEST_COMPRESSES_MULTI_SLOT_STACK_DESTINATION_OVER_MULTIPLE_NARROW_SLOTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompressesMultiSlotStackDestinationOverMultipleNarrowSlots".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 447)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 447), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 447), UniquePtrMoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest>, UniquePtrMoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest>(TestFactoryImpl::<MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest>::new_move_optimizer_test_compresses_multi_slot_stack_destination_over_multiple_narrow_slots_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) = rt::table!(
            MOVE_OPTIMIZER_TEST_COMPRESSES_MULTI_SLOT_STACK_DESTINATION_OVER_MULTIPLE_NARROW_SLOTS_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
        type_info: std::ptr::null(),
        slots: MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTestVtable {
            destroy: MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest::destroy,
            delete: |p0| unsafe {
                MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: MoveOptimizerTestCompressesMultiSlotStackDestinationOverMultipleNarrowSlotsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            does_register_allocation: |p0| unsafe {
                MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest {
    pub unsafe fn test_body(this: *mut Self) {
        let simd128_slots: i32 = 2;
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let first_instr = InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        for i in 0..simd128_slots {
            MoveOptimizerTest::add_move(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::slot_i32(i, InstructionSequenceTest::NO_REP),
                GapPosition::START,
            );
        }
        InstructionSequenceTest::emit_oi(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            0,
            std::ptr::null_mut::<TestOperand>(),
        );
        let last_instr = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves_mut(first_instr).add(0);
        check_eq!(
            0,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, first_move),
            c"0 == NonRedundantSize(first_move)"
        );
        let last_move = *Instruction::parallel_moves_mut(last_instr).add(0);
        check_eq!(
            0,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, last_move),
            c"0 == NonRedundantSize(last_move)"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_CLOBBERED_MULTI_SLOT_STACK_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_clobbered_multi_slot_stack_destinations_are_eliminated_test_test_info() {
    *MOVE_OPTIMIZER_TEST_CLOBBERED_MULTI_SLOT_STACK_DESTINATIONS_ARE_ELIMINATED_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ClobberedMultiSlotStackDestinationsAreEliminated".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 477)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 477), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 477), UniquePtrMoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest>, UniquePtrMoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest>(TestFactoryImpl::<MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest>::new_move_optimizer_test_clobbered_multi_slot_stack_destinations_are_eliminated_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_CLOBBERED_MULTI_SLOT_STACK_DESTINATIONS_ARE_ELIMINATED_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTestVtable {
        destroy: MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestClobberedMultiSlotStackDestinationsAreEliminatedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest {
    pub unsafe fn test_body(this: *mut Self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::emit_oi(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            0,
            std::ptr::null_mut::<TestOperand>(),
        );
        let write_instr = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            write_instr,
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        let after_instr = InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        // Reading Slot(0) must happen before write_instr overwrites
        // Slot(0..kSimd128Slots-1), so the move cannot migrate down to after_instr.
        let write_move = *Instruction::parallel_moves_mut(write_instr).add(0);
        check_eq!(
            1,
            MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, write_move),
            c"1 == NonRedundantSize(write_move)"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                write_move,
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(write_move, Slot(0), Reg(0))"
        );
        let after_move = *Instruction::parallel_moves_mut(after_instr).add(0);
        check!(
            after_move.is_null()
                || MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, after_move) == 0,
            c"after_move == nullptr || NonRedundantSize(after_move) == 0"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_MULTI_SLOT_STACK_WRITE_BLOCKS_OVERLAPPING_READ_MIGRATION_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_multi_slot_stack_write_blocks_overlapping_read_migration_test_test_info() {
    *MOVE_OPTIMIZER_TEST_MULTI_SLOT_STACK_WRITE_BLOCKS_OVERLAPPING_READ_MIGRATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MultiSlotStackWriteBlocksOverlappingReadMigration".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 497)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 497), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 497), UniquePtrMoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest>, UniquePtrMoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest>(TestFactoryImpl::<MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest>::new_move_optimizer_test_multi_slot_stack_write_blocks_overlapping_read_migration_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_MULTI_SLOT_STACK_WRITE_BLOCKS_OVERLAPPING_READ_MIGRATION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTestVtable {
        destroy: MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestMultiSlotStackWriteBlocksOverlappingReadMigrationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let b1_last = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            b1_last,
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            b1_last,
            InstructionSequenceTest::fp_reg(MoveOptimizerTest::S128_1, InstructionSequenceTest::SIMD128),
            InstructionSequenceTest::slot_i32(simd128_slots - 1, InstructionSequenceTest::SIMD128),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        let b2_last = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::add_move(
            this as *mut MoveOptimizerTest,
            b2_last,
            InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            GapPosition::START,
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        let merge_last = MoveOptimizerTest::last_instruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::optimize(this as *mut MoveOptimizerTest);
        // Slot(0) -> reg(0) cannot be hoisted into the merge block because b1_last
        // overwrites Slot(0..kSimd128Slots-1) in parallel with reading Slot(0).
        let merge_move = *Instruction::parallel_moves_mut(merge_last).add(0);
        check!(
            merge_move.is_null()
                || MoveOptimizerTest::non_redundant_size(this as *mut MoveOptimizerTest, merge_move) == 0,
            c"merge_move == nullptr || NonRedundantSize(merge_move) == 0"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                *Instruction::parallel_moves_mut(b1_last).add(0),
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b1_last->parallel_moves()[0], Slot(0), Reg(0))"
        );
        check!(
            MoveOptimizerTest::contains(
                this as *mut MoveOptimizerTest,
                *Instruction::parallel_moves_mut(b2_last).add(0),
                InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP),
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)
            ),
            c"Contains(b2_last->parallel_moves()[0], Slot(0), Reg(0))"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_MERGE_CONFLICT_WITH_OVERLAPPING_MULTI_SLOT_STACK_MOVE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_merge_conflict_with_overlapping_multi_slot_stack_move_test_test_info() {
    *MOVE_OPTIMIZER_TEST_MERGE_CONFLICT_WITH_OVERLAPPING_MULTI_SLOT_STACK_MOVE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MergeConflictWithOverlappingMultiSlotStackMove".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 521)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 521), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 521), UniquePtrMoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest>, UniquePtrMoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest>(TestFactoryImpl::<MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest>::new_move_optimizer_test_merge_conflict_with_overlapping_multi_slot_stack_move_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_MERGE_CONFLICT_WITH_OVERLAPPING_MULTI_SLOT_STACK_MOVE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTestVtable {
        destroy: MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestMergeConflictWithOverlappingMultiSlotStackMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest {
    pub base: MoveOptimizerTest,
}

impl MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let simd128_slots: i32 = 2;
        if simd128_slots <= 1 {
            return;
        }
        InstructionSequenceTest::wire_blocks(this as *mut InstructionSequenceTest);
        rt::object!(
            assessments = BlockAssessments::construct(
                TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
                0,
                InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest)
            )
        );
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
        BlockAssessments::add_definition(assessments, q0, 10);
        BlockAssessments::add_definition(assessments, r0, 11);
        for i in 0..simd128_slots {
            let narrow = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i).base.base;
            BlockAssessments::add_definition(assessments, narrow, 20 + i);
        }
        // Overwriting with a multi-slot move must drop all covered narrower slots.
        let wide_pm = Zone::make::<ParallelMove>(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            ParallelMove::new(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)),
        );
        ParallelMove::add_move(wide_pm, &raw const q0, &raw const wide_slot);
        BlockAssessments::perform_parallel_moves(assessments, wide_pm);
        let _cmp = cmp_eq_impl_instruction_operand(MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::end_mut(BlockAssessments::map_mut(assessments) as *mut MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>), MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::find_mut_2(BlockAssessments::map_mut(assessments) as *mut MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>, &raw const slot0));
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() == assessments.map().find(slot0)");
        let wide_it = MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::find_mut_2(BlockAssessments::map_mut(assessments) as *mut MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>, &raw const wide_slot);
        let _cmp = cmp_ne_impl_instruction_operand(
            MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::end_mut(
                BlockAssessments::map_mut(assessments)
                    as *mut MapPairZoneAllocator<
                        InstructionOperand,
                        *mut Assessment,
                        OperandAsKeyLess,
                        TreeNodeAssessment,
                    >,
            ),
            wide_it,
        );
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() != wide_it");
        check_eq!(
            10,
            FinalAssessment::virtual_register(FinalAssessment::cast(
                (*MapIteratorAssessment::arrow(&raw const wide_it)).second
            )),
            c"10 == FinalAssessment::cast(wide_it->second)->virtual_register()"
        );
        // Subsequently writing a narrower overlapping slot (index 0) must drop the
        // wider assessment anchored at index kSimd128Slots - 1.
        let narrow_pm = Zone::make::<ParallelMove>(
            TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone),
            ParallelMove::new(TestWithIsolateAndZone::zone(this as *mut TestWithIsolateAndZone)),
        );
        ParallelMove::add_move(narrow_pm, &raw const r0, &raw const slot0);
        BlockAssessments::perform_parallel_moves(assessments, narrow_pm);
        let _cmp = cmp_eq_impl_instruction_operand(MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::end_mut(BlockAssessments::map_mut(assessments) as *mut MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>), MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::find_mut_2(BlockAssessments::map_mut(assessments) as *mut MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>, &raw const wide_slot));
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() == assessments.map().find(wide_slot)");
        let slot0_it = MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::find_mut_2(BlockAssessments::map_mut(assessments) as *mut MapPairZoneAllocator<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>, &raw const slot0);
        let _cmp = cmp_ne_impl_instruction_operand(
            MapPairZoneAllocator::<InstructionOperand, *mut Assessment, OperandAsKeyLess, TreeNodeAssessment>::end_mut(
                BlockAssessments::map_mut(assessments)
                    as *mut MapPairZoneAllocator<
                        InstructionOperand,
                        *mut Assessment,
                        OperandAsKeyLess,
                        TreeNodeAssessment,
                    >,
            ),
            slot0_it,
        );
        rt::check!(_cmp, v8_fatal, c"assessments.map().end() != slot0_it");
        check_eq!(
            11,
            FinalAssessment::virtual_register(FinalAssessment::cast(
                (*MapIteratorAssessment::arrow(&raw const slot0_it)).second
            )),
            c"11 == FinalAssessment::cast(slot0_it->second)->virtual_register()"
        );
    }
}

pub static MOVE_OPTIMIZER_TEST_VERIFIER_DROPS_OVERLAPPING_MULTI_SLOT_STACK_ASSESSMENTS_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_move_optimizer_test_verifier_drops_overlapping_multi_slot_stack_assessments_test_test_info() {
    *MOVE_OPTIMIZER_TEST_VERIFIER_DROPS_OVERLAPPING_MULTI_SLOT_STACK_ASSESSMENTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"VerifierDropsOverlappingMultiSlotStackAssessments".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 554)).0, get_type_id_move_optimizer_test(), SuiteApiResolver::<MoveOptimizerTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 554), SuiteApiResolver::<MoveOptimizerTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(), 554), UniquePtrMoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest>, UniquePtrMoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest>(TestFactoryImpl::<MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest>::new_move_optimizer_test_verifier_drops_overlapping_multi_slot_stack_assessments_test())).0) as *mut TestFactoryBase)
    };
}

impl MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        MoveOptimizerTest::construct(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            rt::table!(MOVE_OPTIMIZER_TEST_VERIFIER_DROPS_OVERLAPPING_MULTI_SLOT_STACK_ASSESSMENTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MoveOptimizerTest::destroy(this as *mut MoveOptimizerTest); }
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
    type_info: std::ptr::null(),
    slots: MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTestVtable {
        destroy: MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest::destroy,
        delete: |p0| unsafe {
            MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: MoveOptimizerTestVerifierDropsOverlappingMultiSlotStackAssessmentsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            MoveOptimizerTest::does_register_allocation(p0 as *const MoveOptimizerTest)
        },
    },
},));
