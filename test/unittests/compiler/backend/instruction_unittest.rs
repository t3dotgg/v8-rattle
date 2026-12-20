// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/instruction-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrInstructionCodegenTestInstructionAddGapMoveTest, UniquePtrInstructionCodegenTestInstructionBasicTest,
    UniquePtrInstructionCodegenTestInstructionGetBasicBlockTest,
    UniquePtrInstructionCodegenTestInstructionIsGapAt2Test, UniquePtrInstructionCodegenTestInstructionIsGapAtTest,
    UniquePtrInstructionTestInstructionOperandsTest, UniquePtrInstructionTestOperandInterferenceTest,
    UniquePtrInstructionTestPrepareInsertAfterTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::VectorInstructionOperand;
use crate::src::base::logging::{
    check, check_2, check_eq, check_ge, cmp_eq_impl_i32_usize, cmp_eq_impl_ptr_6, cmp_eq_impl_usize, v8_fatal,
};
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
use crate::test_::unittests::copies::src::base::logging::cmp_ne_impl_u32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    get_type_id_instruction_test, get_type_id_test_with_isolate_and_zone,
};
use crate::test_::unittests::test_utils::{
    WithDefaultPlatformMixinVtable, WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters,
    WithIsolateScopeMixinVtable, WithZoneMixin, WithZoneMixinTestWithIsolate,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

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
    InstructionOperand::interferes_with(
        &AllocatedOperand::new(kind, rep1, index1).base.base,
        &AllocatedOperand::new(kind, rep2, index2).base.base,
    )
}

pub unsafe fn contains(
    moves: *const ZoneVector<*mut MoveOperands>,
    to: *const InstructionOperand,
    from: *const InstructionOperand,
) -> bool {
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(moves),
        ZoneVector::<*mut MoveOperands>::end_const(moves),
    ) {
        if InstructionOperand::equals(MoveOperands::destination_mut(move_), to)
            && InstructionOperand::equals(MoveOperands::source_mut(move_), from)
        {
            return true;
        }
    }
    false
}

/// A testing helper for the register code abstraction.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTester {
    pub isolate: *mut Isolate,
    pub zone: *mut Zone,
    pub graph: TFGraph,
    pub schedule: Schedule,
    pub common: CommonOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub code: *mut InstructionSequence,
}

impl InstructionTester {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).isolate = isolate;
        (*this).zone = zone;
        TFGraph::construct(&raw mut (*this).graph, zone);
        Schedule::construct(&raw mut (*this).schedule, zone, 0);
        CommonOperatorBuilder::construct(&raw mut (*this).common, zone);
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
        (*this).code = std::ptr::null_mut::<InstructionSequence>();
    }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { Self::main_zone(this) }

    #[inline]
    pub unsafe fn alloc_code(this: *mut Self) {
        if ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order(&raw mut (*this).schedule)) == 0 {
            // Compute the RPO order.
            Scheduler::compute_special_rpo(Self::main_zone(this), &raw mut (*this).schedule);
            let _cmp =
                cmp_ne_impl_u32(0, ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order(&raw mut (*this).schedule)));
            rt::check!(_cmp, v8_fatal, c"0u != schedule.rpo_order()->size()");
        }
        let instruction_blocks =
            InstructionSequence::instruction_blocks_for(Self::main_zone(this), &raw const (*this).schedule);
        (*this).code = Zone::make_instruction_sequence(
            Self::main_zone(this),
            Self::main_isolate(this),
            Self::main_zone(this),
            instruction_blocks,
        );
    }

    #[inline]
    pub unsafe fn int32_constant(this: *mut Self, val: i32) -> *mut Node {
        let node = TFGraph::new_node_2(
            &raw mut (*this).graph,
            CommonOperatorBuilder::int32_constant(&raw mut (*this).common, val),
        );
        Schedule::add_node(&raw mut (*this).schedule, Schedule::start(&raw mut (*this).schedule), node);
        node
    }

    #[inline]
    pub unsafe fn new_instr(this: *mut Self) -> i32 {
        let opcode: u32 = 110;
        let instr = Instruction::make(Self::zone(this), opcode);
        InstructionSequence::add_instruction((*this).code, instr)
    }

    #[inline]
    pub unsafe fn new_nop(this: *mut Self) -> i32 {
        let instr = Instruction::make(Self::zone(this), ArchOpcode::ArchNop as u32);
        InstructionSequence::add_instruction((*this).code, instr)
    }

    #[inline]
    pub unsafe fn unallocated(this: *mut Self, vreg: i32) -> UnallocatedOperand {
        UnallocatedOperand::with_policy(ExtendedPolicy::REGISTER_OR_SLOT, vreg)
    }

    #[inline]
    pub unsafe fn rpo_for(this: *mut Self, block: *mut BasicBlock) -> RpoNumber {
        RpoNumber::from_int(BasicBlock::rpo_number(block))
    }

    #[inline]
    pub unsafe fn block_at(this: *mut Self, block: *mut BasicBlock) -> *mut InstructionBlock {
        InstructionSequence::instruction_block_at((*this).code, Self::rpo_for(this, block))
    }

    #[inline]
    pub unsafe fn get_basic_block(this: *mut Self, instruction_index: i32) -> *mut BasicBlock {
        let block =
            InstructionSequence::get_instruction_block((*this).code, instruction_index) as *const InstructionBlock;
        *ZoneVector::<*mut BasicBlock>::at(
            Schedule::rpo_order(&raw mut (*this).schedule),
            InstructionBlock::rpo_number(block).to_size(),
        )
    }

    #[inline]
    pub unsafe fn first_instruction_index(this: *mut Self, block: *mut BasicBlock) -> i32 {
        InstructionBlock::first_instruction_index(Self::block_at(this, block))
    }

    #[inline]
    pub unsafe fn last_instruction_index(this: *mut Self, block: *mut BasicBlock) -> i32 {
        InstructionBlock::last_instruction_index(Self::block_at(this, block))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
}

impl InstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::construct(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const INSTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::destroy(
            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
        );
    }

    #[inline]
    pub unsafe fn create_parallel_move(
        this: *mut Self,
        operand_pairs: *const VectorInstructionOperand,
    ) -> *mut ParallelMove {
        let parallel_move = Zone::make::<ParallelMove>(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            ParallelMove::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            )),
        );
        let mut i: usize = 0;
        while i < VectorInstructionOperand::size(operand_pairs) {
            ParallelMove::add_move(
                parallel_move,
                VectorInstructionOperand::index_const(operand_pairs, i + 1),
                VectorInstructionOperand::index_const(operand_pairs, i),
            );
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
    type_info: std::ptr::null(),
    slots: InstructionTestVtable {
        destroy: InstructionTest::destroy,
        delete: |p0| unsafe {
            InstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTestOperandInterferenceTest {
    pub base: InstructionTest,
}

impl InstructionTestOperandInterferenceTest {
    pub unsafe fn test_body(this: *mut Self) {
        // All general registers and slots interfere only with themselves.
        for i in 0..RegisterConfiguration::MAX_GENERAL_REGISTERS {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(interfere(
                            LocationKind::REGISTER,
                            WORD,
                            i,
                            WORD,
                            i
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            168,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(interfere(
                            LocationKind::STACK_SLOT,
                            WORD,
                            i,
                            WORD,
                            i
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            169,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            for j in i + 1..RegisterConfiguration::MAX_GENERAL_REGISTERS {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::REGISTER,
                                WORD,
                                i,
                                WORD,
                                j
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                171,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, j)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::STACK_SLOT,
                                WORD,
                                i,
                                WORD,
                                j
                            )),
                            expected_result: false
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                172,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, j)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // 128 bit slots can interfere with other slots at a different index, but
        // never with registers or non-location operands.
        let wide_slot = AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, 1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::interferes_with(
                        &raw const wide_slot.base.base,
                        &ConstantOperand::new(0).base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wide_slot.InterferesWith(ConstantOperand(0))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::interferes_with(
                        &ConstantOperand::new(0).base,
                        &raw const wide_slot.base.base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ConstantOperand(0).InterferesWith(wide_slot)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::interferes_with(
                        &raw const wide_slot.base.base,
                        &ImmediateOperand::new(ImmediateType::INLINE_INT32, 0).base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        183,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wide_slot.InterferesWith( ImmediateOperand(ImmediateOperand::INLINE_INT32, 0))"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::interferes_with(
                        &raw const wide_slot.base.base,
                        &AllocatedOperand::new(LocationKind::REGISTER, WORD, 1).base.base
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size: 61,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wide_slot.InterferesWith( AllocatedOperand(LocationOperand::REGISTER, kWord, 1))"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        for i in 0..10i32 {
            for j in 0..128 / BITS_PER_BYTE / SYSTEM_POINTER_SIZE {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::STACK_SLOT,
                                MachineRepresentation::Simd128,
                                i,
                                WORD,
                                i - j
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                189,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kWord, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::STACK_SLOT,
                                MachineRepresentation::Simd128,
                                i,
                                FLOAT,
                                i - j
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                191,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kFloat, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::STACK_SLOT,
                                MachineRepresentation::Simd128,
                                i,
                                DOUBLE,
                                i - j
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                194,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kDouble, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::STACK_SLOT,
                                MachineRepresentation::Simd128,
                                i,
                                MachineRepresentation::Simd128,
                                i - j
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                197,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, MachineRepresentation::kSimd128, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
            }
        }
        // All FP registers interfere with themselves.
        for i in 0..RegisterConfiguration::MAX_FP_REGISTERS {
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(interfere(
                            LocationKind::REGISTER,
                            FLOAT,
                            i,
                            FLOAT,
                            i
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            203,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::REGISTER, kFloat, i, kFloat, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(interfere(
                            LocationKind::STACK_SLOT,
                            FLOAT,
                            i,
                            FLOAT,
                            i
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            204,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::STACK_SLOT, kFloat, i, kFloat, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(interfere(
                            LocationKind::REGISTER,
                            DOUBLE,
                            i,
                            DOUBLE,
                            i
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            205,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::REGISTER, kDouble, i, kDouble, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(interfere(
                            LocationKind::STACK_SLOT,
                            DOUBLE,
                            i,
                            DOUBLE,
                            i
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size: 61,
                                _of: std::marker::PhantomData,
                            },
                            206,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::STACK_SLOT, kDouble, i, kDouble, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        if !matches!(FP_ALIASING, AliasingKind::Combine) {
            // Simple FP aliasing: interfering registers of different reps have the same
            // index.
            for i in 0..RegisterConfiguration::MAX_FP_REGISTERS {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::REGISTER,
                                FLOAT,
                                i,
                                DOUBLE,
                                i
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                213,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kFloat, i, kDouble, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::REGISTER,
                                DOUBLE,
                                i,
                                FLOAT,
                                i
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                214,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                for j in i + 1..RegisterConfiguration::MAX_FP_REGISTERS {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(interfere(
                                    LocationKind::REGISTER,
                                    WORD,
                                    i,
                                    WORD,
                                    j
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    216,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, j)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(interfere(
                                    LocationKind::STACK_SLOT,
                                    WORD,
                                    i,
                                    WORD,
                                    j
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    218,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, j)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        } else {
            // Complex FP aliasing: sub-registers intefere with containing registers.
            // Test sub-register indices which may not exist on the platform. This is
            // necessary since the GapResolver may split large moves into smaller ones.
            for i in 0..RegisterConfiguration::MAX_FP_REGISTERS {
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::REGISTER,
                                FLOAT,
                                i * 2,
                                DOUBLE,
                                i
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                227,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kFloat, i * 2, kDouble, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::REGISTER,
                                FLOAT,
                                i * 2 + 1,
                                DOUBLE,
                                i
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                229,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kFloat, i * 2 + 1, kDouble, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::REGISTER,
                                DOUBLE,
                                i,
                                FLOAT,
                                i * 2
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                231,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i * 2)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                {
                    rt::scoped!(
                        AssertionResultExpectation,
                        gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::from_bool(interfere(
                                LocationKind::REGISTER,
                                DOUBLE,
                                i,
                                FLOAT,
                                i * 2 + 1
                            )),
                            expected_result: true
                        }
                    );
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, basic_string<i8>);
                            rt::temp!(t_3, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct_string_view(
                                t_3.p(),
                                TestPartResultType::NonFatalFailure,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size: 61,
                                    _of: std::marker::PhantomData,
                                },
                                233,
                                <basic_string<i8>>::to_string_view({
                                    get_bool_assertion_failure_message(
                                        t_2.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i * 2 + 1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_2.live()
                                }),
                            );
                            AssertHelper::assign(t_3.live(), a);
                        }
                    }
                }
                for j in i + 1..RegisterConfiguration::MAX_FP_REGISTERS {
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(interfere(
                                    LocationKind::REGISTER,
                                    FLOAT,
                                    i * 2,
                                    DOUBLE,
                                    j
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    237,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kFloat, i * 2, kDouble, j)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(interfere(
                                    LocationKind::REGISTER,
                                    FLOAT,
                                    i * 2 + 1,
                                    DOUBLE,
                                    j
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    239,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kFloat, i * 2 + 1, kDouble, j)"
                                                .as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(interfere(
                                    LocationKind::REGISTER,
                                    DOUBLE,
                                    i,
                                    FLOAT,
                                    j * 2
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    241,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, j * 2)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                    {
                        rt::scoped!(
                            AssertionResultExpectation,
                            gtest_are_ = AssertionResultExpectation {
                                assertion_result: AssertionResult::from_bool(interfere(
                                    LocationKind::REGISTER,
                                    DOUBLE,
                                    i,
                                    FLOAT,
                                    j * 2 + 1
                                )),
                                expected_result: false
                            }
                        );
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t, Message);
                                rt::temp!(t_2, basic_string<i8>);
                                rt::temp!(t_3, AssertHelper);
                                Message::construct(t.p());
                                let a = t.live() as *const Message;
                                AssertHelper::construct_string_view(
                                    t_3.p(),
                                    TestPartResultType::NonFatalFailure,
                                    basic_string_view::<i8, CharTraitsI8> {
                                        __data: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    243,
                                    <basic_string<i8>>::to_string_view({
                                        get_bool_assertion_failure_message(
                                            t_2.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, j * 2 + 1)"
                                                .as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_2.live()
                                    }),
                                );
                                AssertHelper::assign(t_3.live(), a);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionTestOperandInterferenceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OperandInterference".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    165,
                );
                t_2.live()
            },
            get_type_id_instruction_test(),
            SuiteApiResolver::<InstructionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                165,
            ),
            SuiteApiResolver::<InstructionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                165,
            ),
            UniquePtrInstructionTestOperandInterferenceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionTestOperandInterferenceTest>>(TestFactoryImplVtable::<InstructionTestOperandInterferenceTest>::new_instruction_test_operand_interference_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionTestOperandInterferenceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InstructionTest::construct(this as *mut InstructionTest);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_TEST_OPERAND_INTERFERENCE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionTest::destroy(this as *mut InstructionTest); }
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
    type_info: std::ptr::null(),
    slots: InstructionTestOperandInterferenceTestVtable {
        destroy: InstructionTestOperandInterferenceTest::destroy,
        delete: |p0| unsafe {
            InstructionTestOperandInterferenceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionTestOperandInterferenceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTestPrepareInsertAfterTest {
    pub base: InstructionTest,
}

impl InstructionTestPrepareInsertAfterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let r0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 0).base.base;
        let r1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 1).base.base;
        let r2 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Word32, 2).base.base;
        let d0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 0).base.base;
        let d1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 1).base.base;
        let d2 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float64, 2).base.base;
        {
            // Moves inserted after should pick up assignments to their sources.
            // Moves inserted after should cause interfering moves to be eliminated.
            let mut to_eliminate =
                ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ));
            rt::object!(
                moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                    InstructionOperand,
                > {
                    __begin: &[
                        r1, /* r1 <- r0 */ r0, r2, /* r2 <- r0 */ r0, d1, /* d1 <- d0 */ d0, d2,
                        /* d2 <- d0 */ d0
                    ] as *const [InstructionOperand; 8] as *const InstructionOperand,
                    __size: 8
                })
            );
            let pm = InstructionTest::create_parallel_move(this as *mut InstructionTest, moves);
            let mut m1 = MoveOperands::new(r1, r2); // r2 <- r1
            ParallelMove::prepare_insert_after(pm, &raw mut m1, &raw mut to_eliminate);
            check!(
                InstructionOperand::equals(MoveOperands::source_mut(&raw mut m1), &raw const r0),
                c"m1.source().Equals(r0)"
            );
            check!(contains(&raw const to_eliminate, &raw const r2, &raw const r0), c"Contains(&to_eliminate, r2, r0)");
            let mut m2 = MoveOperands::new(d1, d2); // d2 <- d1
            ParallelMove::prepare_insert_after(pm, &raw mut m2, &raw mut to_eliminate);
            check!(
                InstructionOperand::equals(MoveOperands::source_mut(&raw mut m2), &raw const d0),
                c"m2.source().Equals(d0)"
            );
            check!(contains(&raw const to_eliminate, &raw const d2, &raw const d0), c"Contains(&to_eliminate, d2, d0)");
        }
        if matches!(FP_ALIASING, AliasingKind::Combine) {
            // Moves inserted after should cause all interfering moves to be eliminated.
            let s0 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 0);
            let s1 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 1);
            let s2 = AllocatedOperand::new(LocationKind::REGISTER, MachineRepresentation::Float32, 2);
            {
                let mut to_eliminate =
                    ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ));
                rt::object!(
                    moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                        InstructionOperand,
                    > {
                        __begin: &[
                            s0.base.base,
                            /* s0 <- s2 */ s2.base.base,
                            s1.base.base,
                            /* s1 <- s2 */ s2.base.base
                        ] as *const [InstructionOperand; 4]
                            as *const InstructionOperand,
                        __size: 4
                    })
                );
                let pm = InstructionTest::create_parallel_move(this as *mut InstructionTest, moves);
                let mut m1 = MoveOperands::new(d1, d0); // d0 <- d1
                ParallelMove::prepare_insert_after(pm, &raw mut m1, &raw mut to_eliminate);
                check!(
                    contains(&raw const to_eliminate, &raw const s0.base.base, &raw const s2.base.base),
                    c"Contains(&to_eliminate, s0, s2)"
                );
                check!(
                    contains(&raw const to_eliminate, &raw const s1.base.base, &raw const s2.base.base),
                    c"Contains(&to_eliminate, s1, s2)"
                );
            }
        }
        {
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
            let mut to_eliminate =
                ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ));
            rt::object!(
                moves =
                    VectorInstructionOperand::construct_from_initializer_list(initializer_list::<InstructionOperand> {
                        __begin: &[q1, q0] as *const [InstructionOperand; 2] as *const InstructionOperand,
                        __size: 2
                    })
            ); // q1 <- q0
            for i in 0..simd128_slots {
                let narrow_slot =
                    AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i).base.base;
                VectorInstructionOperand::push_back(moves, narrow_slot);
                VectorInstructionOperand::push_back(moves, r0);
            }
            let pm = InstructionTest::create_parallel_move(this as *mut InstructionTest, moves);
            let mut m_wide = MoveOperands::new(q1, s128_top); // [stack:top|s128] <- q1
            ParallelMove::prepare_insert_after(pm, &raw mut m_wide, &raw mut to_eliminate);
            check!(
                InstructionOperand::equals(MoveOperands::source_mut(&raw mut m_wide), &raw const q0),
                c"m_wide.source().Equals(q0)"
            );
            for i in 0..simd128_slots {
                let narrow_slot =
                    AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Word32, i).base.base;
                check!(
                    contains(&raw const to_eliminate, &raw const narrow_slot, &raw const r0),
                    c"Contains(&to_eliminate, narrow_slot, r0)"
                );
            }
            // A redundant multi-slot stack move must not eliminate earlier narrower
            // moves.
            let mut redundant_eliminated =
                ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                ));
            let mut m_redundant = MoveOperands::new(s128_top, s128_top);
            ParallelMove::prepare_insert_after(pm, &raw mut m_redundant, &raw mut redundant_eliminated);
            check!(
                ZoneVector::<*mut MoveOperands>::empty(&raw const redundant_eliminated),
                c"redundant_eliminated.empty()"
            );
            if simd128_slots > 1 {
                // A shifted multi-slot stack move whose source matches an earlier move's
                // destination AND whose destination partially overlaps that same earlier
                // move's destination must both forward the source and eliminate the
                // overwritten move.
                let s128_shifted =
                    AllocatedOperand::new(LocationKind::STACK_SLOT, MachineRepresentation::Simd128, simd128_slots)
                        .base
                        .base;
                let mut shifted_eliminated =
                    ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                    ));
                rt::object!(
                    prev_moves = VectorInstructionOperand::construct_from_initializer_list(initializer_list::<
                        InstructionOperand,
                    > {
                        __begin: &[s128_top, q0] as *const [InstructionOperand; 2] as *const InstructionOperand,
                        __size: 2
                    })
                );
                let pm_shifted = InstructionTest::create_parallel_move(this as *mut InstructionTest, prev_moves);
                let mut m_shifted = MoveOperands::new(s128_top, s128_shifted);
                ParallelMove::prepare_insert_after(pm_shifted, &raw mut m_shifted, &raw mut shifted_eliminated);
                check!(
                    InstructionOperand::equals(MoveOperands::source_mut(&raw mut m_shifted), &raw const q0),
                    c"m_shifted.source().Equals(q0)"
                );
                check!(
                    contains(&raw const shifted_eliminated, &raw const s128_top, &raw const q0),
                    c"Contains(&shifted_eliminated, s128_top, q0)"
                );
            }
        }
    }
}

pub static INSTRUCTION_TEST_PREPARE_INSERT_AFTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_instruction_test_prepare_insert_after_test_test_info() {
    *INSTRUCTION_TEST_PREPARE_INSERT_AFTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionTestPrepareInsertAfterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"PrepareInsertAfter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            get_type_id_instruction_test(),
            SuiteApiResolver::<InstructionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<InstructionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                249,
            ),
            UniquePtrInstructionTestPrepareInsertAfterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionTestPrepareInsertAfterTest>>(TestFactoryImplVtable::<InstructionTestPrepareInsertAfterTest>::new_instruction_test_prepare_insert_after_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionTestPrepareInsertAfterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InstructionTest::construct(this as *mut InstructionTest);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_TEST_PREPARE_INSERT_AFTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionTest::destroy(this as *mut InstructionTest); }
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
    type_info: std::ptr::null(),
    slots: InstructionTestPrepareInsertAfterTestVtable {
        destroy: InstructionTestPrepareInsertAfterTest::destroy,
        delete: |p0| unsafe {
            InstructionTestPrepareInsertAfterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionTestPrepareInsertAfterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionBasicTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl InstructionCodegenTestInstructionBasicTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(r = InstructionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        for i in 0..10i32 {
            InstructionTester::int32_constant(r, i); // Add some nodes to the graph.
        }
        let mut last = Schedule::start(&raw mut (*r).schedule);
        for _ in 0..5i32 {
            let block = Schedule::new_basic_block(&raw mut (*r).schedule);
            Schedule::add_goto(&raw mut (*r).schedule, last, block);
            last = block;
        }
        InstructionTester::alloc_code(r);
        let blocks = Schedule::rpo_order(&raw mut (*r).schedule);
        check_eq!(
            ZoneVector::<*mut BasicBlock>::size(blocks) as i32,
            InstructionSequence::instruction_block_count((*r).code),
            c"static_cast<int>(blocks->size()) == R.code->InstructionBlockCount()"
        );
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(blocks), ZoneVector::<*mut BasicBlock>::end(blocks))
        {
            check_eq!(
                BasicBlock::rpo_number(block),
                InstructionBlock::rpo_number(InstructionTester::block_at(r, block)).to_int(),
                c"block->rpo_number() == R.BlockAt(block)->rpo_number().ToInt()"
            );
            check!(BasicBlock::loop_end(block).is_null(), c"!block->loop_end()");
        }
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_BASIC_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_basic_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_BASIC_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionCodegenTestInstructionBasicTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstructionBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                371,
            ),
            UniquePtrInstructionCodegenTestInstructionBasicTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionCodegenTestInstructionBasicTest>>(TestFactoryImplVtable::<InstructionCodegenTestInstructionBasicTest>::new_instruction_codegen_test_instruction_basic_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTestInstructionBasicTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_CODEGEN_TEST_INSTRUCTION_BASIC_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: InstructionCodegenTestInstructionBasicTestVtable {
        destroy: InstructionCodegenTestInstructionBasicTest::destroy,
        delete: |p0| unsafe {
            InstructionCodegenTestInstructionBasicTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionCodegenTestInstructionBasicTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionGetBasicBlockTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl InstructionCodegenTestInstructionGetBasicBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(r = InstructionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let b0 = Schedule::start(&raw mut (*r).schedule);
        let b1 = Schedule::new_basic_block(&raw mut (*r).schedule);
        let b2 = Schedule::new_basic_block(&raw mut (*r).schedule);
        let b3 = Schedule::end(&raw mut (*r).schedule);
        Schedule::add_goto(&raw mut (*r).schedule, b0, b1);
        Schedule::add_goto(&raw mut (*r).schedule, b1, b2);
        Schedule::add_goto(&raw mut (*r).schedule, b2, b3);
        InstructionTester::alloc_code(r);
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b0));
        let i0 = InstructionTester::new_instr(r);
        let i1 = InstructionTester::new_instr(r);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b0));
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b1));
        let i2 = InstructionTester::new_instr(r);
        let i3 = InstructionTester::new_instr(r);
        let i4 = InstructionTester::new_instr(r);
        let i5 = InstructionTester::new_instr(r);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b1));
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b2));
        let i6 = InstructionTester::new_instr(r);
        let i7 = InstructionTester::new_instr(r);
        let i8_ = InstructionTester::new_instr(r);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b2));
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b3));
        InstructionTester::new_nop(r);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b3));
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b0, InstructionTester::get_basic_block(r, i0));
        rt::check!(_cmp, v8_fatal, c"b0 == R.GetBasicBlock(i0)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b0, InstructionTester::get_basic_block(r, i1));
        rt::check!(_cmp, v8_fatal, c"b0 == R.GetBasicBlock(i1)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b1, InstructionTester::get_basic_block(r, i2));
        rt::check!(_cmp, v8_fatal, c"b1 == R.GetBasicBlock(i2)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b1, InstructionTester::get_basic_block(r, i3));
        rt::check!(_cmp, v8_fatal, c"b1 == R.GetBasicBlock(i3)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b1, InstructionTester::get_basic_block(r, i4));
        rt::check!(_cmp, v8_fatal, c"b1 == R.GetBasicBlock(i4)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b1, InstructionTester::get_basic_block(r, i5));
        rt::check!(_cmp, v8_fatal, c"b1 == R.GetBasicBlock(i5)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b2, InstructionTester::get_basic_block(r, i6));
        rt::check!(_cmp, v8_fatal, c"b2 == R.GetBasicBlock(i6)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b2, InstructionTester::get_basic_block(r, i7));
        rt::check!(_cmp, v8_fatal, c"b2 == R.GetBasicBlock(i7)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(b2, InstructionTester::get_basic_block(r, i8_));
        rt::check!(_cmp, v8_fatal, c"b2 == R.GetBasicBlock(i8)");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b0,
            InstructionTester::get_basic_block(r, InstructionTester::first_instruction_index(r, b0)),
        );
        rt::check!(_cmp, v8_fatal, c"b0 == R.GetBasicBlock(R.first_instruction_index(b0))");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b0,
            InstructionTester::get_basic_block(r, InstructionTester::last_instruction_index(r, b0)),
        );
        rt::check!(_cmp, v8_fatal, c"b0 == R.GetBasicBlock(R.last_instruction_index(b0))");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b1,
            InstructionTester::get_basic_block(r, InstructionTester::first_instruction_index(r, b1)),
        );
        rt::check!(_cmp, v8_fatal, c"b1 == R.GetBasicBlock(R.first_instruction_index(b1))");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b1,
            InstructionTester::get_basic_block(r, InstructionTester::last_instruction_index(r, b1)),
        );
        rt::check!(_cmp, v8_fatal, c"b1 == R.GetBasicBlock(R.last_instruction_index(b1))");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b2,
            InstructionTester::get_basic_block(r, InstructionTester::first_instruction_index(r, b2)),
        );
        rt::check!(_cmp, v8_fatal, c"b2 == R.GetBasicBlock(R.first_instruction_index(b2))");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b2,
            InstructionTester::get_basic_block(r, InstructionTester::last_instruction_index(r, b2)),
        );
        rt::check!(_cmp, v8_fatal, c"b2 == R.GetBasicBlock(R.last_instruction_index(b2))");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b3,
            InstructionTester::get_basic_block(r, InstructionTester::first_instruction_index(r, b3)),
        );
        rt::check!(_cmp, v8_fatal, c"b3 == R.GetBasicBlock(R.first_instruction_index(b3))");
        let _cmp = cmp_eq_impl_ptr_6::<BasicBlock>(
            b3,
            InstructionTester::get_basic_block(r, InstructionTester::last_instruction_index(r, b3)),
        );
        rt::check!(_cmp, v8_fatal, c"b3 == R.GetBasicBlock(R.last_instruction_index(b3))");
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_GET_BASIC_BLOCK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_get_basic_block_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_GET_BASIC_BLOCK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionCodegenTestInstructionGetBasicBlockTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstructionGetBasicBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    396,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                396,
            ),
            UniquePtrInstructionCodegenTestInstructionGetBasicBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionCodegenTestInstructionGetBasicBlockTest>>(TestFactoryImplVtable::<InstructionCodegenTestInstructionGetBasicBlockTest>::new_instruction_codegen_test_instruction_get_basic_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTestInstructionGetBasicBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_CODEGEN_TEST_INSTRUCTION_GET_BASIC_BLOCK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: InstructionCodegenTestInstructionGetBasicBlockTestVtable {
        destroy: InstructionCodegenTestInstructionGetBasicBlockTest::destroy,
        delete: |p0| unsafe {
            InstructionCodegenTestInstructionGetBasicBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionCodegenTestInstructionGetBasicBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionIsGapAtTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl InstructionCodegenTestInstructionIsGapAtTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(r = InstructionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let b0 = Schedule::start(&raw mut (*r).schedule);
        Schedule::add_return(&raw mut (*r).schedule, b0, InstructionTester::int32_constant(r, 1));
        InstructionTester::alloc_code(r);
        let i0 = Instruction::make(InstructionTester::zone(r), 100);
        let g = Instruction::make(InstructionTester::zone(r), 103);
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b0));
        InstructionSequence::add_instruction((*r).code, i0);
        InstructionSequence::add_instruction((*r).code, g);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b0));
        let _cmp = cmp_eq_impl_i32_usize(
            2,
            ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions((*r).code)),
        );
        rt::check!(_cmp, v8_fatal, c"2 == R.code->instructions().size()");
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_is_gap_at_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionCodegenTestInstructionIsGapAtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstructionIsGapAt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    454,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                454,
            ),
            UniquePtrInstructionCodegenTestInstructionIsGapAtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionCodegenTestInstructionIsGapAtTest>>(TestFactoryImplVtable::<InstructionCodegenTestInstructionIsGapAtTest>::new_instruction_codegen_test_instruction_is_gap_at_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTestInstructionIsGapAtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: InstructionCodegenTestInstructionIsGapAtTestVtable {
        destroy: InstructionCodegenTestInstructionIsGapAtTest::destroy,
        delete: |p0| unsafe {
            InstructionCodegenTestInstructionIsGapAtTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionCodegenTestInstructionIsGapAtTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionIsGapAt2Test {
    pub base: WithZoneMixinTestWithIsolate,
}

impl InstructionCodegenTestInstructionIsGapAt2Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(r = InstructionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let b0 = Schedule::start(&raw mut (*r).schedule);
        let b1 = Schedule::end(&raw mut (*r).schedule);
        Schedule::add_goto(&raw mut (*r).schedule, b0, b1);
        Schedule::add_return(&raw mut (*r).schedule, b1, InstructionTester::int32_constant(r, 1));
        InstructionTester::alloc_code(r);
        let i0 = Instruction::make(InstructionTester::zone(r), 100);
        let g = Instruction::make(InstructionTester::zone(r), 103);
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b0));
        InstructionSequence::add_instruction((*r).code, i0);
        InstructionSequence::add_instruction((*r).code, g);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b0));
        let i1 = Instruction::make(InstructionTester::zone(r), 102);
        let g1 = Instruction::make(InstructionTester::zone(r), 104);
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b1));
        InstructionSequence::add_instruction((*r).code, i1);
        InstructionSequence::add_instruction((*r).code, g1);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b1));
        let _cmp = cmp_eq_impl_i32_usize(
            4,
            ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions((*r).code)),
        );
        rt::check!(_cmp, v8_fatal, c"4 == R.code->instructions().size()");
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT2_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_is_gap_at2_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionCodegenTestInstructionIsGapAt2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstructionIsGapAt2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    471,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                471,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                471,
            ),
            UniquePtrInstructionCodegenTestInstructionIsGapAt2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionCodegenTestInstructionIsGapAt2Test>>(TestFactoryImplVtable::<InstructionCodegenTestInstructionIsGapAt2Test>::new_instruction_codegen_test_instruction_is_gap_at2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTestInstructionIsGapAt2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_CODEGEN_TEST_INSTRUCTION_IS_GAP_AT2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: InstructionCodegenTestInstructionIsGapAt2TestVtable {
        destroy: InstructionCodegenTestInstructionIsGapAt2Test::destroy,
        delete: |p0| unsafe {
            InstructionCodegenTestInstructionIsGapAt2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionCodegenTestInstructionIsGapAt2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTestInstructionAddGapMoveTest {
    pub base: WithZoneMixinTestWithIsolate,
}

impl InstructionCodegenTestInstructionAddGapMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(r = InstructionTester::construct(WithIsolateScopeMixinVtable::<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>::i_isolate(this as *const WithIsolateScopeMixinVtable<WithIsolateMixinTestWithPlatformWithDefaultPlatformMixinNoCounters>), WithZoneMixinTestWithIsolate::zone(this as *mut WithZoneMixinTestWithIsolate)));
        let b0 = Schedule::start(&raw mut (*r).schedule);
        Schedule::add_return(&raw mut (*r).schedule, b0, InstructionTester::int32_constant(r, 1));
        InstructionTester::alloc_code(r);
        let i0 = Instruction::make(InstructionTester::zone(r), 100);
        let g = Instruction::make(InstructionTester::zone(r), 103);
        InstructionSequence::start_block((*r).code, InstructionTester::rpo_for(r, b0));
        InstructionSequence::add_instruction((*r).code, i0);
        InstructionSequence::add_instruction((*r).code, g);
        InstructionSequence::end_block((*r).code, InstructionTester::rpo_for(r, b0));
        let _cmp = cmp_eq_impl_i32_usize(
            2,
            ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions((*r).code)),
        );
        rt::check!(_cmp, v8_fatal, c"2 == R.code->instructions().size()");
        let mut index: i32 = 0;
        let range = InstructionSequence::instructions((*r).code);
        for instr in rt::values(
            ZoneVector::<*mut Instruction>::begin_const(range),
            ZoneVector::<*mut Instruction>::end_const(range),
        ) {
            let op1 = InstructionTester::unallocated(r, index);
            index = index.wrapping_add(1);
            let op2 = InstructionTester::unallocated(r, index);
            index = index.wrapping_add(1);
            ParallelMove::add_move(
                Instruction::get_or_create_parallel_move(instr, GapPosition::START, InstructionTester::zone(r)),
                &raw const op1.base,
                &raw const op2.base,
            );
            let move_ = Instruction::get_parallel_move(instr, GapPosition::START);
            check_2!(move_, c"move");
            let _cmp = cmp_eq_impl_usize(
                1,
                ZoneVector::<*mut MoveOperands>::size(move_ as *const ZoneVector<*mut MoveOperands>),
            );
            rt::check!(_cmp, v8_fatal, c"1u == move->size()");
            let cur = *ZoneVector::<*mut MoveOperands>::at(move_ as *mut ZoneVector<*mut MoveOperands>, 0);
            check!(
                InstructionOperand::equals(&raw const op1.base, MoveOperands::source_mut(cur)),
                c"op1.Equals(cur->source())"
            );
            check!(
                InstructionOperand::equals(&raw const op2.base, MoveOperands::destination_mut(cur)),
                c"op2.Equals(cur->destination())"
            );
        }
    }
}

pub static INSTRUCTION_CODEGEN_TEST_INSTRUCTION_ADD_GAP_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_instruction_codegen_test_instruction_add_gap_move_test_test_info() {
    *INSTRUCTION_CODEGEN_TEST_INSTRUCTION_ADD_GAP_MOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionCodegenTestInstructionAddGapMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstructionAddGapMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    497,
                );
                t_2.live()
            },
            get_type_id_test_with_isolate_and_zone(),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                497,
            ),
            SuiteApiResolver::<WithZoneMixinTestWithIsolate>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                497,
            ),
            UniquePtrInstructionCodegenTestInstructionAddGapMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionCodegenTestInstructionAddGapMoveTest>>(TestFactoryImplVtable::<InstructionCodegenTestInstructionAddGapMoveTest>::new_instruction_codegen_test_instruction_add_gap_move_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTestInstructionAddGapMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        WithZoneMixinTestWithIsolate::construct(this as *mut WithZoneMixinTestWithIsolate);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_CODEGEN_TEST_INSTRUCTION_ADD_GAP_MOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithZoneMixinTestWithIsolate::destroy(this as *mut WithZoneMixinTestWithIsolate);
    }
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
    type_info: std::ptr::null(),
    slots: InstructionCodegenTestInstructionAddGapMoveTestVtable {
        destroy: InstructionCodegenTestInstructionAddGapMoveTest::destroy,
        delete: |p0| unsafe {
            InstructionCodegenTestInstructionAddGapMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionCodegenTestInstructionAddGapMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTestInstructionOperandsTest {
    pub base: InstructionTest,
}

impl InstructionTestInstructionOperandsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut i = Instruction::make(
            WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
            ),
            101,
        );
        check_eq!(0, Instruction::output_count(i) as i32, c"0 == static_cast<int>(i->OutputCount())");
        check_eq!(0, Instruction::input_count(i) as i32, c"0 == static_cast<int>(i->InputCount())");
        check_eq!(0, Instruction::temp_count(i) as i32, c"0 == static_cast<int>(i->TempCount())");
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
                        WithZoneMixin::<WithDefaultPlatformMixinVtable<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixinVtable<Test>>,
                        ),
                        101,
                        i,
                        &raw mut outputs as *mut InstructionOperand,
                        j,
                        &raw mut inputs as *mut InstructionOperand,
                        k,
                        &raw mut temps as *mut InstructionOperand,
                    );
                    check!(i == Instruction::output_count(m), c"i == m->OutputCount()");
                    check!(j == Instruction::input_count(m), c"j == m->InputCount()");
                    check!(k == Instruction::temp_count(m), c"k == m->TempCount()");
                    for z in 0..i {
                        check!(
                            InstructionOperand::equals(
                                (&raw mut outputs as *mut InstructionOperand).add(z),
                                Instruction::output_at_mut(m, z)
                            ),
                            c"outputs[z].Equals(*m->OutputAt(z))"
                        );
                    }
                    for z in 0..j {
                        check!(
                            InstructionOperand::equals(
                                (&raw mut inputs as *mut InstructionOperand).add(z),
                                Instruction::input_at_mut(m, z)
                            ),
                            c"inputs[z].Equals(*m->InputAt(z))"
                        );
                    }
                    for z in 0..k {
                        check!(
                            InstructionOperand::equals(
                                (&raw mut temps as *mut InstructionOperand).add(z),
                                Instruction::temp_at_mut(m, z)
                            ),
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

pub static INSTRUCTION_TEST_INSTRUCTION_OPERANDS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_instruction_test_instruction_operands_test_test_info() {
    *INSTRUCTION_TEST_INSTRUCTION_OPERANDS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrInstructionTestInstructionOperandsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"InstructionTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InstructionOperands".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    528,
                );
                t_2.live()
            },
            get_type_id_instruction_test(),
            SuiteApiResolver::<InstructionTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                528,
            ),
            SuiteApiResolver::<InstructionTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                528,
            ),
            UniquePtrInstructionTestInstructionOperandsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<InstructionTestInstructionOperandsTest>>(TestFactoryImplVtable::<InstructionTestInstructionOperandsTest>::new_instruction_test_instruction_operands_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionTestInstructionOperandsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InstructionTest::construct(this as *mut InstructionTest);
        *(this as *mut *const rt::Table) =
            &raw const INSTRUCTION_TEST_INSTRUCTION_OPERANDS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionTest::destroy(this as *mut InstructionTest); }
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
    type_info: std::ptr::null(),
    slots: InstructionTestInstructionOperandsTestVtable {
        destroy: InstructionTestInstructionOperandsTest::destroy,
        delete: |p0| unsafe {
            InstructionTestInstructionOperandsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: InstructionTestInstructionOperandsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
