// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/instruction-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_20bd, unique_ptr_3a74, unique_ptr_46b6, unique_ptr_56e3, unique_ptr_7d4c,
    unique_ptr_911e, unique_ptr_a363, unique_ptr_c58d,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_InstructionOperand;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_b1ce5,
};
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType, machine_representation};
use crate::src::codegen::register_configuration::RegisterConfiguration;
use crate::src::codegen::x64::register_x64::kFPAliasing;
use crate::src::common::globals::{aliasing_kind, kBitsPerByte, kSystemPointerSize};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, ConstantOperand, ImmediateOperand, Instruction, InstructionBlock, InstructionOperand,
    InstructionSequence, LocationOperand, LocationOperand_LocationKind, MoveOperands, ParallelMove, RpoNumber,
    UnallocatedOperand,
};
use crate::src::compiler::backend::instruction_codes::kArchNop;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::machine_operator::{MachineOperatorBuilder, MachineOperatorBuilder_AlignmentRequirements};
use crate::src::compiler::node::Node;
use crate::src::compiler::schedule::{BasicBlock, Schedule};
use crate::src::compiler::scheduler::Scheduler;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::copies::base::logging::CmpGEImpl_i32_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::src::base::logging::CmpNEImpl_u32_usize;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_InstructionTest, GetTypeId_TestWithIsolateAndZone,
};
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

pub const kWord: MachineRepresentation = machine_representation::kWord32;

pub const kFloat: MachineRepresentation = machine_representation::kFloat32;

pub const kDouble: MachineRepresentation = machine_representation::kFloat64;

pub unsafe fn Interfere(
    kind: LocationOperand_LocationKind,
    rep1: MachineRepresentation,
    index1: i32,
    rep2: MachineRepresentation,
    index2: i32,
) -> bool {
    InstructionOperand::InterferesWith(
        &AllocatedOperand::new(kind, rep1, index1).base.base,
        &AllocatedOperand::new(kind, rep2, index2).base.base,
    )
}

pub unsafe fn Contains(
    moves: *const ZoneVector<*mut MoveOperands>,
    to: *const InstructionOperand,
    from: *const InstructionOperand,
) -> bool {
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(moves),
        ZoneVector::<*mut MoveOperands>::end_const(moves),
    ) {
        if InstructionOperand::Equals(MoveOperands::destination(move_), to)
            && InstructionOperand::Equals(MoveOperands::source(move_), from)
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
    pub isolate_: *mut Isolate,
    pub zone_: *mut Zone,
    pub graph: TFGraph,
    pub schedule: Schedule,
    pub common: CommonOperatorBuilder,
    pub machine: MachineOperatorBuilder,
    pub code: *mut InstructionSequence,
}

impl InstructionTester {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, zone: *mut Zone) {
        (*this).isolate_ = isolate;
        (*this).zone_ = zone;
        TFGraph::ctor(&raw mut (*this).graph, zone);
        Schedule::ctor(&raw mut (*this).schedule, zone, 0);
        CommonOperatorBuilder::ctor(&raw mut (*this).common, zone);
        MachineOperatorBuilder::ctor(
            &raw mut (*this).machine,
            zone,
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::kNoFlags,
            MachineOperatorBuilder_AlignmentRequirements::FullUnalignedAccessSupport(),
        );
        (*this).code = std::ptr::null_mut::<InstructionSequence>();
    }

    #[inline]
    pub unsafe fn main_isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn main_zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { Self::main_zone(this) }

    #[inline]
    pub unsafe fn allocCode(this: *mut Self) {
        if ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order(&raw mut (*this).schedule)) == 0 {
            // Compute the RPO order.
            Scheduler::ComputeSpecialRPO(Self::main_zone(this), &raw mut (*this).schedule);
            let _cmp = CmpNEImpl_u32_usize(
                0,
                ZoneVector::<*mut BasicBlock>::size(Schedule::rpo_order(&raw mut (*this).schedule)),
            );
            rt::check!(_cmp, V8_Fatal, c"0u != schedule.rpo_order()->size()");
        }
        let instruction_blocks =
            InstructionSequence::InstructionBlocksFor_Schedule_ptr(Self::main_zone(this), &raw const (*this).schedule);
        (*this).code = Zone::New_InstructionSequence(
            Self::main_zone(this),
            Self::main_isolate(this),
            Self::main_zone(this),
            instruction_blocks,
        );
    }

    #[inline]
    pub unsafe fn Int32Constant(this: *mut Self, val: i32) -> *mut Node {
        let node = TFGraph::NewNode(
            &raw mut (*this).graph,
            CommonOperatorBuilder::Int32Constant(&raw mut (*this).common, val),
        );
        Schedule::AddNode(&raw mut (*this).schedule, Schedule::start(&raw mut (*this).schedule), node);
        node
    }

    #[inline]
    pub unsafe fn NewInstr(this: *mut Self) -> i32 {
        let opcode: u32 = 110;
        let instr = Instruction::New(Self::zone(this), opcode);
        InstructionSequence::AddInstruction((*this).code, instr)
    }

    #[inline]
    pub unsafe fn NewNop(this: *mut Self) -> i32 {
        let instr = Instruction::New(Self::zone(this), kArchNop);
        InstructionSequence::AddInstruction((*this).code, instr)
    }

    #[inline]
    pub unsafe fn Unallocated(this: *mut Self, vreg: i32) -> UnallocatedOperand {
        UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::REGISTER_OR_SLOT, vreg)
    }

    #[inline]
    pub unsafe fn RpoFor(this: *mut Self, block: *mut BasicBlock) -> RpoNumber {
        RpoNumber::FromInt(BasicBlock::rpo_number(block))
    }

    #[inline]
    pub unsafe fn BlockAt(this: *mut Self, block: *mut BasicBlock) -> *mut InstructionBlock {
        InstructionSequence::InstructionBlockAt((*this).code, Self::RpoFor(this, block))
    }

    #[inline]
    pub unsafe fn GetBasicBlock(this: *mut Self, instruction_index: i32) -> *mut BasicBlock {
        let block =
            InstructionSequence::GetInstructionBlock((*this).code, instruction_index) as *const InstructionBlock;
        *ZoneVector::<*mut BasicBlock>::at(
            Schedule::rpo_order(&raw mut (*this).schedule),
            InstructionBlock::rpo_number(block).ToSize(),
        )
    }

    #[inline]
    pub unsafe fn first_instruction_index(this: *mut Self, block: *mut BasicBlock) -> i32 {
        InstructionBlock::first_instruction_index(Self::BlockAt(this, block))
    }

    #[inline]
    pub unsafe fn last_instruction_index(this: *mut Self, block: *mut BasicBlock) -> i32 {
        InstructionBlock::last_instruction_index(Self::BlockAt(this, block))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest_vtable {
    pub destroy: unsafe fn(*mut InstructionTest),
    pub delete: unsafe fn(*mut InstructionTest),
    pub SetUp: unsafe fn(*mut InstructionTest),
    pub TearDown: unsafe fn(*mut InstructionTest),
    pub TestBody: unsafe fn(*mut InstructionTest),
    pub Setup: unsafe fn(*mut InstructionTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionTest_VTABLE: rt::Const<(rt::VTable<InstructionTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionTest_vtable {
        destroy: InstructionTest::dtor,
        delete: |p0| unsafe {
            InstructionTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const InstructionTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn CreateParallelMove(
        this: *mut Self,
        operand_pairs: *const vector_InstructionOperand,
    ) -> *mut ParallelMove {
        let parallel_move = Zone::internal_New_T_102_41a51::<ParallelMove>(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            ParallelMove::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            )),
        );
        let mut i: usize = 0;
        while i < vector_InstructionOperand::size(operand_pairs) {
            ParallelMove::AddMove(
                parallel_move,
                vector_InstructionOperand::op_index_const(operand_pairs, i.wrapping_add(1)),
                vector_InstructionOperand::op_index_const(operand_pairs, i),
            );
            i = i.wrapping_add(2);
        }
        parallel_move
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest_OperandInterference_Test {
    pub base: InstructionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest_OperandInterference_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionTest_OperandInterference_Test),
    pub delete: unsafe fn(*mut InstructionTest_OperandInterference_Test),
    pub SetUp: unsafe fn(*mut InstructionTest_OperandInterference_Test),
    pub TearDown: unsafe fn(*mut InstructionTest_OperandInterference_Test),
    pub TestBody: unsafe fn(*mut InstructionTest_OperandInterference_Test),
    pub Setup: unsafe fn(*mut InstructionTest_OperandInterference_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionTest_OperandInterference_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionTest_OperandInterference_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionTest_OperandInterference_Test_vtable {
        destroy: InstructionTest_OperandInterference_Test::dtor,
        delete: |p0| unsafe {
            InstructionTest_OperandInterference_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionTest_OperandInterference_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionTest_OperandInterference_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionTest::ctor(this as *mut InstructionTest);
        *(this as *mut *const rt::Table) =
            &raw const InstructionTest_OperandInterference_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // All general registers and slots interfere only with themselves.
        for i in 0..RegisterConfiguration::kMaxGeneralRegisters {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Interfere(
                        LocationOperand::REGISTER,
                        kWord,
                        i,
                        kWord,
                        i,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            168,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Interfere(
                        LocationOperand::STACK_SLOT,
                        kWord,
                        i,
                        kWord,
                        i,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_5, Message);
                        rt::temp!(t_8, basic_string<i8>);
                        rt::temp!(t_7, AssertHelper);
                        Message::ctor(t_5.p());
                        let a_6 = t_5.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_7.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            169,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_8.live()
                            }),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
            for j in i.wrapping_add(1)..RegisterConfiguration::kMaxGeneralRegisters {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::REGISTER,
                            kWord,
                            i,
                            kWord,
                            j,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_9, Message);
                            rt::temp!(t_12, basic_string<i8>);
                            rt::temp!(t_11, AssertHelper);
                            Message::ctor(t_9.p());
                            let a_10 = t_9.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_11.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                171,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_12.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, j)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_12.live()
                                }),
                            );
                            AssertHelper::op_assign(t_11.live(), a_10);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::STACK_SLOT,
                            kWord,
                            i,
                            kWord,
                            j,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_13, Message);
                            rt::temp!(t_16, basic_string<i8>);
                            rt::temp!(t_15, AssertHelper);
                            Message::ctor(t_13.p());
                            let a_14 = t_13.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_15.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                172,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_16.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, j)".as_ptr(),
                                        c"true".as_ptr(),
                                        c"false".as_ptr(),
                                    );
                                    t_16.live()
                                }),
                            );
                            AssertHelper::op_assign(t_15.live(), a_14);
                        }
                    }
                }
            }
        }
        // 128 bit slots can interfere with other slots at a different index, but
        // never with registers or non-location operands.
        let wide_slot = AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, 1);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::InterferesWith(
                    &raw const wide_slot.base.base,
                    &ConstantOperand::new(0).base,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        180,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wide_slot.InterferesWith(ConstantOperand(0))".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::InterferesWith(
                    &ConstantOperand::new(0).base,
                    &raw const wide_slot.base.base,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_24, basic_string<i8>);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        181,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"ConstantOperand(0).InterferesWith(wide_slot)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::InterferesWith(
                    &raw const wide_slot.base.base,
                    &ImmediateOperand::new(ImmediateOperand::INLINE_INT32, 0).base,
                )),
                expected_result: false,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        183,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wide_slot.InterferesWith( ImmediateOperand(ImmediateOperand::INLINE_INT32, 0))"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::InterferesWith(
                    &raw const wide_slot.base.base,
                    &AllocatedOperand::new(LocationOperand::REGISTER, kWord, 1).base.base,
                )),
                expected_result: false,
            };
            let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_29, Message);
                    rt::temp!(t_32, basic_string<i8>);
                    rt::temp!(t_31, AssertHelper);
                    Message::ctor(t_29.p());
                    let a_30 = t_29.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                            __size_: 61,
                            _of: std::marker::PhantomData,
                        },
                        185,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"wide_slot.InterferesWith( AllocatedOperand(LocationOperand::REGISTER, kWord, 1))"
                                    .as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        for i in 0..10i32 {
            for j in 0..128 / kBitsPerByte / kSystemPointerSize {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::STACK_SLOT,
                            machine_representation::kSimd128,
                            i,
                            kWord,
                            i.wrapping_sub(j),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_33, Message);
                            rt::temp!(t_36, basic_string<i8>);
                            rt::temp!(t_35, AssertHelper);
                            Message::ctor(t_33.p());
                            let a_34 = t_33.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_35.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                189,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(t_36.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kWord, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_36.live()
                                }),
                            );
                            AssertHelper::op_assign(t_35.live(), a_34);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::STACK_SLOT,
                            machine_representation::kSimd128,
                            i,
                            kFloat,
                            i.wrapping_sub(j),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__10 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_37, Message);
                            rt::temp!(t_40, basic_string<i8>);
                            rt::temp!(t_39, AssertHelper);
                            Message::ctor(t_37.p());
                            let a_38 = t_37.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_39.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                191,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(t_40.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kFloat, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_40.live()
                                }),
                            );
                            AssertHelper::op_assign(t_39.live(), a_38);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::STACK_SLOT,
                            machine_representation::kSimd128,
                            i,
                            kDouble,
                            i.wrapping_sub(j),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__11 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_41, Message);
                            rt::temp!(t_44, basic_string<i8>);
                            rt::temp!(t_43, AssertHelper);
                            Message::ctor(t_41.p());
                            let a_42 = t_41.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_43.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                194,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(t_44.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, kDouble, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_44.live()
                                }),
                            );
                            AssertHelper::op_assign(t_43.live(), a_42);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::STACK_SLOT,
                            machine_representation::kSimd128,
                            i,
                            machine_representation::kSimd128,
                            i.wrapping_sub(j),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__12 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_45, Message);
                            rt::temp!(t_48, basic_string<i8>);
                            rt::temp!(t_47, AssertHelper);
                            Message::ctor(t_45.p());
                            let a_46 = t_45.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_47.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                197,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(t_48.p(), &raw const gtest_are_.assertion_result, c"Interfere(LocationOperand::STACK_SLOT, MachineRepresentation::kSimd128, i, MachineRepresentation::kSimd128, i - j)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                                    t_48.live()
                                }),
                            );
                            AssertHelper::op_assign(t_47.live(), a_46);
                        }
                    }
                }
            }
        }
        // All FP registers interfere with themselves.
        for i in 0..RegisterConfiguration::kMaxFPRegisters {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Interfere(
                        LocationOperand::REGISTER,
                        kFloat,
                        i,
                        kFloat,
                        i,
                    )),
                    expected_result: true,
                };
                let _gtest_are__13 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_49, Message);
                        rt::temp!(t_52, basic_string<i8>);
                        rt::temp!(t_51, AssertHelper);
                        Message::ctor(t_49.p());
                        let a_50 = t_49.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_51.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            203,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_52.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::REGISTER, kFloat, i, kFloat, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_52.live()
                            }),
                        );
                        AssertHelper::op_assign(t_51.live(), a_50);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Interfere(
                        LocationOperand::STACK_SLOT,
                        kFloat,
                        i,
                        kFloat,
                        i,
                    )),
                    expected_result: true,
                };
                let _gtest_are__14 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_53, Message);
                        rt::temp!(t_56, basic_string<i8>);
                        rt::temp!(t_55, AssertHelper);
                        Message::ctor(t_53.p());
                        let a_54 = t_53.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_55.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            204,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_56.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::STACK_SLOT, kFloat, i, kFloat, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_56.live()
                            }),
                        );
                        AssertHelper::op_assign(t_55.live(), a_54);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Interfere(
                        LocationOperand::REGISTER,
                        kDouble,
                        i,
                        kDouble,
                        i,
                    )),
                    expected_result: true,
                };
                let _gtest_are__15 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_57, Message);
                        rt::temp!(t_60, basic_string<i8>);
                        rt::temp!(t_59, AssertHelper);
                        Message::ctor(t_57.p());
                        let a_58 = t_57.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_59.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            205,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_60.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::REGISTER, kDouble, i, kDouble, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_60.live()
                            }),
                        );
                        AssertHelper::op_assign(t_59.live(), a_58);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Interfere(
                        LocationOperand::STACK_SLOT,
                        kDouble,
                        i,
                        kDouble,
                        i,
                    )),
                    expected_result: true,
                };
                let _gtest_are__16 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_61, Message);
                        rt::temp!(t_64, basic_string<i8>);
                        rt::temp!(t_63, AssertHelper);
                        Message::ctor(t_61.p());
                        let a_62 = t_61.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_63.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                __size_: 61,
                                _of: std::marker::PhantomData,
                            },
                            206,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_64.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"Interfere(LocationOperand::STACK_SLOT, kDouble, i, kDouble, i)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_64.live()
                            }),
                        );
                        AssertHelper::op_assign(t_63.live(), a_62);
                    }
                }
            }
        }
        if kFPAliasing != aliasing_kind::kCombine {
            // Simple FP aliasing: interfering registers of different reps have the same
            // index.
            for i in 0..RegisterConfiguration::kMaxFPRegisters {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::REGISTER,
                            kFloat,
                            i,
                            kDouble,
                            i,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__17 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_65, Message);
                            rt::temp!(t_68, basic_string<i8>);
                            rt::temp!(t_67, AssertHelper);
                            Message::ctor(t_65.p());
                            let a_66 = t_65.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_67.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                213,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_68.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kFloat, i, kDouble, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_68.live()
                                }),
                            );
                            AssertHelper::op_assign(t_67.live(), a_66);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::REGISTER,
                            kDouble,
                            i,
                            kFloat,
                            i,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__18 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_69, Message);
                            rt::temp!(t_72, basic_string<i8>);
                            rt::temp!(t_71, AssertHelper);
                            Message::ctor(t_69.p());
                            let a_70 = t_69.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_71.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                214,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_72.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_72.live()
                                }),
                            );
                            AssertHelper::op_assign(t_71.live(), a_70);
                        }
                    }
                }
                for j in i.wrapping_add(1)..RegisterConfiguration::kMaxFPRegisters {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(Interfere(
                                LocationOperand::REGISTER,
                                kWord,
                                i,
                                kWord,
                                j,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__19 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_73, Message);
                                rt::temp!(t_76, basic_string<i8>);
                                rt::temp!(t_75, AssertHelper);
                                Message::ctor(t_73.p());
                                let a_74 = t_73.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_75.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size_: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    216,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_76.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kWord, i, kWord, j)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_76.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_75.live(), a_74);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(Interfere(
                                LocationOperand::STACK_SLOT,
                                kWord,
                                i,
                                kWord,
                                j,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__20 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_77, Message);
                                rt::temp!(t_80, basic_string<i8>);
                                rt::temp!(t_79, AssertHelper);
                                Message::ctor(t_77.p());
                                let a_78 = t_77.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_79.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size_: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    218,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_80.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::STACK_SLOT, kWord, i, kWord, j)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_80.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_79.live(), a_78);
                            }
                        }
                    }
                }
            }
        } else {
            // Complex FP aliasing: sub-registers intefere with containing registers.
            // Test sub-register indices which may not exist on the platform. This is
            // necessary since the GapResolver may split large moves into smaller ones.
            for i in 0..RegisterConfiguration::kMaxFPRegisters {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::REGISTER,
                            kFloat,
                            i.wrapping_mul(2),
                            kDouble,
                            i,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__21 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_81, Message);
                            rt::temp!(t_84, basic_string<i8>);
                            rt::temp!(t_83, AssertHelper);
                            Message::ctor(t_81.p());
                            let a_82 = t_81.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_83.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                227,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_84.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kFloat, i * 2, kDouble, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_84.live()
                                }),
                            );
                            AssertHelper::op_assign(t_83.live(), a_82);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::REGISTER,
                            kFloat,
                            i.wrapping_mul(2).wrapping_add(1),
                            kDouble,
                            i,
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__22 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_85, Message);
                            rt::temp!(t_88, basic_string<i8>);
                            rt::temp!(t_87, AssertHelper);
                            Message::ctor(t_85.p());
                            let a_86 = t_85.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_87.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                229,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_88.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kFloat, i * 2 + 1, kDouble, i)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_88.live()
                                }),
                            );
                            AssertHelper::op_assign(t_87.live(), a_86);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::REGISTER,
                            kDouble,
                            i,
                            kFloat,
                            i.wrapping_mul(2),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__23 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_89, Message);
                            rt::temp!(t_92, basic_string<i8>);
                            rt::temp!(t_91, AssertHelper);
                            Message::ctor(t_89.p());
                            let a_90 = t_89.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_91.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                231,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_92.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i * 2)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_92.live()
                                }),
                            );
                            AssertHelper::op_assign(t_91.live(), a_90);
                        }
                    }
                }
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(Interfere(
                            LocationOperand::REGISTER,
                            kDouble,
                            i,
                            kFloat,
                            i.wrapping_mul(2).wrapping_add(1),
                        )),
                        expected_result: true,
                    };
                    let _gtest_are__24 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_93, Message);
                            rt::temp!(t_96, basic_string<i8>);
                            rt::temp!(t_95, AssertHelper);
                            Message::ctor(t_93.p());
                            let a_94 = t_93.live() as *const Message;
                            AssertHelper::ctor_string_view(
                                t_95.p(),
                                TestPartResult::kNonFatalFailure,
                                basic_string_view::<i8, char_traits_i8> {
                                    __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                                    __size_: 61,
                                    _of: std::marker::PhantomData,
                                },
                                233,
                                <basic_string<i8>>::to_string_view({
                                    GetBoolAssertionFailureMessage(
                                        t_96.p(),
                                        &raw const gtest_are_.assertion_result,
                                        c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, i * 2 + 1)".as_ptr(),
                                        c"false".as_ptr(),
                                        c"true".as_ptr(),
                                    );
                                    t_96.live()
                                }),
                            );
                            AssertHelper::op_assign(t_95.live(), a_94);
                        }
                    }
                }
                for j in i.wrapping_add(1)..RegisterConfiguration::kMaxFPRegisters {
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(Interfere(
                                LocationOperand::REGISTER,
                                kFloat,
                                i.wrapping_mul(2),
                                kDouble,
                                j,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__25 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_97, Message);
                                rt::temp!(t_100, basic_string<i8>);
                                rt::temp!(t_99, AssertHelper);
                                Message::ctor(t_97.p());
                                let a_98 = t_97.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_99.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size_: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    237,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_100.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kFloat, i * 2, kDouble, j)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_100.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_99.live(), a_98);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(Interfere(
                                LocationOperand::REGISTER,
                                kFloat,
                                i.wrapping_mul(2).wrapping_add(1),
                                kDouble,
                                j,
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__26 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_101, Message);
                                rt::temp!(t_104, basic_string<i8>);
                                rt::temp!(t_103, AssertHelper);
                                Message::ctor(t_101.p());
                                let a_102 = t_101.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_103.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size_: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    239,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_104.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kFloat, i * 2 + 1, kDouble, j)"
                                                .as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_104.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_103.live(), a_102);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(Interfere(
                                LocationOperand::REGISTER,
                                kDouble,
                                i,
                                kFloat,
                                j.wrapping_mul(2),
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__27 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_105, Message);
                                rt::temp!(t_108, basic_string<i8>);
                                rt::temp!(t_107, AssertHelper);
                                Message::ctor(t_105.p());
                                let a_106 = t_105.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_107.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size_: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    241,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_108.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, j * 2)".as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_108.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_107.live(), a_106);
                            }
                        }
                    }
                    {
                        let mut gtest_are_ = AssertionResultExpectation {
                            assertion_result: AssertionResult::new_bool_0(Interfere(
                                LocationOperand::REGISTER,
                                kDouble,
                                i,
                                kFloat,
                                j.wrapping_mul(2).wrapping_add(1),
                            )),
                            expected_result: false,
                        };
                        let _gtest_are__28 = rt::guard(&raw mut gtest_are_);
                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                            {
                                rt::temp!(t_109, Message);
                                rt::temp!(t_112, basic_string<i8>);
                                rt::temp!(t_111, AssertHelper);
                                Message::ctor(t_109.p());
                                let a_110 = t_109.live() as *const Message;
                                AssertHelper::ctor_string_view(
                                    t_111.p(),
                                    TestPartResult::kNonFatalFailure,
                                    basic_string_view::<i8, char_traits_i8> {
                                        __data_: c"../../test/unittests/compiler/backend/instruction-unittest.cc"
                                            .as_ptr(),
                                        __size_: 61,
                                        _of: std::marker::PhantomData,
                                    },
                                    243,
                                    <basic_string<i8>>::to_string_view({
                                        GetBoolAssertionFailureMessage(
                                            t_112.p(),
                                            &raw const gtest_are_.assertion_result,
                                            c"Interfere(LocationOperand::REGISTER, kDouble, i, kFloat, j * 2 + 1)"
                                                .as_ptr(),
                                            c"true".as_ptr(),
                                            c"false".as_ptr(),
                                        );
                                        t_112.live()
                                    }),
                                );
                                AssertHelper::op_assign(t_111.live(), a_110);
                            }
                        }
                    }
                }
            }
        }
    }
}

pub static InstructionTest_OperandInterference_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InstructionTest_OperandInterference_Test_test_info_() {
    *InstructionTest_OperandInterference_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7d4c);
            <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OperandInterference".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_InstructionTest(),
                SuiteApiResolver::<InstructionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                    165,
                ),
                SuiteApiResolver::<InstructionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                    165,
                ),
                unique_ptr_7d4c::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionTest_OperandInterference_Test>>(
                        TestFactoryImpl::<InstructionTest_OperandInterference_Test>::internal_new_ce55f(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InstructionTest_OperandInterference_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionTest::dtor(this as *mut InstructionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest_PrepareInsertAfter_Test {
    pub base: InstructionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest_PrepareInsertAfter_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionTest_PrepareInsertAfter_Test),
    pub delete: unsafe fn(*mut InstructionTest_PrepareInsertAfter_Test),
    pub SetUp: unsafe fn(*mut InstructionTest_PrepareInsertAfter_Test),
    pub TearDown: unsafe fn(*mut InstructionTest_PrepareInsertAfter_Test),
    pub TestBody: unsafe fn(*mut InstructionTest_PrepareInsertAfter_Test),
    pub Setup: unsafe fn(*mut InstructionTest_PrepareInsertAfter_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionTest_PrepareInsertAfter_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionTest_PrepareInsertAfter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionTest_PrepareInsertAfter_Test_vtable {
        destroy: InstructionTest_PrepareInsertAfter_Test::dtor,
        delete: |p0| unsafe {
            InstructionTest_PrepareInsertAfter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionTest_PrepareInsertAfter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionTest_PrepareInsertAfter_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionTest::ctor(this as *mut InstructionTest);
        *(this as *mut *const rt::Table) =
            &raw const InstructionTest_PrepareInsertAfter_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let r0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, 0).base.base;
        let r1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, 1).base.base;
        let r2 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kWord32, 2).base.base;
        let d0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat64, 0).base.base;
        let d1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat64, 1).base.base;
        let d2 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat64, 2).base.base;
        {
            // Moves inserted after should pick up assignments to their sources.
            // Moves inserted after should cause interfering moves to be eliminated.
            let mut to_eliminate =
                ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ));
            rt::local!(moves, vector_InstructionOperand);
            vector_InstructionOperand::__Cr_ctor_T_494ed(
                moves,
                initializer_list::<InstructionOperand> {
                    __begin_: &[
                        r1, /* r1 <- r0 */ r0, r2, /* r2 <- r0 */ r0, d1, /* d1 <- d0 */ d0, d2,
                        /* d2 <- d0 */ d0,
                    ] as *const [InstructionOperand; 8] as *const InstructionOperand,
                    __size_: 8,
                },
            );
            let _moves = rt::guard(moves);
            let pm = InstructionTest::CreateParallelMove(this as *mut InstructionTest, moves);
            let mut m1 = MoveOperands::new(r1, r2); // r2 <- r1
            ParallelMove::PrepareInsertAfter(pm, &raw mut m1, &raw mut to_eliminate);
            rt::check!(
                InstructionOperand::Equals(MoveOperands::source(&raw mut m1), &raw const r0),
                V8_Fatal,
                c"m1.source().Equals(r0)"
            );
            rt::check!(
                Contains(&raw const to_eliminate, &raw const r2, &raw const r0),
                V8_Fatal,
                c"Contains(&to_eliminate, r2, r0)"
            );
            let mut m2 = MoveOperands::new(d1, d2); // d2 <- d1
            ParallelMove::PrepareInsertAfter(pm, &raw mut m2, &raw mut to_eliminate);
            rt::check!(
                InstructionOperand::Equals(MoveOperands::source(&raw mut m2), &raw const d0),
                V8_Fatal,
                c"m2.source().Equals(d0)"
            );
            rt::check!(
                Contains(&raw const to_eliminate, &raw const d2, &raw const d0),
                V8_Fatal,
                c"Contains(&to_eliminate, d2, d0)"
            );
        }
        if kFPAliasing == aliasing_kind::kCombine {
            // Moves inserted after should cause all interfering moves to be eliminated.
            let s0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 0);
            let s1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 1);
            let s2 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kFloat32, 2);
            {
                let mut to_eliminate =
                    ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ));
                rt::local!(moves, vector_InstructionOperand);
                vector_InstructionOperand::__Cr_ctor_T_494ed(
                    moves,
                    initializer_list::<InstructionOperand> {
                        __begin_: &[
                            s0.base.base,
                            /* s0 <- s2 */ s2.base.base,
                            s1.base.base,
                            /* s1 <- s2 */ s2.base.base,
                        ] as *const [InstructionOperand; 4]
                            as *const InstructionOperand,
                        __size_: 4,
                    },
                );
                let _moves_2 = rt::guard(moves);
                let pm = InstructionTest::CreateParallelMove(this as *mut InstructionTest, moves);
                let mut m1 = MoveOperands::new(d1, d0); // d0 <- d1
                ParallelMove::PrepareInsertAfter(pm, &raw mut m1, &raw mut to_eliminate);
                rt::check!(
                    Contains(&raw const to_eliminate, &raw const s0.base.base, &raw const s2.base.base),
                    V8_Fatal,
                    c"Contains(&to_eliminate, s0, s2)"
                );
                rt::check!(
                    Contains(&raw const to_eliminate, &raw const s1.base.base, &raw const s2.base.base),
                    V8_Fatal,
                    c"Contains(&to_eliminate, s1, s2)"
                );
            }
        }
        {
            // Multi-slot stack destinations (such as kSimd128) must eliminate all
            // narrower interfering stack moves, even when source replacement is also
            // found in the same ParallelMove.
            let kSimd128Slots: i32 = 2;
            let _cmp = CmpGEImpl_i32_i32(kSimd128Slots, 1);
            rt::check!(_cmp, V8_Fatal, c"kSimd128Slots >= 1");
            let q0 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kSimd128, 0).base.base;
            let q1 = AllocatedOperand::new(LocationOperand::REGISTER, machine_representation::kSimd128, 1).base.base;
            let s128_top = AllocatedOperand::new(
                LocationOperand::STACK_SLOT,
                machine_representation::kSimd128,
                kSimd128Slots.wrapping_sub(1),
            )
            .base
            .base;
            let mut to_eliminate =
                ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ));
            rt::local!(moves, vector_InstructionOperand);
            vector_InstructionOperand::__Cr_ctor_T_494ed(
                moves,
                initializer_list::<InstructionOperand> {
                    __begin_: &[q1, q0] as *const [InstructionOperand; 2] as *const InstructionOperand,
                    __size_: 2,
                },
            );
            let _moves_3 = rt::guard(moves); // q1 <- q0
            for i in 0..kSimd128Slots {
                let narrow_slot =
                    AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, i).base.base;
                vector_InstructionOperand::__Cr_push_back_T_7444b(moves, narrow_slot);
                vector_InstructionOperand::__Cr_push_back_T_7444b(moves, r0);
            }
            let pm = InstructionTest::CreateParallelMove(this as *mut InstructionTest, moves);
            let mut m_wide = MoveOperands::new(q1, s128_top); // [stack:top|s128] <- q1
            ParallelMove::PrepareInsertAfter(pm, &raw mut m_wide, &raw mut to_eliminate);
            rt::check!(
                InstructionOperand::Equals(MoveOperands::source(&raw mut m_wide), &raw const q0),
                V8_Fatal,
                c"m_wide.source().Equals(q0)"
            );
            for i in 0..kSimd128Slots {
                let narrow_slot =
                    AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kWord32, i).base.base;
                rt::check!(
                    Contains(&raw const to_eliminate, &raw const narrow_slot, &raw const r0),
                    V8_Fatal,
                    c"Contains(&to_eliminate, narrow_slot, r0)"
                );
            }
            // A redundant multi-slot stack move must not eliminate earlier narrower
            // moves.
            let mut redundant_eliminated =
                ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                    this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                ));
            let mut m_redundant = MoveOperands::new(s128_top, s128_top);
            ParallelMove::PrepareInsertAfter(pm, &raw mut m_redundant, &raw mut redundant_eliminated);
            rt::check!(
                ZoneVector::<*mut MoveOperands>::empty(&raw const redundant_eliminated),
                V8_Fatal,
                c"redundant_eliminated.empty()"
            );
            if kSimd128Slots > 1 {
                // A shifted multi-slot stack move whose source matches an earlier move's
                // destination AND whose destination partially overlaps that same earlier
                // move's destination must both forward the source and eliminate the
                // overwritten move.
                let s128_shifted =
                    AllocatedOperand::new(LocationOperand::STACK_SLOT, machine_representation::kSimd128, kSimd128Slots)
                        .base
                        .base;
                let mut shifted_eliminated =
                    ZoneVector::<*mut MoveOperands>::new(WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                        this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                    ));
                rt::local!(prev_moves, vector_InstructionOperand);
                vector_InstructionOperand::__Cr_ctor_T_494ed(
                    prev_moves,
                    initializer_list::<InstructionOperand> {
                        __begin_: &[s128_top, q0] as *const [InstructionOperand; 2] as *const InstructionOperand,
                        __size_: 2,
                    },
                );
                let _prev_moves = rt::guard(prev_moves);
                let pm_shifted = InstructionTest::CreateParallelMove(this as *mut InstructionTest, prev_moves);
                let mut m_shifted = MoveOperands::new(s128_top, s128_shifted);
                ParallelMove::PrepareInsertAfter(pm_shifted, &raw mut m_shifted, &raw mut shifted_eliminated);
                rt::check!(
                    InstructionOperand::Equals(MoveOperands::source(&raw mut m_shifted), &raw const q0),
                    V8_Fatal,
                    c"m_shifted.source().Equals(q0)"
                );
                rt::check!(
                    Contains(&raw const shifted_eliminated, &raw const s128_top, &raw const q0),
                    V8_Fatal,
                    c"Contains(&shifted_eliminated, s128_top, q0)"
                );
            }
        }
    }
}

pub static InstructionTest_PrepareInsertAfter_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InstructionTest_PrepareInsertAfter_Test_test_info_() {
    *InstructionTest_PrepareInsertAfter_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_911e);
            <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"PrepareInsertAfter".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_InstructionTest(),
                SuiteApiResolver::<InstructionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                    249,
                ),
                SuiteApiResolver::<InstructionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                    249,
                ),
                unique_ptr_911e::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionTest_PrepareInsertAfter_Test>>(
                        TestFactoryImpl::<InstructionTest_PrepareInsertAfter_Test>::internal_new_91c32(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InstructionTest_PrepareInsertAfter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionTest::dtor(this as *mut InstructionTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionBasic_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionBasic_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTest_InstructionBasic_Test),
    pub delete: unsafe fn(*mut InstructionCodegenTest_InstructionBasic_Test),
    pub SetUp: unsafe fn(*mut InstructionCodegenTest_InstructionBasic_Test),
    pub TearDown: unsafe fn(*mut InstructionCodegenTest_InstructionBasic_Test),
    pub TestBody: unsafe fn(*mut InstructionCodegenTest_InstructionBasic_Test),
    pub Setup: unsafe fn(*mut InstructionCodegenTest_InstructionBasic_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionCodegenTest_InstructionBasic_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTest_InstructionBasic_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionCodegenTest_InstructionBasic_Test_vtable {
        destroy: InstructionCodegenTest_InstructionBasic_Test::dtor,
        delete: |p0| unsafe {
            InstructionCodegenTest_InstructionBasic_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionCodegenTest_InstructionBasic_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionCodegenTest_InstructionBasic_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InstructionCodegenTest_InstructionBasic_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, InstructionTester);
        InstructionTester::ctor(
            R,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        for i in 0..10i32 {
            InstructionTester::Int32Constant(R, i); // Add some nodes to the graph.
        }
        let mut last = Schedule::start(&raw mut (*R).schedule);
        for _ in 0..5i32 {
            let block = Schedule::NewBasicBlock(&raw mut (*R).schedule);
            Schedule::AddGoto(&raw mut (*R).schedule, last, block);
            last = block;
        }
        InstructionTester::allocCode(R);
        let blocks = Schedule::rpo_order(&raw mut (*R).schedule);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ZoneVector::<*mut BasicBlock>::size(blocks) as i32,
            InstructionSequence::InstructionBlockCount((*R).code),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<int>(blocks->size()) == R.code->InstructionBlockCount()");
        for block in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(blocks), ZoneVector::<*mut BasicBlock>::end(blocks))
        {
            let _cmp = base_CmpEQImpl_T_T_424_52daf(
                BasicBlock::rpo_number(block),
                InstructionBlock::rpo_number(InstructionTester::BlockAt(R, block)).ToInt(),
            );
            rt::check!(_cmp, V8_Fatal, c"block->rpo_number() == R.BlockAt(block)->rpo_number().ToInt()");
            rt::check!(BasicBlock::loop_end(block).is_null(), V8_Fatal, c"!block->loop_end()");
        }
    }
}

pub static InstructionCodegenTest_InstructionBasic_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InstructionCodegenTest_InstructionBasic_Test_test_info_() {
    *InstructionCodegenTest_InstructionBasic_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a74);
        <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstructionBasic".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_3a74::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionCodegenTest_InstructionBasic_Test>>(
                    TestFactoryImpl::<InstructionCodegenTest_InstructionBasic_Test>::internal_new_34872(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTest_InstructionBasic_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionGetBasicBlock_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionGetBasicBlock_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTest_InstructionGetBasicBlock_Test),
    pub delete: unsafe fn(*mut InstructionCodegenTest_InstructionGetBasicBlock_Test),
    pub SetUp: unsafe fn(*mut InstructionCodegenTest_InstructionGetBasicBlock_Test),
    pub TearDown: unsafe fn(*mut InstructionCodegenTest_InstructionGetBasicBlock_Test),
    pub TestBody: unsafe fn(*mut InstructionCodegenTest_InstructionGetBasicBlock_Test),
    pub Setup:
        unsafe fn(*mut InstructionCodegenTest_InstructionGetBasicBlock_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionCodegenTest_InstructionGetBasicBlock_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTest_InstructionGetBasicBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionCodegenTest_InstructionGetBasicBlock_Test_vtable {
        destroy: InstructionCodegenTest_InstructionGetBasicBlock_Test::dtor,
        delete: |p0| unsafe {
            InstructionCodegenTest_InstructionGetBasicBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionCodegenTest_InstructionGetBasicBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionCodegenTest_InstructionGetBasicBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InstructionCodegenTest_InstructionGetBasicBlock_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, InstructionTester);
        InstructionTester::ctor(
            R,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let b0 = Schedule::start(&raw mut (*R).schedule);
        let b1 = Schedule::NewBasicBlock(&raw mut (*R).schedule);
        let b2 = Schedule::NewBasicBlock(&raw mut (*R).schedule);
        let b3 = Schedule::end(&raw mut (*R).schedule);
        Schedule::AddGoto(&raw mut (*R).schedule, b0, b1);
        Schedule::AddGoto(&raw mut (*R).schedule, b1, b2);
        Schedule::AddGoto(&raw mut (*R).schedule, b2, b3);
        InstructionTester::allocCode(R);
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b0));
        let i0 = InstructionTester::NewInstr(R);
        let i1 = InstructionTester::NewInstr(R);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b0));
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b1));
        let i2 = InstructionTester::NewInstr(R);
        let i3 = InstructionTester::NewInstr(R);
        let i4 = InstructionTester::NewInstr(R);
        let i5 = InstructionTester::NewInstr(R);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b1));
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b2));
        let i6 = InstructionTester::NewInstr(R);
        let i7 = InstructionTester::NewInstr(R);
        let i8_ = InstructionTester::NewInstr(R);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b2));
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b3));
        InstructionTester::NewNop(R);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b3));
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b0, InstructionTester::GetBasicBlock(R, i0));
        rt::check!(_cmp, V8_Fatal, c"b0 == R.GetBasicBlock(i0)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b0, InstructionTester::GetBasicBlock(R, i1));
        rt::check!(_cmp, V8_Fatal, c"b0 == R.GetBasicBlock(i1)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b1, InstructionTester::GetBasicBlock(R, i2));
        rt::check!(_cmp, V8_Fatal, c"b1 == R.GetBasicBlock(i2)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b1, InstructionTester::GetBasicBlock(R, i3));
        rt::check!(_cmp, V8_Fatal, c"b1 == R.GetBasicBlock(i3)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b1, InstructionTester::GetBasicBlock(R, i4));
        rt::check!(_cmp, V8_Fatal, c"b1 == R.GetBasicBlock(i4)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b1, InstructionTester::GetBasicBlock(R, i5));
        rt::check!(_cmp, V8_Fatal, c"b1 == R.GetBasicBlock(i5)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b2, InstructionTester::GetBasicBlock(R, i6));
        rt::check!(_cmp, V8_Fatal, c"b2 == R.GetBasicBlock(i6)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b2, InstructionTester::GetBasicBlock(R, i7));
        rt::check!(_cmp, V8_Fatal, c"b2 == R.GetBasicBlock(i7)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(b2, InstructionTester::GetBasicBlock(R, i8_));
        rt::check!(_cmp, V8_Fatal, c"b2 == R.GetBasicBlock(i8)");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b0,
            InstructionTester::GetBasicBlock(R, InstructionTester::first_instruction_index(R, b0)),
        );
        rt::check!(_cmp, V8_Fatal, c"b0 == R.GetBasicBlock(R.first_instruction_index(b0))");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b0,
            InstructionTester::GetBasicBlock(R, InstructionTester::last_instruction_index(R, b0)),
        );
        rt::check!(_cmp, V8_Fatal, c"b0 == R.GetBasicBlock(R.last_instruction_index(b0))");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b1,
            InstructionTester::GetBasicBlock(R, InstructionTester::first_instruction_index(R, b1)),
        );
        rt::check!(_cmp, V8_Fatal, c"b1 == R.GetBasicBlock(R.first_instruction_index(b1))");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b1,
            InstructionTester::GetBasicBlock(R, InstructionTester::last_instruction_index(R, b1)),
        );
        rt::check!(_cmp, V8_Fatal, c"b1 == R.GetBasicBlock(R.last_instruction_index(b1))");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b2,
            InstructionTester::GetBasicBlock(R, InstructionTester::first_instruction_index(R, b2)),
        );
        rt::check!(_cmp, V8_Fatal, c"b2 == R.GetBasicBlock(R.first_instruction_index(b2))");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b2,
            InstructionTester::GetBasicBlock(R, InstructionTester::last_instruction_index(R, b2)),
        );
        rt::check!(_cmp, V8_Fatal, c"b2 == R.GetBasicBlock(R.last_instruction_index(b2))");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b3,
            InstructionTester::GetBasicBlock(R, InstructionTester::first_instruction_index(R, b3)),
        );
        rt::check!(_cmp, V8_Fatal, c"b3 == R.GetBasicBlock(R.first_instruction_index(b3))");
        let _cmp = base_CmpEQImpl_T_T_424_b1ce5::<BasicBlock>(
            b3,
            InstructionTester::GetBasicBlock(R, InstructionTester::last_instruction_index(R, b3)),
        );
        rt::check!(_cmp, V8_Fatal, c"b3 == R.GetBasicBlock(R.last_instruction_index(b3))");
    }
}

pub static InstructionCodegenTest_InstructionGetBasicBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_InstructionCodegenTest_InstructionGetBasicBlock_Test_test_info_() {
    *InstructionCodegenTest_InstructionGetBasicBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56e3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstructionGetBasicBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                396,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                396,
            ),
            unique_ptr_56e3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionCodegenTest_InstructionGetBasicBlock_Test>>(
                    TestFactoryImpl::<InstructionCodegenTest_InstructionGetBasicBlock_Test>::internal_new_b89be(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTest_InstructionGetBasicBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionIsGapAt_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionIsGapAt_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt_Test),
    pub delete: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt_Test),
    pub SetUp: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt_Test),
    pub TearDown: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt_Test),
    pub TestBody: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt_Test),
    pub Setup:
        unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionCodegenTest_InstructionIsGapAt_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTest_InstructionIsGapAt_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionCodegenTest_InstructionIsGapAt_Test_vtable {
        destroy: InstructionCodegenTest_InstructionIsGapAt_Test::dtor,
        delete: |p0| unsafe {
            InstructionCodegenTest_InstructionIsGapAt_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionCodegenTest_InstructionIsGapAt_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionCodegenTest_InstructionIsGapAt_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InstructionCodegenTest_InstructionIsGapAt_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, InstructionTester);
        InstructionTester::ctor(
            R,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let b0 = Schedule::start(&raw mut (*R).schedule);
        Schedule::AddReturn(&raw mut (*R).schedule, b0, InstructionTester::Int32Constant(R, 1));
        InstructionTester::allocCode(R);
        let i0 = Instruction::New(InstructionTester::zone(R), 100);
        let g = Instruction::New(InstructionTester::zone(R), 103);
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b0));
        InstructionSequence::AddInstruction((*R).code, i0);
        InstructionSequence::AddInstruction((*R).code, g);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b0));
        let _cmp =
            CmpEQImpl_i32_usize(2, ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions((*R).code)));
        rt::check!(_cmp, V8_Fatal, c"2 == R.code->instructions().size()");
    }
}

pub static InstructionCodegenTest_InstructionIsGapAt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InstructionCodegenTest_InstructionIsGapAt_Test_test_info_() {
    *InstructionCodegenTest_InstructionIsGapAt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c58d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstructionIsGapAt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                454,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                454,
            ),
            unique_ptr_c58d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionCodegenTest_InstructionIsGapAt_Test>>(
                    TestFactoryImpl::<InstructionCodegenTest_InstructionIsGapAt_Test>::internal_new_610b8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTest_InstructionIsGapAt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionIsGapAt2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionIsGapAt2_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt2_Test),
    pub delete: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt2_Test),
    pub SetUp: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt2_Test),
    pub TearDown: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt2_Test),
    pub TestBody: unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt2_Test),
    pub Setup:
        unsafe fn(*mut InstructionCodegenTest_InstructionIsGapAt2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionCodegenTest_InstructionIsGapAt2_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTest_InstructionIsGapAt2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionCodegenTest_InstructionIsGapAt2_Test_vtable {
        destroy: InstructionCodegenTest_InstructionIsGapAt2_Test::dtor,
        delete: |p0| unsafe {
            InstructionCodegenTest_InstructionIsGapAt2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionCodegenTest_InstructionIsGapAt2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionCodegenTest_InstructionIsGapAt2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InstructionCodegenTest_InstructionIsGapAt2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, InstructionTester);
        InstructionTester::ctor(
            R,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let b0 = Schedule::start(&raw mut (*R).schedule);
        let b1 = Schedule::end(&raw mut (*R).schedule);
        Schedule::AddGoto(&raw mut (*R).schedule, b0, b1);
        Schedule::AddReturn(&raw mut (*R).schedule, b1, InstructionTester::Int32Constant(R, 1));
        InstructionTester::allocCode(R);
        let i0 = Instruction::New(InstructionTester::zone(R), 100);
        let g = Instruction::New(InstructionTester::zone(R), 103);
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b0));
        InstructionSequence::AddInstruction((*R).code, i0);
        InstructionSequence::AddInstruction((*R).code, g);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b0));
        let i1 = Instruction::New(InstructionTester::zone(R), 102);
        let g1 = Instruction::New(InstructionTester::zone(R), 104);
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b1));
        InstructionSequence::AddInstruction((*R).code, i1);
        InstructionSequence::AddInstruction((*R).code, g1);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b1));
        let _cmp =
            CmpEQImpl_i32_usize(4, ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions((*R).code)));
        rt::check!(_cmp, V8_Fatal, c"4 == R.code->instructions().size()");
    }
}

pub static InstructionCodegenTest_InstructionIsGapAt2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InstructionCodegenTest_InstructionIsGapAt2_Test_test_info_() {
    *InstructionCodegenTest_InstructionIsGapAt2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20bd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstructionIsGapAt2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                471,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                471,
            ),
            unique_ptr_20bd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionCodegenTest_InstructionIsGapAt2_Test>>(
                    TestFactoryImpl::<InstructionCodegenTest_InstructionIsGapAt2_Test>::internal_new_33d80(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTest_InstructionIsGapAt2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionAddGapMove_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionCodegenTest_InstructionAddGapMove_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionCodegenTest_InstructionAddGapMove_Test),
    pub delete: unsafe fn(*mut InstructionCodegenTest_InstructionAddGapMove_Test),
    pub SetUp: unsafe fn(*mut InstructionCodegenTest_InstructionAddGapMove_Test),
    pub TearDown: unsafe fn(*mut InstructionCodegenTest_InstructionAddGapMove_Test),
    pub TestBody: unsafe fn(*mut InstructionCodegenTest_InstructionAddGapMove_Test),
    pub Setup:
        unsafe fn(*mut InstructionCodegenTest_InstructionAddGapMove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionCodegenTest_InstructionAddGapMove_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionCodegenTest_InstructionAddGapMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionCodegenTest_InstructionAddGapMove_Test_vtable {
        destroy: InstructionCodegenTest_InstructionAddGapMove_Test::dtor,
        delete: |p0| unsafe {
            InstructionCodegenTest_InstructionAddGapMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionCodegenTest_InstructionAddGapMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionCodegenTest_InstructionAddGapMove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const InstructionCodegenTest_InstructionAddGapMove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(R, InstructionTester);
        InstructionTester::ctor(
            R,
            TestWithIsolate::i_isolate(this as *const TestWithIsolate),
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
        );
        let b0 = Schedule::start(&raw mut (*R).schedule);
        Schedule::AddReturn(&raw mut (*R).schedule, b0, InstructionTester::Int32Constant(R, 1));
        InstructionTester::allocCode(R);
        let i0 = Instruction::New(InstructionTester::zone(R), 100);
        let g = Instruction::New(InstructionTester::zone(R), 103);
        InstructionSequence::StartBlock((*R).code, InstructionTester::RpoFor(R, b0));
        InstructionSequence::AddInstruction((*R).code, i0);
        InstructionSequence::AddInstruction((*R).code, g);
        InstructionSequence::EndBlock((*R).code, InstructionTester::RpoFor(R, b0));
        let _cmp =
            CmpEQImpl_i32_usize(2, ZoneVector::<*mut Instruction>::size(InstructionSequence::instructions((*R).code)));
        rt::check!(_cmp, V8_Fatal, c"2 == R.code->instructions().size()");
        let mut index: i32 = 0;
        let range_1 = InstructionSequence::instructions((*R).code);
        for instr in rt::values(
            ZoneVector::<*mut Instruction>::begin_const(range_1),
            ZoneVector::<*mut Instruction>::end_const(range_1),
        ) {
            let op1 = InstructionTester::Unallocated(R, index);
            index = index.wrapping_add(1);
            let op2 = InstructionTester::Unallocated(R, index);
            index = index.wrapping_add(1);
            ParallelMove::AddMove(
                Instruction::GetOrCreateParallelMove(instr, Instruction::START, InstructionTester::zone(R)),
                &raw const op1.base,
                &raw const op2.base,
            );
            let move_ = Instruction::GetParallelMove(instr, Instruction::START);
            rt::check!(!move_.is_null(), V8_Fatal, c"move");
            let _cmp = CmpEQImpl_usize(
                1,
                ZoneVector::<*mut MoveOperands>::size(move_ as *const ZoneVector<*mut MoveOperands>),
            );
            rt::check!(_cmp, V8_Fatal, c"1u == move->size()");
            let cur = *ZoneVector::<*mut MoveOperands>::at(move_ as *mut ZoneVector<*mut MoveOperands>, 0);
            rt::check!(
                InstructionOperand::Equals(&raw const op1.base, MoveOperands::source(cur)),
                V8_Fatal,
                c"op1.Equals(cur->source())"
            );
            rt::check!(
                InstructionOperand::Equals(&raw const op2.base, MoveOperands::destination(cur)),
                V8_Fatal,
                c"op2.Equals(cur->destination())"
            );
        }
    }
}

pub static InstructionCodegenTest_InstructionAddGapMove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InstructionCodegenTest_InstructionAddGapMove_Test_test_info_() {
    *InstructionCodegenTest_InstructionAddGapMove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_46b6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionCodegenTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InstructionAddGapMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                497,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                497,
            ),
            unique_ptr_46b6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionCodegenTest_InstructionAddGapMove_Test>>(
                    TestFactoryImpl::<InstructionCodegenTest_InstructionAddGapMove_Test>::internal_new_e135d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl InstructionCodegenTest_InstructionAddGapMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest_InstructionOperands_Test {
    pub base: InstructionTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionTest_InstructionOperands_Test_vtable {
    pub destroy: unsafe fn(*mut InstructionTest_InstructionOperands_Test),
    pub delete: unsafe fn(*mut InstructionTest_InstructionOperands_Test),
    pub SetUp: unsafe fn(*mut InstructionTest_InstructionOperands_Test),
    pub TearDown: unsafe fn(*mut InstructionTest_InstructionOperands_Test),
    pub TestBody: unsafe fn(*mut InstructionTest_InstructionOperands_Test),
    pub Setup: unsafe fn(*mut InstructionTest_InstructionOperands_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static InstructionTest_InstructionOperands_Test_VTABLE: rt::Const<(
    rt::VTable<InstructionTest_InstructionOperands_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: InstructionTest_InstructionOperands_Test_vtable {
        destroy: InstructionTest_InstructionOperands_Test::dtor,
        delete: |p0| unsafe {
            InstructionTest_InstructionOperands_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: InstructionTest_InstructionOperands_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl InstructionTest_InstructionOperands_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionTest::ctor(this as *mut InstructionTest);
        *(this as *mut *const rt::Table) =
            &raw const InstructionTest_InstructionOperands_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i = Instruction::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            101,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::OutputCount(i) as i32);
        rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(i->OutputCount())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::InputCount(i) as i32);
        rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(i->InputCount())");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(0, Instruction::TempCount(i) as i32);
        rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(i->TempCount())");
        let vreg: i32 = 15;
        let mut outputs: [InstructionOperand; 4] = [
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
        ];
        let mut inputs: [InstructionOperand; 4] = [
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
        ];
        let mut temps: [InstructionOperand; 4] = [
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
            UnallocatedOperand::new_ExtendedPolicy_i32(UnallocatedOperand::MUST_HAVE_REGISTER, vreg).base,
        ];
        let mut i: usize = 0;
        while i < rt::len(&raw const outputs) {
            let mut j: usize = 0;
            while j < rt::len(&raw const inputs) {
                let mut k: usize = 0;
                while k < rt::len(&raw const temps) {
                    let m = Instruction::New_usize(
                        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
                        ),
                        101,
                        i,
                        &raw mut outputs as *mut InstructionOperand,
                        j,
                        &raw mut inputs as *mut InstructionOperand,
                        k,
                        &raw mut temps as *mut InstructionOperand,
                    );
                    rt::check!(i == Instruction::OutputCount(m), V8_Fatal, c"i == m->OutputCount()");
                    rt::check!(j == Instruction::InputCount(m), V8_Fatal, c"j == m->InputCount()");
                    rt::check!(k == Instruction::TempCount(m), V8_Fatal, c"k == m->TempCount()");
                    for z in 0..i {
                        rt::check!(
                            InstructionOperand::Equals(
                                (&raw mut outputs as *mut InstructionOperand).add(z),
                                Instruction::OutputAt(m, z)
                            ),
                            V8_Fatal,
                            c"outputs[z].Equals(*m->OutputAt(z))"
                        );
                    }
                    for z in 0..j {
                        rt::check!(
                            InstructionOperand::Equals(
                                (&raw mut inputs as *mut InstructionOperand).add(z),
                                Instruction::InputAt(m, z)
                            ),
                            V8_Fatal,
                            c"inputs[z].Equals(*m->InputAt(z))"
                        );
                    }
                    for z in 0..k {
                        rt::check!(
                            InstructionOperand::Equals(
                                (&raw mut temps as *mut InstructionOperand).add(z),
                                Instruction::TempAt(m, z)
                            ),
                            V8_Fatal,
                            c"temps[z].Equals(*m->TempAt(z))"
                        );
                    }
                    k = k.wrapping_add(1);
                }
                j = j.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static InstructionTest_InstructionOperands_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_InstructionTest_InstructionOperands_Test_test_info_() {
    *InstructionTest_InstructionOperands_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a363);
            <basic_string<i8>>::ctor_0(t_1.p(), c"InstructionTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"InstructionOperands".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_InstructionTest(),
                SuiteApiResolver::<InstructionTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                    528,
                ),
                SuiteApiResolver::<InstructionTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/backend/instruction-unittest.cc".as_ptr(),
                    528,
                ),
                unique_ptr_a363::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<InstructionTest_InstructionOperands_Test>>(
                        TestFactoryImpl::<InstructionTest_InstructionOperands_Test>::internal_new_76b4a(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl InstructionTest_InstructionOperands_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionTest::dtor(this as *mut InstructionTest); }
}
