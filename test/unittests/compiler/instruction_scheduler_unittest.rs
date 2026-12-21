// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/instruction-scheduler-unittest.cc

use std::ptr;
use crate::lib::algorithm::find;
use crate::lib::memory::{UniquePtrInstructionSchedulerTestDeoptInMiddleOfBasicBlockTest, allocator, make_unique};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_ne};
use crate::src::compiler::backend::instruction::{Instruction, InstructionSequence, RpoNumber};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition};
use crate::src::compiler::backend::instruction_scheduler::{InstructionScheduler, ScheduleGraphNode};
use crate::src::compiler::backend::instruction_selector::FlagsContinuation;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::turboshaft::index::OptionalV;
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::InstructionBlocks;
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

/// Create InstructionBlocks with a single block.
pub unsafe fn create_single_block(zone: Ptr<Zone>) -> Ptr<InstructionBlocks> {
    let block = zone.make_instruction_block(
        zone,
        RpoNumber::from_int(0),
        RpoNumber::invalid(),
        RpoNumber::invalid(),
        RpoNumber::invalid(),
        false,
        false,
    );
    let blocks = zone.allocate_array::<InstructionBlocks>(1);
    rt::new_at(blocks, InstructionBlocks::with_size_and_def(1, block, zone));
    blocks
}

/// Wrapper around the InstructionScheduler. Kept in v8::internal::compiler to
/// match `friend class InstructionSchedulerTester` in InstructionScheduler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTester {
    pub zone: Ptr<Zone>,
    pub blocks: Ptr<InstructionBlocks>,
    pub sequence: InstructionSequence,
    pub scheduler: InstructionScheduler,
}

impl InstructionSchedulerTester {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.scheduler.destroy();
        self.sequence.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().blocks = create_single_block(zone);
        self.sequence.construct(isolate, zone, self.blocks);
        self.scheduler.construct(zone, self.sequence.p());
    }

    #[inline]
    pub unsafe fn start_block(&self) { self.scheduler.start_block(RpoNumber::from_int(0)); }

    #[inline]
    pub unsafe fn end_block(&self, instr: Ptr<Instruction>) { self.scheduler.end_block(RpoNumber::from_int(0), instr); }

    #[inline]
    pub unsafe fn add_instruction(&self, instr: Ptr<Instruction>) { self.scheduler.add_instruction(instr); }

    #[inline]
    pub unsafe fn check_has_side_effect(&self, instr: Ptr<Instruction>) {
        let flags = self.scheduler.get_instruction_flags(instr);
        check!(self.scheduler.has_side_effect(flags), c"scheduler_.HasSideEffect(flags)");
    }

    #[inline]
    pub unsafe fn check_is_deopt(&self, instr: Ptr<Instruction>) {
        check!(instr.is_deoptimize_call(), c"instr->IsDeoptimizeCall()");
    }

    #[inline]
    pub unsafe fn check_in_successors(&self, instr: Ptr<Instruction>, successor: Ptr<Instruction>) {
        let node = self.get_node(instr);
        let succ_node = self.get_node(successor);
        let successors = node.successors();
        check_ne!(
            find::<_, _, *mut ScheduleGraphNode>(successors.begin_mut(), successors.end_mut(), succ_node.p()),
            successors.end_mut(),
            c"std::find(successors.begin(), successors.end(), succ_node) != successors.end()"
        );
    }

    #[inline]
    pub unsafe fn get_node(&self, instr: Ptr<Instruction>) -> Ptr<ScheduleGraphNode> {
        for node in rt::values(self.scheduler.graph.begin_mut(), self.scheduler.graph.end_mut()) {
            if node.instruction() == instr {
                return node;
            }
        }
        Ptr::null()
    }
}

impl rt::Destroy for InstructionSchedulerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSchedulerTester) { InstructionSchedulerTester::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest {
    pub base: TestWithIsolateAndZone,
}

rt::derives!(InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest, base: TestWithIsolateAndZone);

impl InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest {
    pub unsafe fn test_body(&self) {
        rt::object!(tester = InstructionSchedulerTester::construct(TestWithIsolate::i_isolate(self), self.zone()));
        tester.start_block();
        let mut jmp_opcode = ArchOpcode::ArchJmp as u32;
        let cont = FlagsContinuation::for_deoptimize_for_testing(
            FlagsCondition::Equal,
            DeoptimizeReason::Unknown,
            0,
            FeedbackSource::new(),
            OptionalV::new(),
        );
        jmp_opcode = cont.encode(jmp_opcode);
        let jmp_inst = Instruction::make(self.zone(), jmp_opcode);
        tester.check_is_deopt(jmp_inst);
        tester.add_instruction(jmp_inst);
        let side_effect_inst = Instruction::make(self.zone(), ArchOpcode::ArchPrepareTailCall as u32);
        tester.check_has_side_effect(side_effect_inst);
        tester.add_instruction(side_effect_inst);
        let other_jmp_inst = Instruction::make(self.zone(), jmp_opcode);
        tester.check_is_deopt(other_jmp_inst);
        tester.add_instruction(other_jmp_inst);
        // Check that an instruction with a side effect is a successor of the deopt.
        tester.check_in_successors(jmp_inst, side_effect_inst);
        // Check that the second deopt is a successor of the first deopt.
        tester.check_in_successors(jmp_inst, other_jmp_inst);
        // Check that the second deopt is a successor of the side-effect instruction.
        tester.check_in_successors(side_effect_inst, other_jmp_inst);
        // Schedule block.
        let ret_inst = Instruction::make(self.zone(), ArchOpcode::ArchRet as u32);
        tester.end_block(ret_inst);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"InstructionSchedulerTest".p(), rt::zeroed!(allocator<i8>))).0), c"DeoptInMiddleOfBasicBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 80)).0), get_type_id_test_with_isolate_and_zone(), SuiteApiResolver::<TestWithIsolateAndZone>::get_set_up_case_or_suite(c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".p(), 80), SuiteApiResolver::<TestWithIsolateAndZone>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".p(), 80), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrInstructionSchedulerTestDeoptInMiddleOfBasicBlockTest>(TestFactoryImpl::<InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest>::new_instruction_scheduler_test_deopt_in_middle_of_basic_block_test())).0).release().cast())
    };
}

impl InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithIsolateAndZone::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(INSTRUCTION_SCHEDULER_TEST_DEOPT_IN_MIDDLE_OF_BASIC_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithIsolateAndZone::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTestDeoptInMiddleOfBasicBlockTestVtable {
    pub destroy: unsafe fn(*mut InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest),
    pub delete: unsafe fn(*mut InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest),
    pub set_up: unsafe fn(*mut InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest),
    pub tear_down: unsafe fn(*mut InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest),
    pub test_body: unsafe fn(*mut InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest),
    pub setup:
        unsafe fn(*mut InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static INSTRUCTION_SCHEDULER_TEST_DEOPT_IN_MIDDLE_OF_BASIC_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<InstructionSchedulerTestDeoptInMiddleOfBasicBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: InstructionSchedulerTestDeoptInMiddleOfBasicBlockTestVtable {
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
