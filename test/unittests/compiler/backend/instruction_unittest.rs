// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/instruction-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrInstructionCodegenTestInstructionAddGapMoveTest, UniquePtrInstructionCodegenTestInstructionBasicTest,
    UniquePtrInstructionCodegenTestInstructionGetBasicBlockTest,
    UniquePtrInstructionCodegenTestInstructionIsGapAt2Test, UniquePtrInstructionCodegenTestInstructionIsGapAtTest,
    UniquePtrInstructionTestInstructionOperandsTest, UniquePtrInstructionTestOperandInterferenceTest,
    UniquePtrInstructionTestPrepareInsertAfterTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::vector::vector;
use crate::src::base::logging::{check, check_2, check_eq, check_eq_2, check_ge, check_ne};
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::{AliasingKind, BITS_PER_BYTE, SYSTEM_POINTER_SIZE};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, ExtendedPolicy, GapPosition, ImmediateOperand, ImmediateType, Instruction,
    InstructionBlock, InstructionOperand, InstructionSequence, LocationKind, MoveOperands, ParallelMove, RpoNumber,
    UnallocatedOperand,
};
use crate::src::compiler::backend::instruction_codes::ArchOpcode;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_instruction_test, get_type_id_test_with_isolate_and_zone,
};
use crate::test_::unittests::test_utils::{TestWithIsolate, TestWithIsolateAndZone, TestWithZone};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_false_2, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

pub const WORD: MachineRepresentation = MachineRepresentation::Word32;

pub const FLOAT: MachineRepresentation = MachineRepresentation::Float32;

pub const DOUBLE: MachineRepresentation = MachineRepresentation::Float64;

pub unsafe fn interfere(
    kind: LocationKind,
    rep1: MachineRepresentation,
    index1: i32,
    rep2: MachineRepresentation,
    index2: i32,
) -> bool {
    AllocatedOperand::new(kind, rep1, index1)
        .interferes_with(Ptr::to(&mut AllocatedOperand::new(kind, rep2, index2).base.base))
}

pub unsafe fn contains(
    moves: Ptr<ZoneVector<Ptr<MoveOperands>>>,
    to: Ptr<InstructionOperand>,
    from: Ptr<InstructionOperand>,
) -> bool {
    for move_ in rt::values(moves.begin(), moves.end()) {
        if move_.destination_mut().equals(to) && move_.source_mut().equals(from) {
            return true;
        }
    }
    false
}

/// A testing helper for the register code abstraction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTester {
    pub isolate: Ptr<Isolate>,
    pub zone: Ptr<Zone>,
    pub graph: TFGraph,
    pub schedule: Schedule,
    pub common: CommonOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub code: Ptr<InstructionSequence>,
}

impl InstructionTester {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        self.m().isolate = isolate;
        self.m().zone = zone;
        self.graph.construct(zone);
        self.schedule.construct(zone, 0);
        self.common.construct(zone);
        self.machine.construct(
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        self.m().code = Ptr::null();
    }

    #[inline]
    pub unsafe fn main_isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline]
    pub unsafe fn main_zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.main_zone() }

    #[inline]
    pub unsafe fn alloc_code(&self) {
        if self.schedule.rpo_order_mut().size() == 0 {
            // Compute the RPO order.
            Scheduler::compute_special_rpo(self.main_zone(), self.schedule.p());
            check_ne!(0, self.schedule.rpo_order_mut().size(), c"0u != schedule.rpo_order()->size()");
        }
        let instruction_blocks = InstructionSequence::instruction_blocks_for(self.main_zone(), self.schedule.p());
        self.m().code =
            self.main_zone().make_instruction_sequence(self.main_isolate(), self.main_zone(), instruction_blocks);
    }

    #[inline]
    pub unsafe fn int32_constant(&self, val: i32) -> Ptr<Node> {
        let node = self.graph.new_node_2(self.common.int32_constant(val));
        self.schedule.add_node(self.schedule.start(), node);
        node
    }

    #[inline]
    pub unsafe fn new_instr(&self) -> i32 {
        let opcode: u32 = 110;
        let instr = Instruction::make(self.zone(), opcode);
        self.code.add_instruction(instr)
    }

    #[inline]
    pub unsafe fn new_nop(&self) -> i32 {
        let instr = Instruction::make(self.zone(), ArchOpcode::ArchNop as u32);
        self.code.add_instruction(instr)
    }

    #[inline]
    pub unsafe fn unallocated(&self, vreg: i32) -> UnallocatedOperand {
        UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, vreg)
    }

    #[inline]
    pub unsafe fn rpo_for(&self, block: Ptr<BasicBlock>) -> RpoNumber { RpoNumber::from_int(block.rpo_number()) }

    #[inline]
    pub unsafe fn block_at(&self, block: Ptr<BasicBlock>) -> Ptr<InstructionBlock> {
        self.code.instruction_block_at_mut(self.rpo_for(block))
    }

    #[inline]
    pub unsafe fn get_basic_block(&self, instruction_index: i32) -> Ptr<BasicBlock> {
        let block = self.code.get_instruction_block(instruction_index);
        *self.schedule.rpo_order_mut().at_mut(block.rpo_number().to_size())
    }

    #[inline]
    pub unsafe fn first_instruction_index(&self, block: Ptr<BasicBlock>) -> i32 {
        self.block_at(block).first_instruction_index()
    }

    #[inline]
    pub unsafe fn last_instruction_index(&self, block: Ptr<BasicBlock>) -> i32 {
        self.block_at(block).last_instruction_index()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest {
    pub base: TestWithZone,
}

rt::derives!(InstructionTest, base: TestWithZone);

impl InstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(INSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithZone::destroy(self); }

    #[inline]
    pub unsafe fn create_parallel_move(
        &self,
        operand_pairs: Ptr<vector<InstructionOperand, allocator<InstructionOperand>>>,
    ) -> Ptr<ParallelMove> {
        let parallel_move = self.zone().make(ParallelMove::new(self.zone()));
        let mut i: usize = 0;
        while i < operand_pairs.size() {
            parallel_move.add_move(operand_pairs.index(i + 1), operand_pairs.index(i));
            i = i.wrapping_add(2);
        }
        parallel_move
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTestVtable {
    pub destroy: unsafe fn(*mut InstructionTest),
    pub delete: unsafe fn(*mut InstructionTest),
    pub set_up: unsafe fn(*mut InstructionTest),
    pub tear_down: unsafe fn(*mut InstructionTest),
    pub test_body: unsafe fn(*mut InstructionTest),
    pub setup: unsafe fn(*mut InstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_TEST_VTABLE: rt::Const<(rt::VTable<InstructionTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionTestVtable {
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
pub struct InstructionTestOperandInterferenceTest {
    pub base: InstructionTest,
}

rt::derives!(InstructionTestOperandInterferenceTest, base: InstructionTest);

impl InstructionTestOperandInterferenceTest {
    pub unsafe fn test_body(&self) {
        // All general registers and slots interfere only with themselves.
        for i in 0..RegisterConfiguration::MAX_GENERAL_REGISTERS {
            expect_true!(
                interfere(LocationKind::REGISTER, WORD, i, WORD, i),
                c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, i)",
                168
            );
            expect_true!(
                interfere(LocationKind::STACK_SLOT, WORD, i, WORD, i),
                c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, i)",
                169
            );
            for j in i + 1..RegisterConfiguration::MAX_GENERAL_REGISTERS {
                expect_false!(
                    interfere(LocationKind::REGISTER, WORD, i, WORD, j),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, j)",
                    171
                );
                expect_false_2!(
                    interfere(LocationKind::STACK_SLOT, WORD, i, WORD, j),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, j)",
                    172
                );
            }
        }
        // 128 bit slots can interfere with other slots at a different index, but
        // never with registers or non-location operands.
        let wide_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, 1);
        expect_false!(
            wide_slot.interferes_with(Ptr::to(&mut ConstantOperand::new(0).base)),
            c"../../test/unittests/compiler/backend/instruction-unittest.cc",
            c"wide_slot.InterferesWith(ConstantOperand(0))",
            180
        );
        expect_false!(
            ConstantOperand::new(0).interferes_with(wide_slot.base.base.p()),
            c"../../test/unittests/compiler/backend/instruction-unittest.cc",
            c"ConstantOperand(0).InterferesWith(wide_slot)",
            181
        );
        expect_false!(
            wide_slot.interferes_with(Ptr::to(&mut ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base)),
            c"../../test/unittests/compiler/backend/instruction-unittest.cc",
            c"wide_slot.InterferesWith( ImmediateOperand(ImmediateOperand::INLINE_INT32, 0))",
            183
        );
        expect_false!(
            wide_slot.interferes_with(Ptr::to(&mut AllocatedOperand::new(LocationKind::REGISTER, WORD, 1).base.base)),
            c"../../test/unittests/compiler/backend/instruction-unittest.cc",
            c"wide_slot.InterferesWith( AllocatedOperand(LocationOperand::REGISTER, kWord, 1))",
            185
        );
        for i in 0..10i32 {
            for j in 0..128 / BITS_PER_BYTE / SYSTEM_POINTER_SIZE {
                expect_true!(
                    interfere(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, i, WORD, i - j),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kWord, i - j)",
                    189
                );
                expect_true!(
                    interfere(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, i, FLOAT, i - j),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kFloat, i - j)",
                    191
                );
                expect_true!(
                    interfere(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, i, DOUBLE, i - j),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kDouble, i - j)",
                    194
                );
                expect_true_2!(interfere(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, i, MachineRepresentation::Simd128, i - j), c"../../test/unittests/compiler/backend/instruction-unittest.cc", c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, MachineRepresentation::kSimd128, i - j)", 197);
            }
        }
        // All FP registers interfere with themselves.
        for i in 0..RegisterConfiguration::MAX_FP_REGISTERS {
            expect_true!(
                interfere(LocationKind::REGISTER, FLOAT, i, FLOAT, i),
                c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                c"Interfere(LocationOperand::REGISTER, kFloat, i, kFloat, i)",
                203
            );
            expect_true!(
                interfere(LocationKind::STACK_SLOT, FLOAT, i, FLOAT, i),
                c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                c"Interfere(LocationOperand::STACK_SLOT, kFloat, i, kFloat, i)",
                204
            );
            expect_true!(
                interfere(LocationKind::REGISTER, DOUBLE, i, DOUBLE, i),
                c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                c"Interfere(LocationOperand::REGISTER, kDouble, i, kDouble, i)",
                205
            );
            expect_true_2!(
                interfere(LocationKind::STACK_SLOT, DOUBLE, i, DOUBLE, i),
                c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                c"Interfere(LocationOperand::STACK_SLOT, kDouble, i, kDouble, i)",
                206
            );
        }
        if !matches!(FP_ALIASING, AliasingKind::Combine) {
            // Simple FP aliasing: interfering registers of different reps have the same
            // index.
            for i in 0..RegisterConfiguration::MAX_FP_REGISTERS {
                expect_true!(
                    interfere(LocationKind::REGISTER, FLOAT, i, DOUBLE, i),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::REGISTER, kFloat, i, kDouble, i)",
                    213
                );
                expect_true!(
                    interfere(LocationKind::REGISTER, DOUBLE, i, FLOAT, i),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i)",
                    214
                );
                for j in i + 1..RegisterConfiguration::MAX_FP_REGISTERS {
                    expect_false!(
                        interfere(LocationKind::REGISTER, WORD, i, WORD, j),
                        c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                        c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, j)",
                        216
                    );
                    expect_false_2!(
                        interfere(LocationKind::STACK_SLOT, WORD, i, WORD, j),
                        c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                        c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, j)",
                        218
                    );
                }
            }
        } else {
            // Complex FP aliasing: sub-registers intefere with containing registers.
            // Test sub-register indices which may not exist on the platform. This is
            // necessary since the GapResolver may split large moves into smaller ones.
            for i in 0..RegisterConfiguration::MAX_FP_REGISTERS {
                expect_true!(
                    interfere(LocationKind::REGISTER, FLOAT, i * 2, DOUBLE, i),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::REGISTER, kFloat, i * 2, kDouble, i)",
                    227
                );
                expect_true!(
                    interfere(LocationKind::REGISTER, FLOAT, i * 2 + 1, DOUBLE, i),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::REGISTER, kFloat, i * 2 + 1, kDouble, i)",
                    229
                );
                expect_true!(
                    interfere(LocationKind::REGISTER, DOUBLE, i, FLOAT, i * 2),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i * 2)",
                    231
                );
                expect_true!(
                    interfere(LocationKind::REGISTER, DOUBLE, i, FLOAT, i * 2 + 1),
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                    c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i * 2 + 1)",
                    233
                );
                for j in i + 1..RegisterConfiguration::MAX_FP_REGISTERS {
                    expect_false!(
                        interfere(LocationKind::REGISTER, FLOAT, i * 2, DOUBLE, j),
                        c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                        c"Interfere(LocationOperand::REGISTER, kFloat, i * 2, kDouble, j)",
                        237
                    );
                    expect_false!(
                        interfere(LocationKind::REGISTER, FLOAT, i * 2 + 1, DOUBLE, j),
                        c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                        c"Interfere(LocationOperand::REGISTER, kFloat, i * 2 + 1, kDouble, j)",
                        239
                    );
                    expect_false!(
                        interfere(LocationKind::REGISTER, DOUBLE, i, FLOAT, j * 2),
                        c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, j * 2)",
                        241
                    );
                    expect_false_2!(
                        interfere(LocationKind::REGISTER, DOUBLE, i, FLOAT, j * 2 + 1),
                        c"../../test/unittests/compiler/backend/instruction-unittest.cc",
                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, j * 2 + 1)",
                        243
                    );
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionTest".p(), rt::zeroed!(allocator<i8>))).0), c"OperandInterference".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 165)).0), get_type_id_instruction_test(), SuiteApiResolver::<InstructionTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 165), SuiteApiResolver::<InstructionTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 165), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionTestOperandInterferenceTest>(TestFactoryImpl::<InstructionTestOperandInterferenceTest>::new_instruction_test_operand_interference_test())).0).release().cast())
    };
}

impl InstructionTestOperandInterferenceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InstructionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_TEST_OPERAND_INTERFERENCE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTestOperandInterferenceTestVtable {
    pub destroy: unsafe fn(*mut InstructionTestOperandInterferenceTest),
    pub delete: unsafe fn(*mut InstructionTestOperandInterferenceTest),
    pub set_up: unsafe fn(*mut InstructionTestOperandInterferenceTest),
    pub tear_down: unsafe fn(*mut InstructionTestOperandInterferenceTest),
    pub test_body: unsafe fn(*mut InstructionTestOperandInterferenceTest),
    pub setup: unsafe fn(*mut InstructionTestOperandInterferenceTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_TEST_OPERAND_INTERFERENCE_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionTestOperandInterferenceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionTestOperandInterferenceTestVtable {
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
pub struct InstructionTestPrepareInsertAfterTest {
    pub base: InstructionTest,
}

rt::derives!(InstructionTestPrepareInsertAfterTest, base: InstructionTest);

impl InstructionTestPrepareInsertAfterTest {
    pub unsafe fn test_body(&self) {
        let r0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 0).base.base;
        let r1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 1).base.base;
        let r2 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 2).base.base;
        let d0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 0).base.base;
        let d1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 1).base.base;
        let d2 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 2).base.base;
        {
            // Moves inserted after should pick up assignments to their sources.
            // Moves inserted after should cause interfering moves to be eliminated.
            let mut to_eliminate = ZoneVector::<Ptr<MoveOperands>>::new(self.zone());
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[r1, /* r1 <- r0 */ r0, r2, /* r2 <- r0 */ r0, d1, /* d1 <- d0 */ d0, d2, /* d2 <- d0 */ d0])));
            let pm = self.create_parallel_move(moves.p());
            let mut m1 = MoveOperands::new(r1, r2); // r2 <- r1
            pm.prepare_insert_after(m1.p(), to_eliminate.p());
            check!(m1.source_mut().equals(r0.p()), c"m1.source().Equals(r0)");
            check!(contains(to_eliminate.p(), r2.p(), r0.p()), c"Contains(&to_eliminate, r2, r0)");
            let mut m2 = MoveOperands::new(d1, d2); // d2 <- d1
            pm.prepare_insert_after(m2.p(), to_eliminate.p());
            check!(m2.source_mut().equals(d0.p()), c"m2.source().Equals(d0)");
            check!(contains(to_eliminate.p(), d2.p(), d0.p()), c"Contains(&to_eliminate, d2, d0)");
        }
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            // Moves inserted after should cause all interfering moves to be eliminated.
            let s0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 0);
            let s1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 1);
            let s2 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 2);
            let mut to_eliminate = ZoneVector::<Ptr<MoveOperands>>::new(self.zone());
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[s0.base.base, /* s0 <- s2 */ s2.base.base, s1.base.base, /* s1 <- s2 */ s2.base.base])));
            let pm = self.create_parallel_move(moves.p());
            let mut m1 = MoveOperands::new(d1, d0); // d0 <- d1
            pm.prepare_insert_after(m1.p(), to_eliminate.p());
            check!(contains(to_eliminate.p(), s0.base.base.p(), s2.base.base.p()), c"Contains(&to_eliminate, s0, s2)");
            check!(contains(to_eliminate.p(), s1.base.base.p(), s2.base.base.p()), c"Contains(&to_eliminate, s1, s2)");
        }
        // Multi-slot stack destinations (such as Simd128) must eliminate all
        // narrower interfering stack moves, even when source replacement is also
        // found in the same ParallelMove.
        let simd128_slots: i32 = 2;
        check_ge!(simd128_slots, 1, c"kSimd128Slots >= 1");
        let q0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Simd128, 0).base.base;
        let q1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Simd128, 1).base.base;
        let s128_top =
            AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, simd128_slots - 1)
                .base
                .base;
        let mut to_eliminate = ZoneVector::<Ptr<MoveOperands>>::new(self.zone());
        rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, moves = vector::from_initializer_list(initializer_list::of(&[q1, q0]))); // q1 <- q0
        for i in 0..simd128_slots {
            let narrow_slot =
                AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i).base.base;
            moves.push_back_copy(narrow_slot);
            moves.push_back_copy(r0);
        }
        let pm = self.create_parallel_move(moves.p());
        let mut m_wide = MoveOperands::new(q1, s128_top); // [stack:top|s128] <- q1
        pm.prepare_insert_after(m_wide.p(), to_eliminate.p());
        check!(m_wide.source_mut().equals(q0.p()), c"m_wide.source().Equals(q0)");
        for i in 0..simd128_slots {
            let narrow_slot =
                AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i).base.base;
            check!(contains(to_eliminate.p(), narrow_slot.p(), r0.p()), c"Contains(&to_eliminate, narrow_slot, r0)");
        }
        // A redundant multi-slot stack move must not eliminate earlier narrower
        // moves.
        let mut redundant_eliminated = ZoneVector::<Ptr<MoveOperands>>::new(self.zone());
        let mut m_redundant = MoveOperands::new(s128_top, s128_top);
        pm.prepare_insert_after(m_redundant.p(), redundant_eliminated.p());
        check!(redundant_eliminated.empty(), c"redundant_eliminated.empty()");
        if simd128_slots > 1 {
            // A shifted multi-slot stack move whose source matches an earlier move's
            // destination AND whose destination partially overlaps that same earlier
            // move's destination must both forward the source and eliminate the
            // overwritten move.
            let s128_shifted =
                AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, simd128_slots)
                    .base
                    .base;
            let mut shifted_eliminated = ZoneVector::<Ptr<MoveOperands>>::new(self.zone());
            rt::scoped!(vector<InstructionOperand, allocator<InstructionOperand>>, prev_moves = vector::from_initializer_list(initializer_list::of(&[s128_top, q0])));
            let pm_shifted = self.create_parallel_move(prev_moves.p());
            let mut m_shifted = MoveOperands::new(s128_top, s128_shifted);
            pm_shifted.prepare_insert_after(m_shifted.p(), shifted_eliminated.p());
            check!(m_shifted.source_mut().equals(q0.p()), c"m_shifted.source().Equals(q0)");
            check!(
                contains(shifted_eliminated.p(), s128_top.p(), q0.p()),
                c"Contains(&shifted_eliminated, s128_top, q0)"
            );
        }
    }
}

pub static INSTRUCTION_TEST_PREPARE_INSERT_AFTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_instruction_test_prepare_insert_after_test_test_info() {
    *INSTRUCTION_TEST_PREPARE_INSERT_AFTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionTest".p(), rt::zeroed!(allocator<i8>))).0), c"PrepareInsertAfter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 249)).0), get_type_id_instruction_test(), SuiteApiResolver::<InstructionTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 249), SuiteApiResolver::<InstructionTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 249), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionTestPrepareInsertAfterTest>(TestFactoryImpl::<InstructionTestPrepareInsertAfterTest>::new_instruction_test_prepare_insert_after_test())).0).release().cast())
    };
}

impl InstructionTestPrepareInsertAfterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InstructionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_TEST_PREPARE_INSERT_AFTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTestPrepareInsertAfterTestVtable {
    pub destroy: unsafe fn(*mut InstructionTestPrepareInsertAfterTest),
    pub delete: unsafe fn(*mut InstructionTestPrepareInsertAfterTest),
    pub set_up: unsafe fn(*mut InstructionTestPrepareInsertAfterTest),
    pub tear_down: unsafe fn(*mut InstructionTestPrepareInsertAfterTest),
    pub test_body: unsafe fn(*mut InstructionTestPrepareInsertAfterTest),
    pub setup: unsafe fn(*mut InstructionTestPrepareInsertAfterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_TEST_PREPARE_INSERT_AFTER_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionTestPrepareInsertAfterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionTestPrepareInsertAfterTestVtable {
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
pub struct InstructionCodegenTestInstructionBasicTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(InstructionCodegenTestInstructionBasicTest, base: TestWithIsolateAndZone);

impl InstructionCodegenTestInstructionBasicTest {
    pub unsafe fn test_body(&self) {
        rt::local!(r = InstructionTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        for i in 0..10i32 {
            r.int32_constant(i); // Add some nodes to the graph.
        }
        let mut last = r.schedule.start();
        for _ in 0..5i32 {
            let block = r.schedule.new_basic_block();
            r.schedule.add_goto(last, block);
            last = block;
        }
        r.alloc_code();
        let blocks = r.schedule.rpo_order_mut();
        check_eq!(
            blocks.size() as i32,
            r.code.instruction_block_count(),
            c"static_cast<int>(blocks->size()) == R.code->InstructionBlockCount()"
        );
        for block in rt::values(blocks.begin_mut(), blocks.end_mut()) {
            check_eq!(
                block.rpo_number(),
                r.block_at(block).rpo_number().to_int(),
                c"block->rpo_number() == R.BlockAt(block)->rpo_number().ToInt()"
            );
            check!(block.loop_end().is_null(), c"!block->loop_end()");
        }
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_BASIC_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_basic_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_BASIC_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstructionBasic".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 371)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 371), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 371), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionCodegenTestInstructionBasicTest>(TestFactoryImpl::<InstructionCodegenTestInstructionBasicTest>::new_instruction_codegen_test_instruction_basic_test())).0).release().cast())
    };
}

impl InstructionCodegenTestInstructionBasicTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_CODEGEN_TEST_INSTRUCTION_BASIC_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionBasicTestVtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTestInstructionBasicTest),
    pub delete: unsafe fn(*mut InstructionCodegenTestInstructionBasicTest),
    pub set_up: unsafe fn(*mut InstructionCodegenTestInstructionBasicTest),
    pub tear_down: unsafe fn(*mut InstructionCodegenTestInstructionBasicTest),
    pub test_body: unsafe fn(*mut InstructionCodegenTestInstructionBasicTest),
    pub setup: unsafe fn(*mut InstructionCodegenTestInstructionBasicTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_BASIC_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTestInstructionBasicTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionCodegenTestInstructionBasicTestVtable {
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
pub struct InstructionCodegenTestInstructionGetBasicBlockTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(InstructionCodegenTestInstructionGetBasicBlockTest, base: TestWithIsolateAndZone);

impl InstructionCodegenTestInstructionGetBasicBlockTest {
    pub unsafe fn test_body(&self) {
        rt::local!(r = InstructionTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let b0 = r.schedule.start();
        let b1 = r.schedule.new_basic_block();
        let b2 = r.schedule.new_basic_block();
        let b3 = r.schedule.end();
        r.schedule.add_goto(b0, b1);
        r.schedule.add_goto(b1, b2);
        r.schedule.add_goto(b2, b3);
        r.alloc_code();
        r.code.start_block(r.rpo_for(b0));
        let i0 = r.new_instr();
        let i1 = r.new_instr();
        r.code.end_block(r.rpo_for(b0));
        r.code.start_block(r.rpo_for(b1));
        let i2 = r.new_instr();
        let i3 = r.new_instr();
        let i4 = r.new_instr();
        let i5 = r.new_instr();
        r.code.end_block(r.rpo_for(b1));
        r.code.start_block(r.rpo_for(b2));
        let i6 = r.new_instr();
        let i7 = r.new_instr();
        let i8_ = r.new_instr();
        r.code.end_block(r.rpo_for(b2));
        r.code.start_block(r.rpo_for(b3));
        r.new_nop();
        r.code.end_block(r.rpo_for(b3));
        check_eq!(b0, r.get_basic_block(i0), c"b0 == R.GetBasicBlock(i0)");
        check_eq!(b0, r.get_basic_block(i1), c"b0 == R.GetBasicBlock(i1)");
        check_eq!(b1, r.get_basic_block(i2), c"b1 == R.GetBasicBlock(i2)");
        check_eq!(b1, r.get_basic_block(i3), c"b1 == R.GetBasicBlock(i3)");
        check_eq!(b1, r.get_basic_block(i4), c"b1 == R.GetBasicBlock(i4)");
        check_eq!(b1, r.get_basic_block(i5), c"b1 == R.GetBasicBlock(i5)");
        check_eq!(b2, r.get_basic_block(i6), c"b2 == R.GetBasicBlock(i6)");
        check_eq!(b2, r.get_basic_block(i7), c"b2 == R.GetBasicBlock(i7)");
        check_eq!(b2, r.get_basic_block(i8_), c"b2 == R.GetBasicBlock(i8)");
        check_eq!(
            b0,
            r.get_basic_block(r.first_instruction_index(b0)),
            c"b0 == R.GetBasicBlock(R.first_instruction_index(b0))"
        );
        check_eq!(
            b0,
            r.get_basic_block(r.last_instruction_index(b0)),
            c"b0 == R.GetBasicBlock(R.last_instruction_index(b0))"
        );
        check_eq!(
            b1,
            r.get_basic_block(r.first_instruction_index(b1)),
            c"b1 == R.GetBasicBlock(R.first_instruction_index(b1))"
        );
        check_eq!(
            b1,
            r.get_basic_block(r.last_instruction_index(b1)),
            c"b1 == R.GetBasicBlock(R.last_instruction_index(b1))"
        );
        check_eq!(
            b2,
            r.get_basic_block(r.first_instruction_index(b2)),
            c"b2 == R.GetBasicBlock(R.first_instruction_index(b2))"
        );
        check_eq!(
            b2,
            r.get_basic_block(r.last_instruction_index(b2)),
            c"b2 == R.GetBasicBlock(R.last_instruction_index(b2))"
        );
        check_eq!(
            b3,
            r.get_basic_block(r.first_instruction_index(b3)),
            c"b3 == R.GetBasicBlock(R.first_instruction_index(b3))"
        );
        check_eq!(
            b3,
            r.get_basic_block(r.last_instruction_index(b3)),
            c"b3 == R.GetBasicBlock(R.last_instruction_index(b3))"
        );
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_GET_BASIC_BLOCK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_get_basic_block_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_GET_BASIC_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstructionGetBasicBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 396)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 396), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 396), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionCodegenTestInstructionGetBasicBlockTest>(TestFactoryImpl::<InstructionCodegenTestInstructionGetBasicBlockTest>::new_instruction_codegen_test_instruction_get_basic_block_test())).0).release().cast())
    };
}

impl InstructionCodegenTestInstructionGetBasicBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_CODEGEN_TEST_INSTRUCTION_GET_BASIC_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionGetBasicBlockTestVtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTestInstructionGetBasicBlockTest),
    pub delete: unsafe fn(*mut InstructionCodegenTestInstructionGetBasicBlockTest),
    pub set_up: unsafe fn(*mut InstructionCodegenTestInstructionGetBasicBlockTest),
    pub tear_down: unsafe fn(*mut InstructionCodegenTestInstructionGetBasicBlockTest),
    pub test_body: unsafe fn(*mut InstructionCodegenTestInstructionGetBasicBlockTest),
    pub setup: unsafe fn(*mut InstructionCodegenTestInstructionGetBasicBlockTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_GET_BASIC_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTestInstructionGetBasicBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionCodegenTestInstructionGetBasicBlockTestVtable {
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
pub struct InstructionCodegenTestInstructionIsGapAtTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(InstructionCodegenTestInstructionIsGapAtTest, base: TestWithIsolateAndZone);

impl InstructionCodegenTestInstructionIsGapAtTest {
    pub unsafe fn test_body(&self) {
        rt::local!(r = InstructionTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let b0 = r.schedule.start();
        r.schedule.add_return(b0, r.int32_constant(1));
        r.alloc_code();
        let i0 = Instruction::make(r.zone(), 100);
        let g = Instruction::make(r.zone(), 103);
        r.code.start_block(r.rpo_for(b0));
        r.code.add_instruction(i0);
        r.code.add_instruction(g);
        r.code.end_block(r.rpo_for(b0));
        check_eq_2!(2, r.code.instructions().size(), c"2 == R.code->instructions().size()");
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_is_gap_at_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstructionIsGapAt".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 454)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 454), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 454), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionCodegenTestInstructionIsGapAtTest>(TestFactoryImpl::<InstructionCodegenTestInstructionIsGapAtTest>::new_instruction_codegen_test_instruction_is_gap_at_test())).0).release().cast())
    };
}

impl InstructionCodegenTestInstructionIsGapAtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionIsGapAtTestVtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAtTest),
    pub delete: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAtTest),
    pub set_up: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAtTest),
    pub tear_down: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAtTest),
    pub test_body: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAtTest),
    pub setup: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTestInstructionIsGapAtTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionCodegenTestInstructionIsGapAtTestVtable {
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
pub struct InstructionCodegenTestInstructionIsGapAt2Test {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(InstructionCodegenTestInstructionIsGapAt2Test, base: TestWithIsolateAndZone);

impl InstructionCodegenTestInstructionIsGapAt2Test {
    pub unsafe fn test_body(&self) {
        rt::local!(r = InstructionTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let b0 = r.schedule.start();
        let b1 = r.schedule.end();
        r.schedule.add_goto(b0, b1);
        r.schedule.add_return(b1, r.int32_constant(1));
        r.alloc_code();
        let i0 = Instruction::make(r.zone(), 100);
        let g = Instruction::make(r.zone(), 103);
        r.code.start_block(r.rpo_for(b0));
        r.code.add_instruction(i0);
        r.code.add_instruction(g);
        r.code.end_block(r.rpo_for(b0));
        let i1 = Instruction::make(r.zone(), 102);
        let g1 = Instruction::make(r.zone(), 104);
        r.code.start_block(r.rpo_for(b1));
        r.code.add_instruction(i1);
        r.code.add_instruction(g1);
        r.code.end_block(r.rpo_for(b1));
        check_eq_2!(4, r.code.instructions().size(), c"4 == R.code->instructions().size()");
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_is_gap_at2_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstructionIsGapAt2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 471)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 471), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 471), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionCodegenTestInstructionIsGapAt2Test>(TestFactoryImpl::<InstructionCodegenTestInstructionIsGapAt2Test>::new_instruction_codegen_test_instruction_is_gap_at2_test())).0).release().cast())
    };
}

impl InstructionCodegenTestInstructionIsGapAt2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionIsGapAt2TestVtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAt2Test),
    pub delete: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAt2Test),
    pub set_up: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAt2Test),
    pub tear_down: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAt2Test),
    pub test_body: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAt2Test),
    pub setup: unsafe fn(*mut InstructionCodegenTestInstructionIsGapAt2Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT2_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTestInstructionIsGapAt2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionCodegenTestInstructionIsGapAt2TestVtable {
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
pub struct InstructionCodegenTestInstructionAddGapMoveTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(InstructionCodegenTestInstructionAddGapMoveTest, base: TestWithIsolateAndZone);

impl InstructionCodegenTestInstructionAddGapMoveTest {
    pub unsafe fn test_body(&self) {
        rt::local!(r = InstructionTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        let b0 = r.schedule.start();
        r.schedule.add_return(b0, r.int32_constant(1));
        r.alloc_code();
        let i0 = Instruction::make(r.zone(), 100);
        let g = Instruction::make(r.zone(), 103);
        r.code.start_block(r.rpo_for(b0));
        r.code.add_instruction(i0);
        r.code.add_instruction(g);
        r.code.end_block(r.rpo_for(b0));
        check_eq_2!(2, r.code.instructions().size(), c"2 == R.code->instructions().size()");
        let mut index: i32 = 0;
        let range = r.code.instructions();
        for instr in rt::values(range.begin(), range.end()) {
            let op1 = r.unallocated(index);
            index = index.wrapping_add(1);
            let op2 = r.unallocated(index);
            index = index.wrapping_add(1);
            instr.get_or_create_parallel_move(GapPosition::START, r.zone()).add_move(op1.base.p(), op2.base.p());
            let move_ = instr.get_parallel_move_mut(GapPosition::START);
            check_2!(move_, c"move");
            check_eq!(1, move_.size(), c"1u == move->size()");
            let cur = *move_.at_mut(0);
            check!(op1.equals(cur.source_mut()), c"op1.Equals(cur->source())");
            check!(op2.equals(cur.destination_mut()), c"op2.Equals(cur->destination())");
        }
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_ADD_GAP_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_add_gap_move_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_ADD_GAP_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionCodegenTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstructionAddGapMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 497)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 497), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 497), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionCodegenTestInstructionAddGapMoveTest>(TestFactoryImpl::<InstructionCodegenTestInstructionAddGapMoveTest>::new_instruction_codegen_test_instruction_add_gap_move_test())).0).release().cast())
    };
}

impl InstructionCodegenTestInstructionAddGapMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_CODEGEN_TEST_INSTRUCTION_ADD_GAP_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionAddGapMoveTestVtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTestInstructionAddGapMoveTest),
    pub delete: unsafe fn(*mut InstructionCodegenTestInstructionAddGapMoveTest),
    pub set_up: unsafe fn(*mut InstructionCodegenTestInstructionAddGapMoveTest),
    pub tear_down: unsafe fn(*mut InstructionCodegenTestInstructionAddGapMoveTest),
    pub test_body: unsafe fn(*mut InstructionCodegenTestInstructionAddGapMoveTest),
    pub setup: unsafe fn(*mut InstructionCodegenTestInstructionAddGapMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_ADD_GAP_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTestInstructionAddGapMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionCodegenTestInstructionAddGapMoveTestVtable {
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
pub struct InstructionTestInstructionOperandsTest {
    pub base: InstructionTest,
}

rt::derives!(InstructionTestInstructionOperandsTest, base: InstructionTest);

impl InstructionTestInstructionOperandsTest {
    pub unsafe fn test_body(&self) {
        let mut i = Instruction::make(self.zone(), 101);
        check_eq!(0, i.output_count() as i32, c"0 == static_cast<int>(i->OutputCount())");
        check_eq!(0, i.input_count() as i32, c"0 == static_cast<int>(i->InputCount())");
        check_eq!(0, i.temp_count() as i32, c"0 == static_cast<int>(i->TempCount())");
        let vreg: i32 = 15;
        let mut outputs: [InstructionOperand; 4] = [
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
        ];
        let mut inputs: [InstructionOperand; 4] = [
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
        ];
        let mut temps: [InstructionOperand; 4] = [
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::with_policy(ExtendedPolicy::MUST_HAVE_REGISTER, vreg).base,
        ];
        let mut i: usize = 0;
        while i < arraysize!(outputs) {
            let mut j: usize = 0;
            while j < arraysize!(inputs) {
                let mut k: usize = 0;
                while k < arraysize!(temps) {
                    let m = Instruction::make_with_output_count(
                        self.zone(),
                        101,
                        i,
                        outputs.p().cast(),
                        j,
                        inputs.p().cast(),
                        k,
                        temps.p().cast(),
                    );
                    check!(i == m.output_count(), c"i == m->OutputCount()");
                    check!(j == m.input_count(), c"j == m->InputCount()");
                    check!(k == m.temp_count(), c"k == m->TempCount()");
                    for z in 0..i {
                        check!(
                            outputs.p().cast::<InstructionOperand>().add(z).equals(m.output_at_mut(z)),
                            c"outputs[z].Equals(*m->OutputAt(z))"
                        );
                    }
                    for z in 0..j {
                        check!(
                            inputs.p().cast::<InstructionOperand>().add(z).equals(m.input_at_mut(z)),
                            c"inputs[z].Equals(*m->InputAt(z))"
                        );
                    }
                    for z in 0..k {
                        check!(
                            temps.p().cast::<InstructionOperand>().add(z).equals(m.temp_at_mut(z)),
                            c"temps[z].Equals(*m->TempAt(z))"
                        );
                    }
                    k += 1;
                }
                j += 1;
            }
            i += 1;
        }
    }
}

pub static INSTRUCTION_TEST_INSTRUCTION_OPERANDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_instruction_test_instruction_operands_test_test_info() {
    *INSTRUCTION_TEST_INSTRUCTION_OPERANDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionTest".p(), rt::zeroed!(allocator<i8>))).0), c"InstructionOperands".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 528)).0), get_type_id_instruction_test(), SuiteApiResolver::<InstructionTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 528), SuiteApiResolver::<InstructionTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/backend/instruction-unittest.cc".p(), 528), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionTestInstructionOperandsTest>(TestFactoryImpl::<InstructionTestInstructionOperandsTest>::new_instruction_test_instruction_operands_test())).0).release().cast())
    };
}

impl InstructionTestInstructionOperandsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InstructionTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_TEST_INSTRUCTION_OPERANDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTestInstructionOperandsTestVtable {
    pub destroy: unsafe fn(*mut InstructionTestInstructionOperandsTest),
    pub delete: unsafe fn(*mut InstructionTestInstructionOperandsTest),
    pub set_up: unsafe fn(*mut InstructionTestInstructionOperandsTest),
    pub tear_down: unsafe fn(*mut InstructionTestInstructionOperandsTest),
    pub test_body: unsafe fn(*mut InstructionTestInstructionOperandsTest),
    pub setup: unsafe fn(*mut InstructionTestInstructionOperandsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_TEST_INSTRUCTION_OPERANDS_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionTestInstructionOperandsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionTestInstructionOperandsTestVtable {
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
