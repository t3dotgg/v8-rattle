// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/instruction-scheduler-unittest.cc

use crate::lib::algorithm::find_ptr;
use crate::lib::memory::{UniquePtrInstructionSchedulerTestDeoptInMiddleOfBasicBlockTest, allocator, make_unique};
use crate::lib::string::basic_string;
use crate::src::base::logging::{check, cmp_ne_impl_ptr, v8_fatal};
use crate::src::base::small_vector::SmallVectorZoneAllocator;
use crate::src::compiler::backend::instruction::{Instruction, InstructionBlock, InstructionSequence, RpoNumber};
use crate::src::compiler::backend::instruction_codes::{ArchOpcode, FlagsCondition};
use crate::src::compiler::backend::instruction_scheduler::{InstructionScheduler, ScheduleGraphNode};
use crate::src::compiler::backend::instruction_selector::FlagsContinuation;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::turboshaft::index::{EagerFrameState, OptionalV};
use crate::src::deoptimizer::deoptimize_reason::DeoptimizeReason;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_test_with_isolate_and_zone;
use crate::test_::unittests::test_utils::{
    WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters, WithIsolateScopeMixinVtable,
    WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

/// Create InstructionBlocks with a single block.
pub unsafe fn create_single_block(zone: *mut Zone) -> *mut ZoneVector<*mut InstructionBlock> {
    let block = Zone::make_instruction_block(
        zone,
        zone,
        RpoNumber::from_int(0),
        RpoNumber::invalid(),
        RpoNumber::invalid(),
        RpoNumber::invalid(),
        false,
        false,
    );
    let blocks = Zone::allocate_array::<ZoneVector<*mut InstructionBlock>>(zone, 1);
    rt::new_at(blocks, ZoneVector::<*mut InstructionBlock>::with_size_and_def(1, block, zone));
    blocks
}

/// Wrapper around the InstructionScheduler. Kept in v8::internal::compiler to
/// match `friend class InstructionSchedulerTester` in InstructionScheduler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTester {
    pub zone: *mut Zone,
    pub blocks: *mut ZoneVector<*mut InstructionBlock>,
    pub sequence: InstructionSequence,
    pub scheduler: InstructionScheduler,
}

impl InstructionSchedulerTester {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        InstructionScheduler::destroy(&raw mut (*this).scheduler);
        InstructionSequence::destroy(&raw mut (*this).sequence);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).blocks = create_single_block(zone);
        InstructionSequence::construct(&raw mut (*this).sequence, isolate, zone, (*this).blocks);
        InstructionScheduler::construct(&raw mut (*this).scheduler, zone, &raw mut (*this).sequence);
    }

    #[inline]
    pub unsafe fn start_block(this: *mut Self) {
        InstructionScheduler::start_block(&raw mut (*this).scheduler, RpoNumber::from_int(0));
    }

    #[inline]
    pub unsafe fn end_block(this: *mut Self, instr: *mut Instruction) {
        InstructionScheduler::end_block(&raw mut (*this).scheduler, RpoNumber::from_int(0), instr);
    }

    #[inline]
    pub unsafe fn add_instruction(this: *mut Self, instr: *mut Instruction) {
        InstructionScheduler::add_instruction(&raw mut (*this).scheduler, instr);
    }

    #[inline]
    pub unsafe fn check_has_side_effect(this: *mut Self, instr: *mut Instruction) {
        let flags = InstructionScheduler::get_instruction_flags(&raw const (*this).scheduler, instr);
        check!(
            InstructionScheduler::has_side_effect(&raw const (*this).scheduler, flags),
            c"scheduler_.HasSideEffect(flags)"
        );
    }

    #[inline]
    pub unsafe fn check_is_deopt(this: *mut Self, instr: *mut Instruction) {
        check!(Instruction::is_deoptimize_call(instr), c"instr->IsDeoptimizeCall()");
    }

    #[inline]
    pub unsafe fn check_in_successors(this: *mut Self, instr: *mut Instruction, successor: *mut Instruction) {
        let node = Self::get_node(this, instr);
        let succ_node = Self::get_node(this, successor);
        let successors = ScheduleGraphNode::successors(node);
        let _cmp = cmp_ne_impl_ptr::<*mut ScheduleGraphNode>(
            find_ptr::<*mut *mut ScheduleGraphNode, *const *mut ScheduleGraphNode, *mut ScheduleGraphNode>(
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::begin(
                    successors as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                ),
                SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(
                    successors as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
                ),
                &raw const succ_node,
            ),
            SmallVectorZoneAllocator::<*mut ScheduleGraphNode, 8>::end(
                successors as *mut SmallVectorZoneAllocator<*mut ScheduleGraphNode, 8>,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"std::find(successors.begin(), successors.end(), succ_node) != successors.end()");
    }

    #[inline]
    pub unsafe fn get_node(this: *mut Self, instr: *mut Instruction) -> *mut ScheduleGraphNode {
        for node in rt::values(
            ZoneVector::<*mut ScheduleGraphNode>::begin(&raw mut (*this).scheduler.graph),
            ZoneVector::<*mut ScheduleGraphNode>::end(&raw mut (*this).scheduler.graph),
        ) {
            if ScheduleGraphNode::instruction(node) == instr {
                return node;
            }
        }
        std::ptr::null_mut::<ScheduleGraphNode>()
    }
}

impl rt::Destroy for InstructionSchedulerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSchedulerTester) { InstructionSchedulerTester::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(tester = InstructionSchedulerTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        InstructionSchedulerTester::start_block(tester);
        let mut jmp_opcode = ArchOpcode::ArchJmp as u32;
        let mut cont = FlagsContinuation::for_deoptimize_for_testing(
            FlagsCondition::Equal,
            DeoptimizeReason::Unknown,
            0,
            FeedbackSource::new(),
            OptionalV::<EagerFrameState>::new(),
        );
        jmp_opcode = FlagsContinuation::encode(&raw mut cont, jmp_opcode);
        let jmp_inst = Instruction::make(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            jmp_opcode,
        );
        InstructionSchedulerTester::check_is_deopt(tester, jmp_inst);
        InstructionSchedulerTester::add_instruction(tester, jmp_inst);
        let side_effect_inst = Instruction::make(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            ArchOpcode::ArchPrepareTailCall as u32,
        );
        InstructionSchedulerTester::check_has_side_effect(tester, side_effect_inst);
        InstructionSchedulerTester::add_instruction(tester, side_effect_inst);
        let other_jmp_inst = Instruction::make(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            jmp_opcode,
        );
        InstructionSchedulerTester::check_is_deopt(tester, other_jmp_inst);
        InstructionSchedulerTester::add_instruction(tester, other_jmp_inst);
        // Check that an instruction with a side effect is a successor of the deopt.
        InstructionSchedulerTester::check_in_successors(tester, jmp_inst, side_effect_inst);
        // Check that the second deopt is a successor of the first deopt.
        InstructionSchedulerTester::check_in_successors(tester, jmp_inst, other_jmp_inst);
        // Check that the second deopt is a successor of the side-effect instruction.
        InstructionSchedulerTester::check_in_successors(tester, side_effect_inst, other_jmp_inst);
        // Schedule block.
        let ret_inst = Instruction::make(
            WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate),
            ArchOpcode::ArchRet as u32,
        );
        InstructionSchedulerTester::end_block(tester, ret_inst);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionSchedulerTestDeoptInMiddleOfBasicBlockTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionSchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DeoptInMiddleOfBasicBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    80,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".as_ptr(),
                80,
            ),
            UniquePtrInstructionSchedulerTestDeoptInMiddleOfBasicBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest>>(TestFactoryImplVtable::<InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest>::new_instruction_scheduler_test_deopt_in_middle_of_basic_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_SCHEDULER_TEST_DEOPT_IN_MIDDLE_OF_BASIC_BLOCK_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: InstructionSchedulerTestDeoptInMiddleOfBasicBlockTestVtable {
        destroy: InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest::destroy,
        delete: |p0| unsafe {
            InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionSchedulerTestDeoptInMiddleOfBasicBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
