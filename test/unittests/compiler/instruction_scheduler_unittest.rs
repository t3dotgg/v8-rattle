// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/instruction-scheduler-unittest.cc

use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_68ed5;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_d326};
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpNEImpl_T_T_425_71631};
use crate::src::base::small_vector::base_SmallVector_cb3a9;
use crate::src::compiler::backend::instruction::{Instruction, InstructionBlock, InstructionSequence, RpoNumber};
use crate::src::compiler::backend::instruction_codes::{kArchJmp, kArchPrepareTailCall, kArchRet, kEqual};
use crate::src::compiler::backend::instruction_scheduler::{InstructionScheduler, InstructionScheduler_ScheduleGraphNode};
use crate::src::compiler::backend::instruction_selector::FlagsContinuation;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::turboshaft::index::{EagerFrameState, OptionalV};
use crate::src::deoptimizer::deoptimize_reason::deoptimize_reason;
use crate::src::execution::isolate::Isolate;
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

/// Create InstructionBlocks with a single block.
pub unsafe fn CreateSingleBlock(zone: *mut Zone) -> *mut ZoneVector<*mut InstructionBlock> {
    let block = Zone::New_InstructionBlock(
        zone,
        zone,
        RpoNumber::FromInt(0),
        RpoNumber::Invalid(),
        RpoNumber::Invalid(),
        RpoNumber::Invalid(),
        false,
        false,
    );
    let blocks = Zone::internal_AllocateArray_usize_115_76b27::<ZoneVector<*mut InstructionBlock>>(zone, 1);
    rt::new_at(blocks, ZoneVector::<*mut InstructionBlock>::internal_new_usize_T_Zone_ptr_9f577(1, block, zone));
    blocks
}

/// Wrapper around the InstructionScheduler. Kept in v8::internal::compiler to
/// match `friend class InstructionSchedulerTester` in InstructionScheduler.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTester {
    pub zone_: *mut Zone,
    pub blocks_: *mut ZoneVector<*mut InstructionBlock>,
    pub sequence_: InstructionSequence,
    pub scheduler_: InstructionScheduler,
}

impl rt::Destroy for InstructionSchedulerTester {
    #[inline(always)]
    unsafe fn destroy(this: *mut InstructionSchedulerTester) { InstructionSchedulerTester::dtor(this) }
}

impl InstructionSchedulerTester {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        InstructionScheduler::dtor(&raw mut (*this).scheduler_);
        InstructionSequence::dtor(&raw mut (*this).sequence_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).blocks_ = CreateSingleBlock(zone);
        InstructionSequence::ctor(&raw mut (*this).sequence_, isolate, zone, (*this).blocks_);
        InstructionScheduler::ctor(&raw mut (*this).scheduler_, zone, &raw mut (*this).sequence_);
    }

    #[inline]
    pub unsafe fn StartBlock(this: *mut Self) {
        InstructionScheduler::StartBlock(&raw mut (*this).scheduler_, RpoNumber::FromInt(0));
    }

    #[inline]
    pub unsafe fn EndBlock(this: *mut Self, instr: *mut Instruction) {
        InstructionScheduler::EndBlock(&raw mut (*this).scheduler_, RpoNumber::FromInt(0), instr);
    }

    #[inline]
    pub unsafe fn AddInstruction(this: *mut Self, instr: *mut Instruction) {
        InstructionScheduler::AddInstruction(&raw mut (*this).scheduler_, instr);
    }

    #[inline]
    pub unsafe fn CheckHasSideEffect(this: *mut Self, instr: *mut Instruction) {
        let flags = InstructionScheduler::GetInstructionFlags(&raw const (*this).scheduler_, instr);
        rt::check!(
            InstructionScheduler::HasSideEffect(&raw const (*this).scheduler_, flags),
            V8_Fatal,
            c"scheduler_.HasSideEffect(flags)"
        );
    }

    #[inline]
    pub unsafe fn CheckIsDeopt(this: *mut Self, instr: *mut Instruction) {
        rt::check!(Instruction::IsDeoptimizeCall(instr), V8_Fatal, c"instr->IsDeoptimizeCall()");
    }

    #[inline]
    pub unsafe fn CheckInSuccessors(this: *mut Self, instr: *mut Instruction, successor: *mut Instruction) {
        let node = Self::GetNode(this, instr);
        let succ_node = Self::GetNode(this, successor);
        let successors = InstructionScheduler_ScheduleGraphNode::successors(node);
        let _cmp = base_CmpNEImpl_T_T_425_71631::<*mut InstructionScheduler_ScheduleGraphNode>(
            __Cr_find_T_T_T_232_68ed5::<InstructionScheduler_ScheduleGraphNode>(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    successors as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    successors as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                ),
                &raw const succ_node,
            ),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                successors as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"std::find(successors.begin(), successors.end(), succ_node) != successors.end()");
    }

    #[inline]
    pub unsafe fn GetNode(this: *mut Self, instr: *mut Instruction) -> *mut InstructionScheduler_ScheduleGraphNode {
        for node in rt::values(
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::begin(&raw mut (*this).scheduler_.graph_),
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::end(&raw mut (*this).scheduler_.graph_),
        ) {
            if InstructionScheduler_ScheduleGraphNode::instruction(node) == instr {
                return node;
            }
        }
        std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test),
    pub delete: unsafe fn(*mut InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test),
    pub SetUp: unsafe fn(*mut InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test),
    pub TearDown: unsafe fn(*mut InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test),
    pub TestBody: unsafe fn(*mut InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test),
    pub Setup: unsafe fn(
        *mut InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_vtable {
        destroy: InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test::dtor,
        delete: |p0| unsafe {
            InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(tester, InstructionSchedulerTester);
        InstructionSchedulerTester::ctor(
            tester,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let _tester = rt::guard(tester);
        InstructionSchedulerTester::StartBlock(tester);
        let mut jmp_opcode = kArchJmp;
        let mut cont = FlagsContinuation::ForDeoptimizeForTesting(
            kEqual,
            deoptimize_reason::kUnknown,
            0,
            FeedbackSource::new(),
            OptionalV::<EagerFrameState>::new(),
        );
        jmp_opcode = FlagsContinuation::Encode(&raw mut cont, jmp_opcode);
        let jmp_inst = Instruction::New(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            jmp_opcode,
        );
        InstructionSchedulerTester::CheckIsDeopt(tester, jmp_inst);
        InstructionSchedulerTester::AddInstruction(tester, jmp_inst);
        let side_effect_inst = Instruction::New(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kArchPrepareTailCall,
        );
        InstructionSchedulerTester::CheckHasSideEffect(tester, side_effect_inst);
        InstructionSchedulerTester::AddInstruction(tester, side_effect_inst);
        let other_jmp_inst = Instruction::New(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            jmp_opcode,
        );
        InstructionSchedulerTester::CheckIsDeopt(tester, other_jmp_inst);
        InstructionSchedulerTester::AddInstruction(tester, other_jmp_inst);
        // Check that an instruction with a side effect is a successor of the deopt.
        InstructionSchedulerTester::CheckInSuccessors(tester, jmp_inst, side_effect_inst);
        // Check that the second deopt is a successor of the first deopt.
        InstructionSchedulerTester::CheckInSuccessors(tester, jmp_inst, other_jmp_inst);
        // Check that the second deopt is a successor of the side-effect instruction.
        InstructionSchedulerTester::CheckInSuccessors(tester, side_effect_inst, other_jmp_inst);
        // Schedule block.
        let ret_inst = Instruction::New(
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            kArchRet,
        );
        InstructionSchedulerTester::EndBlock(tester, ret_inst);
    }
}

pub static InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_test_info_() {
    *InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d326);
        <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionSchedulerTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DeoptInMiddleOfBasicBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".as_ptr(),
                80,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/instruction-scheduler-unittest.cc".as_ptr(),
                80,
            ),
            unique_ptr_d326::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test>>(
                    TestFactoryImpl::<InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test>::internal_new_2bac8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionSchedulerTest_DeoptInMiddleOfBasicBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}
