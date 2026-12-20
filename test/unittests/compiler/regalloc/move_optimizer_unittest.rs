// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/move-optimizer-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0032, unique_ptr_105d, unique_ptr_15a3, unique_ptr_1689, unique_ptr_1ea5,
    unique_ptr_3049, unique_ptr_3823, unique_ptr_3d2c, unique_ptr_4cab, unique_ptr_9567, unique_ptr_9889,
    unique_ptr_b502, unique_ptr_c0f5, unique_ptr_d343, unique_ptr_dd50, unique_ptr_edbc,
};
use crate::lib::__ostream::basic_ostream::{op_shl_StdoutStream_04b7, op_shl_i8_array_ref};
use crate::lib::__tree::__tree_iterator_02cb;
use crate::lib::map::{__map_iterator, map_b801};
use crate::lib::string::basic_string;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::codegen::machine_type::{MachineRepresentation, machine_representation};
use crate::src::codegen::x64::register_x64::kFPAliasing;
use crate::src::common::globals::aliasing_kind;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Constant, ConstantOperand, Instruction, InstructionOperand, InstructionSequence,
    Instruction_GapPosition, LocationOperand, MoveOperands, ParallelMove,
};
use crate::src::compiler::backend::move_optimizer::MoveOptimizer;
use crate::src::compiler::backend::register_allocator_verifier::{BlockAssessments, FinalAssessment};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest, InstructionSequenceTest_TestOperand,
};
use crate::test_::unittests::copies::src::base::logging::{CmpEQImpl_b641, CmpNEImpl_2600};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_MoveOptimizerTest;
use crate::test_::unittests::test_utils::{TestWithIsolate, WithInternalIsolateMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest {
    pub base: InstructionSequenceTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest),
    pub delete: unsafe fn(*mut MoveOptimizerTest),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest),
    pub Setup: unsafe fn(*mut MoveOptimizerTest) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest) -> bool,
}

pub static MoveOptimizerTest_VTABLE: rt::Const<(rt::VTable<MoveOptimizerTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MoveOptimizerTest_vtable {
            destroy: MoveOptimizerTest::dtor,
            delete: |p0| unsafe {
                MoveOptimizerTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            DoesRegisterAllocation: MoveOptimizerTest::DoesRegisterAllocation,
        },
    },));

impl MoveOptimizerTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionSequenceTest::ctor(this as *mut InstructionSequenceTest);
        *(this as *mut *const rt::Table) = &raw const MoveOptimizerTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionSequenceTest::dtor(this as *mut InstructionSequenceTest); }

    /// FP register indices which don't interfere under simple or complex aliasing.
    pub const kF64_1: i32 = 0;

    pub const kF64_2: i32 = 1;

    pub const kF32_1: i32 = 4;

    pub const kF32_2: i32 = 5;

    pub const kS128_1: i32 = 2;

    pub const kS128_2: i32 = 3;

    #[inline]
    pub unsafe fn LastInstruction(this: *mut Self) -> *mut Instruction {
        *ZoneVector::<*mut Instruction>::back_const(InstructionSequence::instructions(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
        ))
    }

    /// Unlike Const(), which encodes the virtual register only, this registers
    /// an actual constant value for it, as required by paths that inspect the
    /// value (such as the one-instruction-constant heuristic on arm64). Unlike
    /// InstructionSequenceTest::DefineConstant(), it emits no instruction.
    #[inline]
    pub unsafe fn ConstWithValue(this: *mut Self, value: i32) -> InstructionSequenceTest_TestOperand {
        let virtual_register = InstructionSequence::NextVirtualRegister(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        InstructionSequence::AddConstant(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            virtual_register,
            {
                rt::local!(v_1, Constant);
                Constant::ctor(v_1, value);
                *v_1
            },
        );
        InstructionSequenceTest::Const(virtual_register)
    }

    #[inline]
    pub unsafe fn AddMove(
        this: *mut Self,
        instr: *mut Instruction,
        from: InstructionSequenceTest_TestOperand,
        to: InstructionSequenceTest_TestOperand,
        pos: Instruction_GapPosition,
    ) {
        let parallel_move = Instruction::GetOrCreateParallelMove(
            instr,
            pos,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        ParallelMove::AddMove(parallel_move, &Self::ConvertMoveArg(this, from), &Self::ConvertMoveArg(this, to));
    }

    #[inline]
    pub unsafe fn NonRedundantSize(this: *mut Self, moves: *mut ParallelMove) -> i32 {
        let mut i: i32 = 0;
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsRedundant(move_) {
                continue;
            }
            i = i.wrapping_add(1);
        }
        i
    }

    #[inline]
    pub unsafe fn Contains(
        this: *mut Self,
        moves: *mut ParallelMove,
        from_op: InstructionSequenceTest_TestOperand,
        to_op: InstructionSequenceTest_TestOperand,
    ) -> bool {
        let from = Self::ConvertMoveArg(this, from_op);
        let to = Self::ConvertMoveArg(this, to_op);
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(moves as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(moves as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsRedundant(move_) {
                continue;
            }
            if InstructionOperand::Equals(MoveOperands::source(move_), &raw const from)
                && InstructionOperand::Equals(MoveOperands::destination(move_), &raw const to)
            {
                return true;
            }
        }
        false
    }

    /// TODO(dcarney): add a verifier.
    #[inline]
    pub unsafe fn Optimize(this: *mut Self) {
        InstructionSequenceTest::WireBlocks(this as *mut InstructionSequenceTest);
        if (*v8_flags.p()).trace_turbo.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_StdoutStream_04b7(
                    op_shl_i8_array_ref::<StdoutStream, 59>(
                        t_1.live(),
                        c"----- Instruction sequence before move optimization -----\n".as_ptr() as *const [i8; 59],
                    ),
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                );
            }
        }
        rt::local!(move_optimizer, MoveOptimizer);
        MoveOptimizer::ctor(
            move_optimizer,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
        );
        MoveOptimizer::Run(move_optimizer);
        if (*v8_flags.p()).trace_turbo.to_bool() {
            {
                rt::temp!(t_2, StdoutStream);
                StdoutStream::ctor(t_2.p());
                op_shl_StdoutStream_04b7(
                    op_shl_i8_array_ref::<StdoutStream, 58>(
                        t_2.live(),
                        c"----- Instruction sequence after move optimization -----\n".as_ptr() as *const [i8; 58],
                    ),
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                );
            }
        }
    }

    #[inline]
    pub unsafe fn DoesRegisterAllocation(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn ConvertMoveArg(this: *mut Self, op: InstructionSequenceTest_TestOperand) -> InstructionOperand {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(InstructionSequenceTest::kNoValue, op.vreg_.value_);
        rt::check!(_cmp, V8_Fatal, c"kNoValue == op.vreg_.value_");
        let _cmp = CmpNEImpl_i32_i32(InstructionSequenceTest::kNoValue, op.value_);
        rt::check!(_cmp, V8_Fatal, c"kNoValue != op.value_");
        match op.type_ {
            InstructionSequenceTest::kConstant => return ConstantOperand::new(op.value_).base,
            InstructionSequenceTest::kFixedSlot => {
                let rep: MachineRepresentation =
                    if op.rep_ == InstructionSequenceTest::kNoRep { machine_representation::kWord32 } else { op.rep_ };
                return AllocatedOperand::new(LocationOperand::STACK_SLOT, rep, op.value_).base.base;
            }
            InstructionSequenceTest::kFixedRegister => {
                let rep = InstructionSequenceTest::GetCanonicalRep(this as *mut InstructionSequenceTest, op);
                rt::check!(
                    0 <= op.value_
                        && op.value_ < InstructionSequenceTest::GetNumRegs(this as *mut InstructionSequenceTest, rep),
                    V8_Fatal,
                    c"0 <= op.value_ && op.value_ < GetNumRegs(rep)"
                );
                return AllocatedOperand::new(LocationOperand::REGISTER, rep, op.value_).base.base;
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_RemovesRedundant_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_RemovesRedundant_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_RemovesRedundant_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_RemovesRedundant_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_RemovesRedundant_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_RemovesRedundant_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_RemovesRedundant_Test),
    pub Setup: unsafe fn(*mut MoveOptimizerTest_RemovesRedundant_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_RemovesRedundant_Test) -> bool,
}

pub static MoveOptimizerTest_RemovesRedundant_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_RemovesRedundant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_RemovesRedundant_Test_vtable {
        destroy: MoveOptimizerTest_RemovesRedundant_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_RemovesRedundant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_RemovesRedundant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_RemovesRedundant_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_RemovesRedundant_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let first_instr = InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        let last_instr = InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            MoveOptimizerTest::NonRedundantSize(
                this as *mut MoveOptimizerTest,
                *Instruction::parallel_moves(first_instr).add(0),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == NonRedundantSize(first_instr->parallel_moves()[0])");
        let move_ = *Instruction::parallel_moves(last_instr).add(0);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(4, MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, move_));
        rt::check!(_cmp, V8_Fatal, c"4 == NonRedundantSize(move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Reg(0), Reg(1))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
    }
}

pub static MoveOptimizerTest_RemovesRedundant_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_RemovesRedundant_Test_test_info_() {
    *MoveOptimizerTest_RemovesRedundant_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_d343);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"RemovesRedundant".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        107,
                    );
                    t_2.live()
                },
                GetTypeId_MoveOptimizerTest(),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    107,
                ),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    107,
                ),
                unique_ptr_d343::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_RemovesRedundant_Test>>(
                        TestFactoryImpl::<MoveOptimizerTest_RemovesRedundant_Test>::internal_new_84ebb(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MoveOptimizerTest_RemovesRedundant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SplitsConstants_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SplitsConstants_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_SplitsConstants_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_SplitsConstants_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_SplitsConstants_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_SplitsConstants_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_SplitsConstants_Test),
    pub Setup: unsafe fn(*mut MoveOptimizerTest_SplitsConstants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_SplitsConstants_Test) -> bool,
}

pub static MoveOptimizerTest_SplitsConstants_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_SplitsConstants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_SplitsConstants_Test_vtable {
        destroy: MoveOptimizerTest_SplitsConstants_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_SplitsConstants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_SplitsConstants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_SplitsConstants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_SplitsConstants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let gap = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::Const(1),
            InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::Const(1),
            InstructionSequenceTest::Slot_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::Const(1),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            InstructionSequenceTest::Const(1),
            InstructionSequenceTest::Slot_i32(2, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let mut move_ = *Instruction::parallel_moves(gap).add(0);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(1, MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, move_));
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Const(1),
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Const(1), Reg(0))"
        );
        move_ = *Instruction::parallel_moves(gap).add(1);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(3, MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, move_));
        rt::check!(_cmp, V8_Fatal, c"3 == NonRedundantSize(move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Reg(0), Slot(0))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Slot_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Reg(0), Slot(1))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Slot_i32(2, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Reg(0), Slot(2))"
        );
    }
}

pub static MoveOptimizerTest_SplitsConstants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_SplitsConstants_Test_test_info_() {
    *MoveOptimizerTest_SplitsConstants_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0032);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SplitsConstants".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        135,
                    );
                    t_2.live()
                },
                GetTypeId_MoveOptimizerTest(),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    135,
                ),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    135,
                ),
                unique_ptr_0032::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_SplitsConstants_Test>>(
                        TestFactoryImpl::<MoveOptimizerTest_SplitsConstants_Test>::internal_new_c5284(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MoveOptimizerTest_SplitsConstants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_KeepsCheapConstantsIndependent_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_KeepsCheapConstantsIndependent_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_KeepsCheapConstantsIndependent_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_KeepsCheapConstantsIndependent_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_KeepsCheapConstantsIndependent_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_KeepsCheapConstantsIndependent_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_KeepsCheapConstantsIndependent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_KeepsCheapConstantsIndependent_Test) -> bool,
}

pub static MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_vtable {
        destroy: MoveOptimizerTest_KeepsCheapConstantsIndependent_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_KeepsCheapConstantsIndependent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_KeepsCheapConstantsIndependent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_KeepsCheapConstantsIndependent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let gap = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        let cheap = MoveOptimizerTest::ConstWithValue(this as *mut MoveOptimizerTest, 1);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            cheap,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            cheap,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let move_ = *Instruction::parallel_moves(gap).add(0);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(1, MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, move_));
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                cheap,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, cheap, Reg(0))"
        );
        let follow = *Instruction::parallel_moves(gap).add(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, follow),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(follow)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                follow,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(follow, Reg(0), Reg(1))"
        );
    }
}

pub static MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_test_info_() {
    *MoveOptimizerTest_KeepsCheapConstantsIndependent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1689);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"KeepsCheapConstantsIndependent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_1689::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_KeepsCheapConstantsIndependent_Test>>(
                    TestFactoryImpl::<MoveOptimizerTest_KeepsCheapConstantsIndependent_Test>::internal_new_f0b6b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_KeepsCheapConstantsIndependent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_GroupsExpensiveConstants_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_GroupsExpensiveConstants_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_GroupsExpensiveConstants_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_GroupsExpensiveConstants_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_GroupsExpensiveConstants_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_GroupsExpensiveConstants_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_GroupsExpensiveConstants_Test),
    pub Setup:
        unsafe fn(*mut MoveOptimizerTest_GroupsExpensiveConstants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_GroupsExpensiveConstants_Test) -> bool,
}

pub static MoveOptimizerTest_GroupsExpensiveConstants_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_GroupsExpensiveConstants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_GroupsExpensiveConstants_Test_vtable {
        destroy: MoveOptimizerTest_GroupsExpensiveConstants_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_GroupsExpensiveConstants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_GroupsExpensiveConstants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_GroupsExpensiveConstants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_GroupsExpensiveConstants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let gap = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        // 0x12345678 is no single MOVZ/MOVN/ORR-immediate on arm64, so grouping
        // still pays off: materialize once, then copy.
        let expensive = MoveOptimizerTest::ConstWithValue(this as *mut MoveOptimizerTest, 0x12345678);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            expensive,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap,
            expensive,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let move_ = *Instruction::parallel_moves(gap).add(0);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(1, MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, move_));
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                expensive,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, expensive, Reg(0))"
        );
        let follow = *Instruction::parallel_moves(gap).add(1);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, follow),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(follow)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                follow,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(follow, Reg(0), Reg(1))"
        );
    }
}

pub static MoveOptimizerTest_GroupsExpensiveConstants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_GroupsExpensiveConstants_Test_test_info_() {
    *MoveOptimizerTest_GroupsExpensiveConstants_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_15a3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GroupsExpensiveConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    187,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                187,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                187,
            ),
            unique_ptr_15a3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_GroupsExpensiveConstants_Test>>(
                    TestFactoryImpl::<MoveOptimizerTest_GroupsExpensiveConstants_Test>::internal_new_73a8a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_GroupsExpensiveConstants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SimpleMerge_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SimpleMerge_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_SimpleMerge_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_SimpleMerge_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_SimpleMerge_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_SimpleMerge_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_SimpleMerge_Test),
    pub Setup: unsafe fn(*mut MoveOptimizerTest_SimpleMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_SimpleMerge_Test) -> bool,
}

pub static MoveOptimizerTest_SimpleMerge_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_SimpleMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_SimpleMerge_Test_vtable {
        destroy: MoveOptimizerTest_SimpleMerge_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_SimpleMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_SimpleMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_SimpleMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_SimpleMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                2,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                1,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let last = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let move_ = *Instruction::parallel_moves(last).add(0);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(4, MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, move_));
        rt::check!(_cmp, V8_Fatal, c"4 == NonRedundantSize(move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Reg(0), Reg(1))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
    }
}

pub static MoveOptimizerTest_SimpleMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_SimpleMerge_Test_test_info_() {
    *MoveOptimizerTest_SimpleMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1ea5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    208,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                208,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                208,
            ),
            unique_ptr_1ea5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_SimpleMerge_Test>>(TestFactoryImpl::<
                    MoveOptimizerTest_SimpleMerge_Test,
                >::internal_new_032a3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_SimpleMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SimpleMergeCycle_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SimpleMergeCycle_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_SimpleMergeCycle_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_SimpleMergeCycle_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_SimpleMergeCycle_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_SimpleMergeCycle_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_SimpleMergeCycle_Test),
    pub Setup: unsafe fn(*mut MoveOptimizerTest_SimpleMergeCycle_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_SimpleMergeCycle_Test) -> bool,
}

pub static MoveOptimizerTest_SimpleMergeCycle_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_SimpleMergeCycle_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_SimpleMergeCycle_Test_vtable {
        destroy: MoveOptimizerTest_SimpleMergeCycle_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_SimpleMergeCycle_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_SimpleMergeCycle_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_SimpleMergeCycle_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_SimpleMergeCycle_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                2,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let gap_0 = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_0,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                1,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let gap_1 = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            gap_1,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let last = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        rt::check!(Instruction::AreMovesRedundant(gap_0), V8_Fatal, c"gap_0->AreMovesRedundant()");
        rt::check!(Instruction::AreMovesRedundant(gap_1), V8_Fatal, c"gap_1->AreMovesRedundant()");
        let move_ = *Instruction::parallel_moves(last).add(0);
        let _cmp =
            base_CmpEQImpl_T_T_424_52daf(8, MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, move_));
        rt::check!(_cmp, V8_Fatal, c"8 == NonRedundantSize(move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Reg(0), Reg(1))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(move, Reg(1), Reg(0))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kS128_2, kSimd128), FPReg(kS128_1, kSimd128))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF64_1, kFloat64), FPReg(kF64_2, kFloat64))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_2, InstructionSequenceTest::kFloat64),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF64_1, InstructionSequenceTest::kFloat64)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF64_2, kFloat64), FPReg(kF64_1, kFloat64))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF32_1, kFloat32), FPReg(kF32_2, kFloat32))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                move_,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_2, InstructionSequenceTest::kFloat32),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kF32_1, InstructionSequenceTest::kFloat32)
            ),
            V8_Fatal,
            c"Contains(move, FPReg(kF32_2, kFloat32), FPReg(kF32_1, kFloat32))"
        );
    }
}

pub static MoveOptimizerTest_SimpleMergeCycle_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_SimpleMergeCycle_Test_test_info_() {
    *MoveOptimizerTest_SimpleMergeCycle_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_edbc);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleMergeCycle".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        243,
                    );
                    t_2.live()
                },
                GetTypeId_MoveOptimizerTest(),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    243,
                ),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    243,
                ),
                unique_ptr_edbc::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_SimpleMergeCycle_Test>>(
                        TestFactoryImpl::<MoveOptimizerTest_SimpleMergeCycle_Test>::internal_new_d42e1(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MoveOptimizerTest_SimpleMergeCycle_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_GapsCanMoveOverInstruction_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_GapsCanMoveOverInstruction_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_GapsCanMoveOverInstruction_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_GapsCanMoveOverInstruction_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_GapsCanMoveOverInstruction_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_GapsCanMoveOverInstruction_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_GapsCanMoveOverInstruction_Test),
    pub Setup:
        unsafe fn(*mut MoveOptimizerTest_GapsCanMoveOverInstruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_GapsCanMoveOverInstruction_Test) -> bool,
}

pub static MoveOptimizerTest_GapsCanMoveOverInstruction_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_GapsCanMoveOverInstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_GapsCanMoveOverInstruction_Test_vtable {
        destroy: MoveOptimizerTest_GapsCanMoveOverInstruction_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_GapsCanMoveOverInstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_GapsCanMoveOverInstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_GapsCanMoveOverInstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_GapsCanMoveOverInstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let const_index: i32 = 1;
        InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, const_index);
        let ctant_def = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            ctant_def,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        let last = InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last,
            InstructionSequenceTest::Const(const_index),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let inst1_start = Instruction::GetParallelMove(ctant_def, Instruction::START);
        let inst1_end = Instruction::GetParallelMove(ctant_def, Instruction::END);
        let last_start = Instruction::GetParallelMove(last, Instruction::START);
        rt::check!(
            inst1_start.is_null()
                || MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, inst1_start) == 0,
            V8_Fatal,
            c"inst1_start == nullptr || NonRedundantSize(inst1_start) == 0"
        );
        rt::check!(
            inst1_end.is_null() || MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, inst1_end) == 0,
            V8_Fatal,
            c"inst1_end == nullptr || NonRedundantSize(inst1_end) == 0"
        );
        let _cmp = CmpEQImpl_i32_usize(
            2,
            ZoneVector::<*mut MoveOperands>::size(last_start as *const ZoneVector<*mut MoveOperands>),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == last_start->size()");
        let mut redundants: i32 = 0;
        let mut assignment: i32 = 0;
        for move_ in rt::values(
            ZoneVector::<*mut MoveOperands>::begin(last_start as *mut ZoneVector<*mut MoveOperands>),
            ZoneVector::<*mut MoveOperands>::end(last_start as *mut ZoneVector<*mut MoveOperands>),
        ) {
            if MoveOperands::IsRedundant(move_) {
                redundants = redundants.wrapping_add(1);
            } else {
                assignment = assignment.wrapping_add(1);
                rt::check!(
                    InstructionOperand::IsRegister(MoveOperands::destination(move_)),
                    V8_Fatal,
                    c"move->destination().IsRegister()"
                );
                rt::check!((*MoveOperands::source(move_)).IsConstant(), V8_Fatal, c"move->source().IsConstant()");
            }
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, redundants);
        rt::check!(_cmp, V8_Fatal, c"1 == redundants");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(1, assignment);
        rt::check!(_cmp, V8_Fatal, c"1 == assignment");
    }
}

pub static MoveOptimizerTest_GapsCanMoveOverInstruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_GapsCanMoveOverInstruction_Test_test_info_() {
    *MoveOptimizerTest_GapsCanMoveOverInstruction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c0f5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapsCanMoveOverInstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    294,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                294,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                294,
            ),
            unique_ptr_c0f5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_GapsCanMoveOverInstruction_Test>>(
                    TestFactoryImpl::<MoveOptimizerTest_GapsCanMoveOverInstruction_Test>::internal_new_24622(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_GapsCanMoveOverInstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SubsetMovesMerge_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_SubsetMovesMerge_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_SubsetMovesMerge_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_SubsetMovesMerge_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_SubsetMovesMerge_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_SubsetMovesMerge_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_SubsetMovesMerge_Test),
    pub Setup: unsafe fn(*mut MoveOptimizerTest_SubsetMovesMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_SubsetMovesMerge_Test) -> bool,
}

pub static MoveOptimizerTest_SubsetMovesMerge_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_SubsetMovesMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_SubsetMovesMerge_Test_vtable {
        destroy: MoveOptimizerTest_SubsetMovesMerge_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_SubsetMovesMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_SubsetMovesMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_SubsetMovesMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_SubsetMovesMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                2,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let last_move_b1 = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::Reg_i32(2, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(3, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                1,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let last_move_b2 = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::Reg_i32(4, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(5, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let last = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let last_move = *Instruction::parallel_moves(last).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, last_move),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(last_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(last_move, Reg(0), Reg(1))"
        );
        let b1_move = *Instruction::parallel_moves(last_move_b1).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, b1_move),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(b1_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::Reg_i32(2, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(3, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(b1_move, Reg(2), Reg(3))"
        );
        let b2_move = *Instruction::parallel_moves(last_move_b2).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, b2_move),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(b2_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                b2_move,
                InstructionSequenceTest::Reg_i32(4, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(5, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(b2_move, Reg(4), Reg(5))"
        );
    }
}

pub static MoveOptimizerTest_SubsetMovesMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_SubsetMovesMerge_Test_test_info_() {
    *MoveOptimizerTest_SubsetMovesMerge_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_3823);
            <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SubsetMovesMerge".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        331,
                    );
                    t_2.live()
                },
                GetTypeId_MoveOptimizerTest(),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    331,
                ),
                SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                    331,
                ),
                unique_ptr_3823::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_SubsetMovesMerge_Test>>(
                        TestFactoryImpl::<MoveOptimizerTest_SubsetMovesMerge_Test>::internal_new_740a6(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl MoveOptimizerTest_SubsetMovesMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test) -> bool,
}

pub static MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_vtable {
        destroy: MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                2,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let last_move_b1 = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::Reg_i32(2, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b1,
            InstructionSequenceTest::Reg_i32(4, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(5, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                1,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let last_move_b2 = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_move_b2,
            InstructionSequenceTest::Reg_i32(4, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(5, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let last = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let last_move = *Instruction::parallel_moves(last).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, last_move),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(last_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::Reg_i32(4, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(5, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(last_move, Reg(4), Reg(5))"
        );
        let b1_move = *Instruction::parallel_moves(last_move_b1).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, b1_move),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == NonRedundantSize(b1_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(b1_move, Reg(0), Reg(1))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::Reg_i32(2, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(b1_move, Reg(2), Reg(0))"
        );
        let b2_move = *Instruction::parallel_moves(last_move_b2).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, b2_move),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(b2_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                b1_move,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(b1_move, Reg(0), Reg(1))"
        );
    }
}

pub static MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_test_info_() {
    *MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_105d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GapConflictSubsetMovesDoNotMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    367,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                367,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                367,
            ),
            unique_ptr_105d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test>>(
                    TestFactoryImpl::<MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test>::internal_new_9b3d2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_GapConflictSubsetMovesDoNotMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test) -> bool,
}

pub static MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_vtable {
        destroy: MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        let first_instr = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        InstructionSequenceTest::EmitOI(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            0,
            std::ptr::null_mut::<InstructionSequenceTest_TestOperand>(),
        );
        let last_instr = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves(first_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, first_move),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == NonRedundantSize(first_move)");
        let last_move = *Instruction::parallel_moves(last_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, last_move),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == NonRedundantSize(last_move)");
    }
}

pub static MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_test_info_() {
    *MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3049);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClobberedDestinationsAreEliminated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    405,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                405,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                405,
            ),
            unique_ptr_3049::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test>,
                >(TestFactoryImpl::<
                    MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test,
                >::internal_new_39cf0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_ClobberedDestinationsAreEliminated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test) -> bool,
}

pub static MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_vtable {
        destroy: MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        let first_instr = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::FPReg(4, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest::FPReg(1, InstructionSequenceTest::kFloat64),
            Instruction::START,
        );
        if kFPAliasing == aliasing_kind::kCombine {
            // We clobber q0 below. This is aliased by d0, d1, s0, s1, s2, and s3.
            // Add moves to registers s2 and s3.
            MoveOptimizerTest::AddMove(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::FPReg(10, InstructionSequenceTest::kFloat32),
                InstructionSequenceTest::FPReg(0, InstructionSequenceTest::kFloat32),
                Instruction::START,
            );
            MoveOptimizerTest::AddMove(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::FPReg(11, InstructionSequenceTest::kFloat32),
                InstructionSequenceTest::FPReg(1, InstructionSequenceTest::kFloat32),
                Instruction::START,
            );
        }
        // Clobbers output register 0.
        InstructionSequenceTest::EmitOI(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::FPReg(0, InstructionSequenceTest::kSimd128),
            0,
            std::ptr::null_mut::<InstructionSequenceTest_TestOperand>(),
        );
        let last_instr = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves(first_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, first_move),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == NonRedundantSize(first_move)");
        let last_move = *Instruction::parallel_moves(last_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, last_move),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == NonRedundantSize(last_move)");
    }
}

pub static MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_test_info_() {
    *MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b502);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClobberedFPDestinationsAreEliminated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    422,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                422,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                422,
            ),
            unique_ptr_b502::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test>,
                >(TestFactoryImpl::<
                    MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test,
                >::internal_new_d41d3());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_ClobberedFPDestinationsAreEliminated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation:
        unsafe fn(*const MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test) -> bool,
}

pub static MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_vtable {
        destroy: MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSimd128Slots: i32 = 2;
        if kSimd128Slots <= 1 {
            return;
        }
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let first_instr = InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        let last_instr = InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            first_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        for i in 0..kSimd128Slots {
            MoveOptimizerTest::AddMove(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::Reg_i32(i % 2, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Slot_i32(i, InstructionSequenceTest::kNoRep),
                Instruction::START,
            );
        }
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            last_instr,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::Slot_i32(kSimd128Slots.wrapping_sub(1), InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves(first_instr).add(0);
        rt::check!(
            first_move.is_null()
                || MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, first_move) == 0,
            V8_Fatal,
            c"first_move == nullptr || NonRedundantSize(first_move) == 0"
        );
        let last_move = *Instruction::parallel_moves(last_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            2,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, last_move),
        );
        rt::check!(_cmp, V8_Fatal, c"2 == NonRedundantSize(last_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_2, InstructionSequenceTest::kSimd128)
            ),
            V8_Fatal,
            c"Contains(last_move, FPReg(kS128_1, kSimd128), FPReg(kS128_2, kSimd128))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                last_move,
                InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
                InstructionSequenceTest::Slot_i32(kSimd128Slots.wrapping_sub(1), InstructionSequenceTest::kSimd128)
            ),
            V8_Fatal,
            c"Contains(last_move, FPReg(kS128_1, kSimd128), Slot(kSimd128Slots - 1, kSimd128))"
        );
    }
}

pub static MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_test_info_() {
    *MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dd50);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompressesMultiSlotStackDestinationOverMultipleNarrowSlots".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    447,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                447,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                447,
            ),
            unique_ptr_dd50::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test>,
                >(TestFactoryImpl::<
                    MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test,
                >::internal_new_6557b());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_CompressesMultiSlotStackDestinationOverMultipleNarrowSlots_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation:
        unsafe fn(*const MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test) -> bool,
}

pub static MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_vtable {
        destroy: MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSimd128Slots: i32 = 2;
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let first_instr = InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        for i in 0..kSimd128Slots {
            MoveOptimizerTest::AddMove(
                this as *mut MoveOptimizerTest,
                first_instr,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Slot_i32(i, InstructionSequenceTest::kNoRep),
                Instruction::START,
            );
        }
        InstructionSequenceTest::EmitOI(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(kSimd128Slots.wrapping_sub(1), InstructionSequenceTest::kSimd128),
            0,
            std::ptr::null_mut::<InstructionSequenceTest_TestOperand>(),
        );
        let last_instr = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        let first_move = *Instruction::parallel_moves(first_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, first_move),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == NonRedundantSize(first_move)");
        let last_move = *Instruction::parallel_moves(last_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, last_move),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == NonRedundantSize(last_move)");
    }
}

pub static MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_test_info_() {
    *MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9567);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClobberedMultiSlotStackDestinationsAreEliminated".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    477,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                477,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                477,
            ),
            unique_ptr_9567::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test>,
                >(TestFactoryImpl::<
                    MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test,
                >::internal_new_9bac0());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_ClobberedMultiSlotStackDestinationsAreEliminated_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation:
        unsafe fn(*const MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test) -> bool,
}

pub static MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_vtable {
        destroy: MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSimd128Slots: i32 = 2;
        if kSimd128Slots <= 1 {
            return;
        }
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EmitOI(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(kSimd128Slots.wrapping_sub(1), InstructionSequenceTest::kSimd128),
            0,
            std::ptr::null_mut::<InstructionSequenceTest_TestOperand>(),
        );
        let write_instr = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            write_instr,
            InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        let after_instr = InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        // Reading Slot(0) must happen before write_instr overwrites
        // Slot(0..kSimd128Slots-1), so the move cannot migrate down to after_instr.
        let write_move = *Instruction::parallel_moves(write_instr).add(0);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            1,
            MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, write_move),
        );
        rt::check!(_cmp, V8_Fatal, c"1 == NonRedundantSize(write_move)");
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                write_move,
                InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(write_move, Slot(0), Reg(0))"
        );
        let after_move = *Instruction::parallel_moves(after_instr).add(0);
        rt::check!(
            after_move.is_null()
                || MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, after_move) == 0,
            V8_Fatal,
            c"after_move == nullptr || NonRedundantSize(after_move) == 0"
        );
    }
}

pub static MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_test_info_() {
    *MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9889);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MultiSlotStackWriteBlocksOverlappingReadMigration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    497,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                497,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                497,
            ),
            unique_ptr_9889::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test>,
                >(TestFactoryImpl::<
                    MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test,
                >::internal_new_0fc93());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_MultiSlotStackWriteBlocksOverlappingReadMigration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation:
        unsafe fn(*const MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test) -> bool,
}

pub static MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_vtable {
        destroy: MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSimd128Slots: i32 = 2;
        if kSimd128Slots <= 1 {
            return;
        }
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Imm(this as *mut InstructionSequenceTest, 0),
                1,
                2,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                2,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let b1_last = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            b1_last,
            InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            b1_last,
            InstructionSequenceTest::FPReg(MoveOptimizerTest::kS128_1, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest::Slot_i32(kSimd128Slots.wrapping_sub(1), InstructionSequenceTest::kSimd128),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                1,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        let b2_last = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::AddMove(
            this as *mut MoveOptimizerTest,
            b2_last,
            InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            Instruction::START,
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        let merge_last = MoveOptimizerTest::LastInstruction(this as *mut MoveOptimizerTest);
        MoveOptimizerTest::Optimize(this as *mut MoveOptimizerTest);
        // Slot(0) -> Reg(0) cannot be hoisted into the merge block because b1_last
        // overwrites Slot(0..kSimd128Slots-1) in parallel with reading Slot(0).
        let merge_move = *Instruction::parallel_moves(merge_last).add(0);
        rt::check!(
            merge_move.is_null()
                || MoveOptimizerTest::NonRedundantSize(this as *mut MoveOptimizerTest, merge_move) == 0,
            V8_Fatal,
            c"merge_move == nullptr || NonRedundantSize(merge_move) == 0"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                *Instruction::parallel_moves(b1_last).add(0),
                InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(b1_last->parallel_moves()[0], Slot(0), Reg(0))"
        );
        rt::check!(
            MoveOptimizerTest::Contains(
                this as *mut MoveOptimizerTest,
                *Instruction::parallel_moves(b2_last).add(0),
                InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep)
            ),
            V8_Fatal,
            c"Contains(b2_last->parallel_moves()[0], Slot(0), Reg(0))"
        );
    }
}

pub static MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_test_info_() {
    *MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4cab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeConflictWithOverlappingMultiSlotStackMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    521,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                521,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                521,
            ),
            unique_ptr_4cab::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test>,
                >(TestFactoryImpl::<
                    MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test,
                >::internal_new_ebba8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_MergeConflictWithOverlappingMultiSlotStackMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test {
    pub base: MoveOptimizerTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_vtable {
    pub destroy: unsafe fn(*mut MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test),
    pub delete: unsafe fn(*mut MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test),
    pub SetUp: unsafe fn(*mut MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test),
    pub TearDown: unsafe fn(*mut MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test),
    pub TestBody: unsafe fn(*mut MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test),
    pub Setup: unsafe fn(
        *mut MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation:
        unsafe fn(*const MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test) -> bool,
}

pub static MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_VTABLE: rt::Const<(
    rt::VTable<MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_vtable {
        destroy: MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test::dtor,
        delete: |p0| unsafe {
            MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            MoveOptimizerTest::DoesRegisterAllocation(p0 as *const MoveOptimizerTest)
        },
    },
},));

impl MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        MoveOptimizerTest::ctor(this as *mut MoveOptimizerTest);
        *(this as *mut *const rt::Table) =
            &raw const MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kSimd128Slots: i32 = 2;
        if kSimd128Slots <= 1 {
            return;
        }
        InstructionSequenceTest::WireBlocks(this as *mut InstructionSequenceTest);
        rt::local!(assessments, BlockAssessments);
        BlockAssessments::ctor(
            assessments,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            0,
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
        );
        let _assessments = rt::guard(assessments);
        let q0 = AllocatedOperand::new(
            LocationOperand::REGISTER,
            InstructionSequenceTest::kSimd128,
            MoveOptimizerTest::kS128_1,
        )
        .base
        .base;
        let r0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, 0).base.base;
        let slot0 = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, 0).base.base;
        let wide_slot = AllocatedOperand::new(
            LocationOperand::STACK_SLOT,
            InstructionSequenceTest::kSimd128,
            kSimd128Slots.wrapping_sub(1),
        )
        .base
        .base;
        BlockAssessments::AddDefinition(assessments, q0, 10);
        BlockAssessments::AddDefinition(assessments, r0, 11);
        for i in 0..kSimd128Slots {
            let narrow =
                AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, i).base.base;
            BlockAssessments::AddDefinition(assessments, narrow, 20i32.wrapping_add(i));
        }
        // Overwriting with a multi-slot move must drop all covered narrower slots.
        let wide_pm = Zone::internal_New_T_102_41a51::<ParallelMove>(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            ParallelMove::new(WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            )),
        );
        ParallelMove::AddMove(wide_pm, &raw const q0, &raw const wide_slot);
        BlockAssessments::PerformParallelMoves(assessments, wide_pm);
        let _cmp = CmpEQImpl_b641(
            map_b801::end(BlockAssessments::map(assessments) as *mut map_b801),
            map_b801::find_InstructionOperand_ref(
                BlockAssessments::map(assessments) as *mut map_b801,
                &raw const slot0,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"assessments.map().end() == assessments.map().find(slot0)");
        let wide_it = map_b801::find_InstructionOperand_ref(
            BlockAssessments::map(assessments) as *mut map_b801,
            &raw const wide_slot,
        );
        let _cmp = CmpNEImpl_2600(map_b801::end(BlockAssessments::map(assessments) as *mut map_b801), wide_it);
        rt::check!(_cmp, V8_Fatal, c"assessments.map().end() != wide_it");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            10,
            FinalAssessment::virtual_register(FinalAssessment::cast(
                (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const wide_it)).second,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"10 == FinalAssessment::cast(wide_it->second)->virtual_register()");
        // Subsequently writing a narrower overlapping slot (index 0) must drop the
        // wider assessment anchored at index kSimd128Slots - 1.
        let narrow_pm = Zone::internal_New_T_102_41a51::<ParallelMove>(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            ParallelMove::new(WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            )),
        );
        ParallelMove::AddMove(narrow_pm, &raw const r0, &raw const slot0);
        BlockAssessments::PerformParallelMoves(assessments, narrow_pm);
        let _cmp = CmpEQImpl_b641(
            map_b801::end(BlockAssessments::map(assessments) as *mut map_b801),
            map_b801::find_InstructionOperand_ref(
                BlockAssessments::map(assessments) as *mut map_b801,
                &raw const wide_slot,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"assessments.map().end() == assessments.map().find(wide_slot)");
        let slot0_it = map_b801::find_InstructionOperand_ref(
            BlockAssessments::map(assessments) as *mut map_b801,
            &raw const slot0,
        );
        let _cmp = CmpNEImpl_2600(map_b801::end(BlockAssessments::map(assessments) as *mut map_b801), slot0_it);
        rt::check!(_cmp, V8_Fatal, c"assessments.map().end() != slot0_it");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            11,
            FinalAssessment::virtual_register(FinalAssessment::cast(
                (*__map_iterator::<__tree_iterator_02cb>::__Cr_op_arrow_const_f7497(&raw const slot0_it)).second,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"11 == FinalAssessment::cast(slot0_it->second)->virtual_register()");
    }
}

pub static MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_test_info_() {
    *MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3d2c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"MoveOptimizerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"VerifierDropsOverlappingMultiSlotStackAssessments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    554,
                );
                t_2.live()
            },
            GetTypeId_MoveOptimizerTest(),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                554,
            ),
            SuiteApiResolver::<MoveOptimizerTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/move-optimizer-unittest.cc".as_ptr(),
                554,
            ),
            unique_ptr_3d2c::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test>,
                >(TestFactoryImpl::<
                    MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test,
                >::internal_new_bae20());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl MoveOptimizerTest_VerifierDropsOverlappingMultiSlotStackAssessments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { MoveOptimizerTest::dtor(this as *mut MoveOptimizerTest); }
}
