// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/register-allocator-unittest.cc

use crate::builtin_definitions::builtin;
use crate::lib::algorithm::count;
use crate::lib::ios::ios_base;
use crate::lib::memory::{
    UniquePtrRegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest,
    UniquePtrRegisterAllocatorTestCanAllocateFPRegistersTest,
    UniquePtrRegisterAllocatorTestCanAllocateThreeRegistersTest,
    UniquePtrRegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest,
    UniquePtrRegisterAllocatorTestDiamondManyPhisTest, UniquePtrRegisterAllocatorTestDiamondWithCallFirstBlockTest,
    UniquePtrRegisterAllocatorTestDiamondWithCallSecondBlockTest,
    UniquePtrRegisterAllocatorTestDoubleDiamondManyRedundantPhisTest,
    UniquePtrRegisterAllocatorTestMoveLotsOfConstantsTest,
    UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeDifferentTest,
    UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeTest,
    UniquePtrRegisterAllocatorTestRegressionLoadConstantBeforeSpillTest,
    UniquePtrRegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest,
    UniquePtrRegisterAllocatorTestRegressionSpillTwiceTest,
    UniquePtrRegisterAllocatorTestRegressionSplitBeforeAndMoveTest, UniquePtrRegisterAllocatorTestSimpleBranchTest,
    UniquePtrRegisterAllocatorTestSimpleDiamondPhiTest, UniquePtrRegisterAllocatorTestSimpleDiamondTest,
    UniquePtrRegisterAllocatorTestSimpleLoopTest, UniquePtrRegisterAllocatorTestSingleDeferredBlockSpillTest,
    UniquePtrRegisterAllocatorTestSpillPhiTest, UniquePtrRegisterAllocatorTestSplitBeforeInstruction2Test,
    UniquePtrRegisterAllocatorTestSplitBeforeInstructionTest,
    UniquePtrRegisterAllocatorTestTaggedConstantSlotReferenceMapTest,
    UniquePtrRegisterAllocatorTestValidMultipleDeferredBlockSpillsTest, allocator, make_unique, shared_ptr,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{get_t_0_tuple_2, get_t_1_tuple_2, make_tuple_move, tuple, tuple_2};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::arraysize;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode, JumpOptimizationInfo};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_base::NUM_REGISTERS;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::{AliasingKind, NO_SOURCE_POSITION};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, GapPosition, Instruction, InstructionOperand, InstructionSequence, LocationKind, MoveOperands,
    ParallelMove, PhiInstruction, ReferenceMap,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::turbofan_graph_visualizer::TurboJsonFile;
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::pipelines::{NO_LINKAGE, Pipeline};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::code_kind::CodeKind;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest, TestOperand, TestOperandType, VReg,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_register_allocator_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterfaceParameterType,
    WithParamInterfaceVtableParameterType, cmp_helper_ne,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{combine, range, values_in};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolderI32, ParamGenerator, ParamGeneratorParameterType,
    ParameterizedTestSuiteInfoSlotConstraintTest, ParameterizedTestSuiteRegistry, TestMetaFactoryBaseParameterType,
    TestMetaFactorySlotConstraintTestSlotConstraintTest, TestParamInfoParameterType, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};
use rt::offset_of;

/// We can't just use the size of the moves collection, because of
/// redundant moves which need to be discounted.
pub unsafe fn get_move_count(moves: *const ParallelMove) -> i32 {
    let mut move_count: i32 = 0;
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
        ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
    ) {
        if MoveOperands::is_eliminated(move_) || MoveOperands::is_redundant(move_) {
            continue;
        }
        move_count = move_count.wrapping_add(1);
    }
    move_count
}

pub unsafe fn are_operands_of_same_type(op: *const AllocatedOperand, test_op: *const TestOperand) -> bool {
    let test_op_is_reg = matches!((*test_op).type_, TestOperandType::FixedRegister | TestOperandType::Register);
    (InstructionOperand::is_register(&raw const (*op).base.base) && test_op_is_reg)
        || (InstructionOperand::is_stack_slot(&raw const (*op).base.base) && !test_op_is_reg)
}

pub unsafe fn allocated_operand_matches(op: *const AllocatedOperand, test_op: *const TestOperand) -> bool {
    are_operands_of_same_type(op, test_op)
        && (if InstructionOperand::is_register(&raw const (*op).base.base) {
            (*op).base.get_register().base.code() as i32
        } else {
            (*op).base.index()
        } == (*test_op).value
            || (*test_op).value == InstructionSequenceTest::NO_VALUE)
}

pub unsafe fn get_parallel_move_count(
    instr_index: i32,
    gap_pos: GapPosition,
    sequence: *const InstructionSequence,
) -> i32 {
    let moves = Instruction::get_parallel_move(InstructionSequence::instruction_at(sequence, instr_index), gap_pos)
        as *const ParallelMove;
    if moves.is_null() {
        return 0;
    }
    get_move_count(moves)
}

pub unsafe fn is_parallel_move_present(
    instr_index: i32,
    gap_pos: GapPosition,
    sequence: *const InstructionSequence,
    src: *const TestOperand,
    dest: *const TestOperand,
) -> bool {
    let moves = Instruction::get_parallel_move(InstructionSequence::instruction_at(sequence, instr_index), gap_pos)
        as *const ParallelMove;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        cmp_helper_ne::<ParallelMove>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"moves".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const moves,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t, Message);
                rt::temp!(t_2, AssertHelper);
                Message::construct(t.p());
                let a = t.live() as *const Message;
                AssertHelper::construct(
                    t_2.p(),
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                    64,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::assign(t_2.live(), a);
            }
        }
    }
    let mut found_match = false;
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
        ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
    ) {
        if MoveOperands::is_eliminated(move_) || MoveOperands::is_redundant(move_) {
            continue;
        }
        if allocated_operand_matches(&AllocatedOperand::cast_instruction_operand(MoveOperands::source_mut(move_)), src)
            && allocated_operand_matches(
                &AllocatedOperand::cast_instruction_operand(MoveOperands::destination_mut(move_)),
                dest,
            )
        {
            found_match = true;
            break;
        }
    }
    found_match
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest {
    pub base: InstructionSequenceTest,
}

impl RegisterAllocatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        InstructionSequenceTest::construct(this as *mut InstructionSequenceTest);
        *(this as *mut *const rt::Table) = &raw const REGISTER_ALLOCATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { InstructionSequenceTest::destroy(this as *mut InstructionSequenceTest); }

    #[inline]
    pub unsafe fn allocate(this: *mut Self) {
        InstructionSequenceTest::wire_blocks(this as *mut InstructionSequenceTest);
        let sequence = InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest);
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"testing".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData
                },
                InstructionSequence::zone(sequence),
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        rt::object!(zone_stats = ZoneStats::construct(Isolate::allocator(InstructionSequence::isolate(sequence))));
        rt::object!(
            data = PipelineData::construct(
                zone_stats,
                TurboshaftPipelineKind::CSA,
                std::ptr::null_mut::<Isolate>(),
                info,
                &{
                    let mut v = rt::room!(AssemblerOptions);
                    v.record_reloc_info_for_serialization = !InstructionSequence::isolate(sequence).is_null();
                    v.enable_root_relative_access = false;
                    v.enable_simulator_code = false;
                    v.isolate_independent_code = false;
                    v.builtin_call_jump_mode = BuiltinCallJumpMode::Absolute;
                    v.use_pc_relative_calls_and_jumps_for_mksnapshot = false;
                    v.generating_embedded_builtin = false;
                    v.code_range_base = 0;
                    v.collect_win64_unwind_info = false;
                    v.emit_code_comments = FlagValues::CODE_COMMENTS.to_bool();
                    v.is_wasm = false;
                    v
                },
                NO_SOURCE_POSITION
            )
        );
        PipelineData::initialize_codegen_component(
            data,
            <shared_ptr<OsrHelper>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<JumpOptimizationInfo>(),
        );
        PipelineData::initialize_frame_data(data, std::ptr::null_mut::<CallDescriptor>());
        PipelineData::initialize_instruction_component_with_sequence(data, sequence);
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
            print_str(
                print_str(
                    print_str(json_of as *mut basic_ostream, c"{\"function\":\"".as_ptr()),
                    rt::scoped(OptimizedCompilationInfo::get_debug_name(info)).0.get(),
                ),
                c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
            );
        }
        rt::scoped!(Pipeline, pipeline = Pipeline::new_no_linkage(data, NO_LINKAGE));
        check!(
            Pipeline::allocate_registers_register_configuration(
                &raw mut pipeline,
                InstructionSequenceTest::config(this as *mut InstructionSequenceTest),
                true
            ),
            c"pipeline.AllocateRegisters(config(), true)"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_VTABLE: rt::Const<(rt::VTable<RegisterAllocatorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegisterAllocatorTestVtable {
            destroy: RegisterAllocatorTest::destroy,
            delete: |p0| unsafe {
                RegisterAllocatorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            does_register_allocation: |p0| unsafe {
                InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCanAllocateThreeRegistersTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestCanAllocateThreeRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        // return p0 + p1;
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let a_reg = InstructionSequenceTest::parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let b_reg = InstructionSequenceTest::parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let c_reg = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(a_reg, 1),
            InstructionSequenceTest::reg(b_reg, 0),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::return_(this as *mut InstructionSequenceTest, c_reg);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestCanAllocateThreeRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanAllocateThreeRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                108,
            ),
            UniquePtrRegisterAllocatorTestCanAllocateThreeRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestCanAllocateThreeRegistersTest>>(TestFactoryImplVtable::<RegisterAllocatorTestCanAllocateThreeRegistersTest>::new_register_allocator_test_can_allocate_three_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestCanAllocateThreeRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_THREE_REGISTERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCanAllocateThreeRegistersTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestCanAllocateThreeRegistersTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestCanAllocateThreeRegistersTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestCanAllocateThreeRegistersTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestCanAllocateThreeRegistersTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestCanAllocateThreeRegistersTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestCanAllocateThreeRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestCanAllocateThreeRegistersTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_THREE_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestCanAllocateThreeRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestCanAllocateThreeRegistersTestVtable {
        destroy: RegisterAllocatorTestCanAllocateThreeRegistersTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestCanAllocateThreeRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestCanAllocateThreeRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !matches!(FP_ALIASING, AliasingKind::Combine) {
            return;
        }
        // Four double registers give two Simd128 registers under combine aliasing;
        // the second Simd128 register aliases the two upper double registers.
        InstructionSequenceTest::set_num_regs(this as *mut InstructionSequenceTest, 4, 4);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        // Occupy the first Simd128 register for the whole block.
        let blocker = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fp_reg(0, InstructionSequenceTest::SIMD128),
        );
        // The Simd128 value below has to share resources with the fixed double
        // definition that follows, since that double aliases the only remaining
        // Simd128 register.
        let simd = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fp_reg(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::SIMD128),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fp_reg(2, InstructionSequenceTest::FLOAT64),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let use_ = InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(simd, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(blocker, 0),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
        let d2 = AllocatedOperand::new(LocationKind::REGISTER, InstructionSequenceTest::FLOAT64, 2);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        (*Instruction::input_at_mut(use_, 0)).is_any_location_operand()
                    ),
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"use->InputAt(0)->IsAnyLocationOperand()".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(InstructionOperand::interferes_with(
                        Instruction::input_at_mut(use_, 0),
                        &raw const d2.base.base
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"use->InputAt(0)->InterferesWith(d2)".as_ptr(),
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

pub static REGISTER_ALLOCATOR_TEST_COMBINE_FP_ALIASING_SIMD128_INACTIVE_DOUBLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_combine_fp_aliasing_simd128_inactive_double_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_COMBINE_FP_ALIASING_SIMD128_INACTIVE_DOUBLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CombineFPAliasingSimd128InactiveDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    120,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                120,
            ),
            UniquePtrRegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest>>(TestFactoryImplVtable::<RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest>::new_register_allocator_test_combine_fp_aliasing_simd128_inactive_double_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_COMBINE_FP_ALIASING_SIMD128_INACTIVE_DOUBLE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest),
    pub setup: unsafe fn(
        *mut RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation:
        unsafe fn(*const RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_COMBINE_FP_ALIASING_SIMD128_INACTIVE_DOUBLE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTestVtable {
        destroy: RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCanAllocateFPRegistersTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestCanAllocateFPRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let mut inputs: [TestOperand; 6] = [
            InstructionSequenceTest::reg(
                InstructionSequenceTest::fp_parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::FLOAT64,
                ),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                InstructionSequenceTest::fp_parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::FLOAT64,
                ),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                InstructionSequenceTest::fp_parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::FLOAT32,
                ),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                InstructionSequenceTest::fp_parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::FLOAT32,
                ),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                InstructionSequenceTest::fp_parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::SIMD128,
                ),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                InstructionSequenceTest::fp_parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::SIMD128,
                ),
                InstructionSequenceTest::NO_VALUE,
            ),
        ];
        let out1 = InstructionSequenceTest::emit_oi(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fp_reg(1, InstructionSequenceTest::FLOAT64),
            arraysize!(inputs),
            &raw mut inputs as *mut TestOperand,
        );
        InstructionSequenceTest::return_(this as *mut InstructionSequenceTest, out1);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_FP_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_can_allocate_fp_registers_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_FP_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestCanAllocateFPRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CanAllocateFPRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    145,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                145,
            ),
            UniquePtrRegisterAllocatorTestCanAllocateFPRegistersTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestCanAllocateFPRegistersTest>>(TestFactoryImplVtable::<RegisterAllocatorTestCanAllocateFPRegistersTest>::new_register_allocator_test_can_allocate_fp_registers_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestCanAllocateFPRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_FP_REGISTERS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCanAllocateFPRegistersTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestCanAllocateFPRegistersTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestCanAllocateFPRegistersTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestCanAllocateFPRegistersTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestCanAllocateFPRegistersTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestCanAllocateFPRegistersTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestCanAllocateFPRegistersTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestCanAllocateFPRegistersTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_FP_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestCanAllocateFPRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestCanAllocateFPRegistersTestVtable {
        destroy: RegisterAllocatorTestCanAllocateFPRegistersTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestCanAllocateFPRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestCanAllocateFPRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleLoopTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSimpleLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        // i = K;
        // while(true) { i++ }
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let i_reg = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        // Add a branch around the loop to ensure the end-block
        // is connected.
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::reg(
                    InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::NO_VALUE,
                ),
                3,
                1,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_loop(this as *mut InstructionSequenceTest, 1);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::phi(this as *mut InstructionSequenceTest, i_reg, 2);
        let ipp = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::same(),
            InstructionSequenceTest::reg(VReg::from_phi_instruction(phi), InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::use_(InstructionSequenceTest::define_constant(
                this as *mut InstructionSequenceTest,
                0,
            )),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::set_input(this as *mut InstructionSequenceTest, phi, 1, ipp);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                0,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::end_loop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_loop_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSimpleLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    158,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                158,
            ),
            UniquePtrRegisterAllocatorTestSimpleLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSimpleLoopTest>>(TestFactoryImplVtable::<RegisterAllocatorTestSimpleLoopTest>::new_register_allocator_test_simple_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSimpleLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SIMPLE_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleLoopTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSimpleLoopTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSimpleLoopTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSimpleLoopTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSimpleLoopTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSimpleLoopTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSimpleLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSimpleLoopTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSimpleLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSimpleLoopTestVtable {
        destroy: RegisterAllocatorTestSimpleLoopTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSimpleLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSimpleLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleBranchTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSimpleBranchTest {
    pub unsafe fn test_body(this: *mut Self) {
        // return i ? K1 : K2
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let i = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(InstructionSequenceTest::reg(i, InstructionSequenceTest::NO_VALUE), 1, 2),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::return_(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::return_(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_BRANCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_branch_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_BRANCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSimpleBranchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleBranch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    188,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                188,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                188,
            ),
            UniquePtrRegisterAllocatorTestSimpleBranchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSimpleBranchTest>>(TestFactoryImplVtable::<RegisterAllocatorTestSimpleBranchTest>::new_register_allocator_test_simple_branch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSimpleBranchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SIMPLE_BRANCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleBranchTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSimpleBranchTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSimpleBranchTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSimpleBranchTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSimpleBranchTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSimpleBranchTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSimpleBranchTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSimpleBranchTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_BRANCH_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSimpleBranchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSimpleBranchTestVtable {
        destroy: RegisterAllocatorTestSimpleBranchTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSimpleBranchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSimpleBranchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleDiamondTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSimpleDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        // return p0 ? p0 : p0
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let param = InstructionSequenceTest::parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::reg(param, InstructionSequenceTest::NO_VALUE),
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
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::return_(this as *mut InstructionSequenceTest, param);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_diamond_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSimpleDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    205,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                205,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                205,
            ),
            UniquePtrRegisterAllocatorTestSimpleDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSimpleDiamondTest>>(TestFactoryImplVtable::<RegisterAllocatorTestSimpleDiamondTest>::new_register_allocator_test_simple_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSimpleDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleDiamondTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSimpleDiamondTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSimpleDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSimpleDiamondTestVtable {
        destroy: RegisterAllocatorTestSimpleDiamondTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSimpleDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSimpleDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleDiamondPhiTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSimpleDiamondPhiTest {
    pub unsafe fn test_body(this: *mut Self) {
        // return i ? K1 : K2
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::reg(
                    InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::NO_VALUE,
                ),
                1,
                2,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let t_val = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let f_val = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(
                VReg::from_phi_instruction(InstructionSequenceTest::phi_v_reg(
                    this as *mut InstructionSequenceTest,
                    t_val,
                    f_val,
                    VReg::new(),
                    VReg::new(),
                )),
                InstructionSequenceTest::NO_VALUE,
            ),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_PHI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_diamond_phi_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_PHI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSimpleDiamondPhiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleDiamondPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    224,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                224,
            ),
            UniquePtrRegisterAllocatorTestSimpleDiamondPhiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSimpleDiamondPhiTest>>(TestFactoryImplVtable::<RegisterAllocatorTestSimpleDiamondPhiTest>::new_register_allocator_test_simple_diamond_phi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSimpleDiamondPhiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_PHI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleDiamondPhiTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondPhiTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondPhiTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondPhiTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondPhiTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondPhiTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSimpleDiamondPhiTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSimpleDiamondPhiTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_PHI_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSimpleDiamondPhiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSimpleDiamondPhiTestVtable {
        destroy: RegisterAllocatorTestSimpleDiamondPhiTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSimpleDiamondPhiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSimpleDiamondPhiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondManyPhisTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestDiamondManyPhisTest {
    pub unsafe fn test_body(this: *mut Self) {
        let phis = NUM_REGISTERS as i32 * 2;
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::reg(
                    InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::NO_VALUE,
                ),
                1,
                2,
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        rt::local!(t_vals, [VReg; 32]);
        rt::construct_array(t_vals as *mut VReg, rt::len(t_vals), |e_1| *e_1 = VReg::new());
        for i in 0..phis {
            *(t_vals as *mut VReg).offset(i as isize) =
                InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        }
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        rt::local!(f_vals, [VReg; 32]);
        rt::construct_array(f_vals as *mut VReg, rt::len(f_vals), |e_2| *e_2 = VReg::new());
        for i in 0..phis {
            *(f_vals as *mut VReg).offset(i as isize) =
                InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        }
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        rt::local!(merged, [TestOperand; 32]);
        rt::construct_array(merged as *mut TestOperand, rt::len(merged), |e_3| *e_3 = TestOperand::new());
        for i in 0..phis {
            *(merged as *mut TestOperand).offset(i as isize) =
                InstructionSequenceTest::use_(VReg::from_phi_instruction(InstructionSequenceTest::phi_v_reg(
                    this as *mut InstructionSequenceTest,
                    *(t_vals as *mut VReg).offset(i as isize),
                    *(f_vals as *mut VReg).offset(i as isize),
                    VReg::new(),
                    VReg::new(),
                )));
        }
        InstructionSequenceTest::return_(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::emit_call(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
                phis as usize,
                merged as *mut TestOperand,
            ),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_MANY_PHIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_diamond_many_phis_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DIAMOND_MANY_PHIS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestDiamondManyPhisTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondManyPhis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    244,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                244,
            ),
            UniquePtrRegisterAllocatorTestDiamondManyPhisTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestDiamondManyPhisTest>>(TestFactoryImplVtable::<RegisterAllocatorTestDiamondManyPhisTest>::new_register_allocator_test_diamond_many_phis_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestDiamondManyPhisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_DIAMOND_MANY_PHIS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondManyPhisTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestDiamondManyPhisTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestDiamondManyPhisTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestDiamondManyPhisTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestDiamondManyPhisTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestDiamondManyPhisTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestDiamondManyPhisTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestDiamondManyPhisTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_MANY_PHIS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestDiamondManyPhisTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestDiamondManyPhisTestVtable {
        destroy: RegisterAllocatorTestDiamondManyPhisTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestDiamondManyPhisTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestDiamondManyPhisTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest {
    pub unsafe fn test_body(this: *mut Self) {
        let phis = NUM_REGISTERS as i32 * 2;
        // First diamond.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        rt::local!(vals, [VReg; 32]);
        rt::construct_array(vals as *mut VReg, rt::len(vals), |e_1| *e_1 = VReg::new());
        for i in 0..phis {
            *(vals as *mut VReg).offset(i as isize) = InstructionSequenceTest::parameter(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::slot_i32(-1 - i, InstructionSequenceTest::NO_REP),
            );
        }
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::reg(
                    InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::NO_VALUE,
                ),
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
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        // Second diamond.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::reg(
                    InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::NO_VALUE,
                ),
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
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        rt::local!(merged, [TestOperand; 32]);
        rt::construct_array(merged as *mut TestOperand, rt::len(merged), |e_2| *e_2 = TestOperand::new());
        for i in 0..phis {
            *(merged as *mut TestOperand).offset(i as isize) =
                InstructionSequenceTest::use_(VReg::from_phi_instruction(InstructionSequenceTest::phi_v_reg(
                    this as *mut InstructionSequenceTest,
                    *(vals as *mut VReg).offset(i as isize),
                    *(vals as *mut VReg).offset(i as isize),
                    VReg::new(),
                    VReg::new(),
                )));
        }
        InstructionSequenceTest::return_(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::emit_call(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                phis as usize,
                merged as *mut TestOperand,
            ),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_DOUBLE_DIAMOND_MANY_REDUNDANT_PHIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_double_diamond_many_redundant_phis_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DOUBLE_DIAMOND_MANY_REDUNDANT_PHIS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestDoubleDiamondManyRedundantPhisTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DoubleDiamondManyRedundantPhis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    275,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                275,
            ),
            UniquePtrRegisterAllocatorTestDoubleDiamondManyRedundantPhisTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest>>(TestFactoryImplVtable::<RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest>::new_register_allocator_test_double_diamond_many_redundant_phis_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_DOUBLE_DIAMOND_MANY_REDUNDANT_PHIS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDoubleDiamondManyRedundantPhisTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest),
    pub setup:
        unsafe fn(*mut RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_DOUBLE_DIAMOND_MANY_REDUNDANT_PHIS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestDoubleDiamondManyRedundantPhisTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestDoubleDiamondManyRedundantPhisTestVtable {
        destroy: RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest {
    pub unsafe fn test_body(this: *mut Self) {
        let num_regs: usize = 3;
        // Override number of registers.
        InstructionSequenceTest::set_num_regs(this as *mut InstructionSequenceTest, num_regs as i32, num_regs as i32);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let constant = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        let mut parameters = rt::room!([VReg; 4]);
        rt::construct_array(&raw mut parameters as *mut VReg, rt::len(&raw const parameters), |e_1| *e_1 = VReg::new());
        let mut i: usize = 0;
        while i < arraysize!(parameters) {
            *(&raw mut parameters as *mut VReg).add(i) =
                InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
            i += 1;
        }
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        let mut phis = rt::room!([*mut PhiInstruction; 4]);
        InstructionSequenceTest::start_loop(this as *mut InstructionSequenceTest, 2);
        // Loop header.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let mut i: usize = 0;
        while i < arraysize!(parameters) {
            *(&raw mut phis as *mut *mut PhiInstruction).add(i) = InstructionSequenceTest::phi(
                this as *mut InstructionSequenceTest,
                *(&raw mut parameters as *mut VReg).add(i),
                2,
            );
            i += 1;
        }
        // Perform some computations.
        // something like phi[i] += const
        let mut i: usize = 0;
        while i < arraysize!(parameters) {
            let result = InstructionSequenceTest::emit_oi_test_operand(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::same(),
                InstructionSequenceTest::reg(
                    VReg::from_phi_instruction(*(&raw mut phis as *mut *mut PhiInstruction).add(i)),
                    InstructionSequenceTest::NO_VALUE,
                ),
                InstructionSequenceTest::use_(constant),
                TestOperand::new(),
                TestOperand::new(),
            );
            InstructionSequenceTest::set_input(
                this as *mut InstructionSequenceTest,
                *(&raw mut phis as *mut *mut PhiInstruction).add(i),
                1,
                result,
            );
            i += 1;
        }
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::reg(
                    InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::NO_VALUE,
                ),
                1,
                2,
            ),
        );
        // Jump back to loop header.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                -1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::end_loop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::return_(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_PHIS_NEED_TOO_MANY_REGISTERS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_phis_need_too_many_registers_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_PHIS_NEED_TOO_MANY_REGISTERS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegressionPhisNeedTooManyRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                313,
            ),
            UniquePtrRegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest>,
                >(TestFactoryImplVtable::<
                    RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest,
                >::new_register_allocator_test_regression_phis_need_too_many_registers_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_REGRESSION_PHIS_NEED_TOO_MANY_REGISTERS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest),
    pub setup: unsafe fn(
        *mut RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_PHIS_NEED_TOO_MANY_REGISTERS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTestVtable {
        destroy: RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSpillPhiTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSpillPhiTest {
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
        let left = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let right = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::phi_v_reg(
            this as *mut InstructionSequenceTest,
            left,
            right,
            VReg::new(),
            VReg::new(),
        );
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(VReg::from_phi_instruction(phi), InstructionSequenceTest::NO_VALUE),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_SPILL_PHI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_spill_phi_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SPILL_PHI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSpillPhiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SpillPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                361,
            ),
            UniquePtrRegisterAllocatorTestSpillPhiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSpillPhiTest>>(TestFactoryImplVtable::<RegisterAllocatorTestSpillPhiTest>::new_register_allocator_test_spill_phi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSpillPhiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SPILL_PHI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSpillPhiTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSpillPhiTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSpillPhiTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSpillPhiTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSpillPhiTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSpillPhiTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSpillPhiTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSpillPhiTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SPILL_PHI_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSpillPhiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSpillPhiTestVtable {
        destroy: RegisterAllocatorTestSpillPhiTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSpillPhiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSpillPhiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestMoveLotsOfConstantsTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestMoveLotsOfConstantsTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        rt::local!(constants, [VReg; 16]);
        rt::construct_array(constants as *mut VReg, rt::len(constants), |e_1| *e_1 = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(constants) {
            *(constants as *mut VReg).add(i) =
                InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
            i += 1;
        }
        rt::local!(call_ops, [TestOperand; 32]);
        rt::construct_array(call_ops as *mut TestOperand, rt::len(call_ops), |e_2| *e_2 = TestOperand::new());
        for i in 0..NUM_REGISTERS as i32 {
            *(call_ops as *mut TestOperand).offset(i as isize) =
                InstructionSequenceTest::reg(*(constants as *mut VReg).offset(i as isize), i);
        }
        for i in 0..NUM_REGISTERS as i32 {
            *(call_ops as *mut TestOperand).offset((i + NUM_REGISTERS as i32) as isize) =
                InstructionSequenceTest::slot(*(constants as *mut VReg).offset(i as isize), i);
        }
        InstructionSequenceTest::emit_call(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            rt::len(call_ops),
            call_ops as *mut TestOperand,
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_MOVE_LOTS_OF_CONSTANTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_move_lots_of_constants_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_MOVE_LOTS_OF_CONSTANTS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestMoveLotsOfConstantsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveLotsOfConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    382,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                382,
            ),
            UniquePtrRegisterAllocatorTestMoveLotsOfConstantsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestMoveLotsOfConstantsTest>>(TestFactoryImplVtable::<RegisterAllocatorTestMoveLotsOfConstantsTest>::new_register_allocator_test_move_lots_of_constants_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestMoveLotsOfConstantsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_MOVE_LOTS_OF_CONSTANTS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestMoveLotsOfConstantsTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestMoveLotsOfConstantsTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestMoveLotsOfConstantsTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestMoveLotsOfConstantsTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestMoveLotsOfConstantsTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestMoveLotsOfConstantsTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestMoveLotsOfConstantsTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestMoveLotsOfConstantsTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_MOVE_LOTS_OF_CONSTANTS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestMoveLotsOfConstantsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestMoveLotsOfConstantsTestVtable {
        destroy: RegisterAllocatorTestMoveLotsOfConstantsTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestMoveLotsOfConstantsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestMoveLotsOfConstantsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSplitBeforeInstructionTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSplitBeforeInstructionTest {
    pub unsafe fn test_body(this: *mut Self) {
        let num_regs: i32 = 6;
        InstructionSequenceTest::set_num_regs(this as *mut InstructionSequenceTest, num_regs, num_regs);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        // Stack parameters/spilled values.
        let p_0 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
        );
        let p_1 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
        );
        // Fill registers.
        rt::local!(values, [VReg; 6]);
        rt::construct_array(values as *mut VReg, rt::len(values), |e_1| *e_1 = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(values) {
            *(values as *mut VReg).add(i) = InstructionSequenceTest::define(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::reg_i32(i as i32, InstructionSequenceTest::NO_REP),
            );
            i += 1;
        }
        // values[0] will be split in the second half of this instruction.
        // Models Intel mod instructions.
        InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(p_0, 1),
            InstructionSequenceTest::unique_reg(p_1),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg((*values)[0], 0),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_split_before_instruction_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSplitBeforeInstructionTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitBeforeInstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    401,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                401,
            ),
            UniquePtrRegisterAllocatorTestSplitBeforeInstructionTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSplitBeforeInstructionTest>>(TestFactoryImplVtable::<RegisterAllocatorTestSplitBeforeInstructionTest>::new_register_allocator_test_split_before_instruction_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSplitBeforeInstructionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSplitBeforeInstructionTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstructionTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstructionTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstructionTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstructionTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstructionTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstructionTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSplitBeforeInstructionTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSplitBeforeInstructionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSplitBeforeInstructionTestVtable {
        destroy: RegisterAllocatorTestSplitBeforeInstructionTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSplitBeforeInstructionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSplitBeforeInstructionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSplitBeforeInstruction2Test {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSplitBeforeInstruction2Test {
    pub unsafe fn test_body(this: *mut Self) {
        let num_regs: i32 = 6;
        InstructionSequenceTest::set_num_regs(this as *mut InstructionSequenceTest, num_regs, num_regs);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        // Stack parameters/spilled values.
        let p_0 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
        );
        let p_1 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
        );
        // Fill registers.
        rt::local!(values, [VReg; 6]);
        rt::construct_array(values as *mut VReg, rt::len(values), |e_1| *e_1 = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(values) {
            *(values as *mut VReg).add(i) = InstructionSequenceTest::define(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::reg_i32(i as i32, InstructionSequenceTest::NO_REP),
            );
            i += 1;
        }
        // values[0] and [1] will be split in the second half of this instruction.
        InstructionSequenceTest::emit_ooi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(p_0, 0),
            InstructionSequenceTest::reg(p_1, 1),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg((*values)[0], InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::reg((*values)[1], InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION2_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_split_before_instruction2_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION2_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSplitBeforeInstruction2Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SplitBeforeInstruction2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    426,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                426,
            ),
            UniquePtrRegisterAllocatorTestSplitBeforeInstruction2Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSplitBeforeInstruction2Test>>(TestFactoryImplVtable::<RegisterAllocatorTestSplitBeforeInstruction2Test>::new_register_allocator_test_split_before_instruction2_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSplitBeforeInstruction2Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION2_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSplitBeforeInstruction2TestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstruction2Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstruction2Test),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstruction2Test),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstruction2Test),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstruction2Test),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSplitBeforeInstruction2Test) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSplitBeforeInstruction2Test) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION2_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSplitBeforeInstruction2TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSplitBeforeInstruction2TestVtable {
        destroy: RegisterAllocatorTestSplitBeforeInstruction2Test::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSplitBeforeInstruction2Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSplitBeforeInstruction2Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestNestedDiamondPhiMergeTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestNestedDiamondPhiMergeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Outer diamond.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::imm(this as *mut InstructionSequenceTest, 0),
                1,
                5,
            ),
        );
        // Diamond 1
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
        let ll = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let lr = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let l_phi =
            InstructionSequenceTest::phi_v_reg(this as *mut InstructionSequenceTest, ll, lr, VReg::new(), VReg::new());
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                5,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        // Diamond 2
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
        let rl = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let rr = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let r_phi =
            InstructionSequenceTest::phi_v_reg(this as *mut InstructionSequenceTest, rl, rr, VReg::new(), VReg::new());
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        // Outer diamond merge.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::phi_v_reg(
            this as *mut InstructionSequenceTest,
            VReg::from_phi_instruction(l_phi),
            VReg::from_phi_instruction(r_phi),
            VReg::new(),
            VReg::new(),
        );
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(VReg::from_phi_instruction(phi), InstructionSequenceTest::NO_VALUE),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_nested_diamond_phi_merge_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedDiamondPhiMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    450,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                450,
            ),
            UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestNestedDiamondPhiMergeTest>>(TestFactoryImplVtable::<RegisterAllocatorTestNestedDiamondPhiMergeTest>::new_register_allocator_test_nested_diamond_phi_merge_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestNestedDiamondPhiMergeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestNestedDiamondPhiMergeTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestNestedDiamondPhiMergeTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestNestedDiamondPhiMergeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestNestedDiamondPhiMergeTestVtable {
        destroy: RegisterAllocatorTestNestedDiamondPhiMergeTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestNestedDiamondPhiMergeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestNestedDiamondPhiMergeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Outer diamond.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(
                InstructionSequenceTest::imm(this as *mut InstructionSequenceTest, 0),
                1,
                5,
            ),
        );
        // Diamond 1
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
        let ll = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let lr = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let l_phi =
            InstructionSequenceTest::phi_v_reg(this as *mut InstructionSequenceTest, ll, lr, VReg::new(), VReg::new());
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                5,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        // Diamond 2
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
        let rl = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let rr = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(3, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let r_phi =
            InstructionSequenceTest::phi_v_reg(this as *mut InstructionSequenceTest, rl, rr, VReg::new(), VReg::new());
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        // Outer diamond merge.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::phi_v_reg(
            this as *mut InstructionSequenceTest,
            VReg::from_phi_instruction(l_phi),
            VReg::from_phi_instruction(r_phi),
            VReg::new(),
            VReg::new(),
        );
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(VReg::from_phi_instruction(phi), InstructionSequenceTest::NO_VALUE),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_DIFFERENT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_nested_diamond_phi_merge_different_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_DIFFERENT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeDifferentTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"NestedDiamondPhiMergeDifferent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    496,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                496,
            ),
            UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeDifferentTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest>>(TestFactoryImplVtable::<RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest>::new_register_allocator_test_nested_diamond_phi_merge_different_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_DIFFERENT_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestNestedDiamondPhiMergeDifferentTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest),
    pub setup:
        unsafe fn(*mut RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_DIFFERENT_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestNestedDiamondPhiMergeDifferentTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestNestedDiamondPhiMergeDifferentTestVtable {
        destroy: RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionSplitBeforeAndMoveTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestRegressionSplitBeforeAndMoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        // Fill registers.
        rt::local!(values, [VReg; 16]);
        rt::construct_array(values as *mut VReg, rt::len(values), |e_1| *e_1 = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(values) {
            'next: {
                if i == 0 || i == 1 {
                    // Leave a hole for c_1 to take.
                    break 'next;
                }
                *(values as *mut VReg).add(i) = InstructionSequenceTest::define(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::reg_i32(i as i32, InstructionSequenceTest::NO_REP),
                );
            }
            i += 1;
        }
        let c_0 = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        let c_1 = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(c_0, 0),
            InstructionSequenceTest::unique_reg(c_1),
            TestOperand::new(),
            TestOperand::new(),
        );
        // Use previous values to force c_1 to split before the previous instruction.
        let mut i: usize = 0;
        while i < rt::len(values) {
            'next: {
                if i == 0 || i == 1 {
                    break 'next;
                }
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::reg(*(values as *mut VReg).add(i), i as i32),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            i += 1;
        }
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_SPLIT_BEFORE_AND_MOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_split_before_and_move_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_SPLIT_BEFORE_AND_MOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestRegressionSplitBeforeAndMoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegressionSplitBeforeAndMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    542,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                542,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                542,
            ),
            UniquePtrRegisterAllocatorTestRegressionSplitBeforeAndMoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestRegressionSplitBeforeAndMoveTest>>(TestFactoryImplVtable::<RegisterAllocatorTestRegressionSplitBeforeAndMoveTest>::new_register_allocator_test_regression_split_before_and_move_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestRegressionSplitBeforeAndMoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_REGRESSION_SPLIT_BEFORE_AND_MOVE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionSplitBeforeAndMoveTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestRegressionSplitBeforeAndMoveTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestRegressionSplitBeforeAndMoveTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestRegressionSplitBeforeAndMoveTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestRegressionSplitBeforeAndMoveTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestRegressionSplitBeforeAndMoveTest),
    pub setup:
        unsafe fn(*mut RegisterAllocatorTestRegressionSplitBeforeAndMoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestRegressionSplitBeforeAndMoveTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_SPLIT_BEFORE_AND_MOVE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestRegressionSplitBeforeAndMoveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestRegressionSplitBeforeAndMoveTestVtable {
        destroy: RegisterAllocatorTestRegressionSplitBeforeAndMoveTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestRegressionSplitBeforeAndMoveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestRegressionSplitBeforeAndMoveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionSpillTwiceTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestRegressionSpillTwiceTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let p_0 = InstructionSequenceTest::parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::unique(p_0),
            InstructionSequenceTest::reg(p_0, 1),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_SPILL_TWICE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_spill_twice_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_SPILL_TWICE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestRegressionSpillTwiceTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegressionSpillTwice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    568,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                568,
            ),
            UniquePtrRegisterAllocatorTestRegressionSpillTwiceTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestRegressionSpillTwiceTest>>(TestFactoryImplVtable::<RegisterAllocatorTestRegressionSpillTwiceTest>::new_register_allocator_test_regression_spill_twice_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestRegressionSpillTwiceTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_REGRESSION_SPILL_TWICE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionSpillTwiceTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestRegressionSpillTwiceTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestRegressionSpillTwiceTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestRegressionSpillTwiceTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestRegressionSpillTwiceTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestRegressionSpillTwiceTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestRegressionSpillTwiceTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestRegressionSpillTwiceTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_SPILL_TWICE_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestRegressionSpillTwiceTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestRegressionSpillTwiceTestVtable {
        destroy: RegisterAllocatorTestRegressionSpillTwiceTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestRegressionSpillTwiceTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestRegressionSpillTwiceTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        // Fill registers.
        rt::local!(values, [VReg; 16]);
        rt::construct_array(values as *mut VReg, rt::len(values), |e_1| *e_1 = VReg::new());
        let mut i: usize = rt::len(values);
        while i > 0 {
            *(values as *mut VReg).add(i - 1) = InstructionSequenceTest::define(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::reg_i32((i - 1) as i32, InstructionSequenceTest::NO_REP),
            );
            i -= 1;
        }
        let c = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        let to_spill = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_loop(this as *mut InstructionSequenceTest, 1);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        // Create a use for c in second half of prev block's last gap
        InstructionSequenceTest::phi_v_reg(
            this as *mut InstructionSequenceTest,
            c,
            VReg::new(),
            VReg::new(),
            VReg::new(),
        );
        let mut i: usize = rt::len(values);
        while i > 0 {
            InstructionSequenceTest::phi_v_reg(
                this as *mut InstructionSequenceTest,
                *(values as *mut VReg).add(i - 1),
                VReg::new(),
                VReg::new(),
                VReg::new(),
            );
            i -= 1;
        }
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::end_loop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        // Force c to split within to_spill's definition.
        InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(c, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(to_spill, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_LOAD_CONSTANT_BEFORE_SPILL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_load_constant_before_spill_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_LOAD_CONSTANT_BEFORE_SPILL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestRegressionLoadConstantBeforeSpillTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RegressionLoadConstantBeforeSpill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    577,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                577,
            ),
            UniquePtrRegisterAllocatorTestRegressionLoadConstantBeforeSpillTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest>,
                >(TestFactoryImplVtable::<
                    RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest,
                >::new_register_allocator_test_regression_load_constant_before_spill_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_REGRESSION_LOAD_CONSTANT_BEFORE_SPILL_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionLoadConstantBeforeSpillTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest),
    pub setup: unsafe fn(
        *mut RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_LOAD_CONSTANT_BEFORE_SPILL_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestRegressionLoadConstantBeforeSpillTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestRegressionLoadConstantBeforeSpillTestVtable {
        destroy: RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondWithCallFirstBlockTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestDiamondWithCallFirstBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let x = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE), 1, 2),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_FIRST_BLOCK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_diamond_with_call_first_block_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_FIRST_BLOCK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestDiamondWithCallFirstBlockTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondWithCallFirstBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    611,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                611,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                611,
            ),
            UniquePtrRegisterAllocatorTestDiamondWithCallFirstBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestDiamondWithCallFirstBlockTest>>(TestFactoryImplVtable::<RegisterAllocatorTestDiamondWithCallFirstBlockTest>::new_register_allocator_test_diamond_with_call_first_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestDiamondWithCallFirstBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_FIRST_BLOCK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondWithCallFirstBlockTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallFirstBlockTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallFirstBlockTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallFirstBlockTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallFirstBlockTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallFirstBlockTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallFirstBlockTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestDiamondWithCallFirstBlockTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_FIRST_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestDiamondWithCallFirstBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestDiamondWithCallFirstBlockTestVtable {
        destroy: RegisterAllocatorTestDiamondWithCallFirstBlockTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestDiamondWithCallFirstBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestDiamondWithCallFirstBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondWithCallSecondBlockTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestDiamondWithCallSecondBlockTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let x = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE), 1, 2),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_SECOND_BLOCK_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_diamond_with_call_second_block_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_SECOND_BLOCK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestDiamondWithCallSecondBlockTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondWithCallSecondBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    631,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                631,
            ),
            UniquePtrRegisterAllocatorTestDiamondWithCallSecondBlockTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestDiamondWithCallSecondBlockTest>>(TestFactoryImplVtable::<RegisterAllocatorTestDiamondWithCallSecondBlockTest>::new_register_allocator_test_diamond_with_call_second_block_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestDiamondWithCallSecondBlockTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_SECOND_BLOCK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondWithCallSecondBlockTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallSecondBlockTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallSecondBlockTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallSecondBlockTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallSecondBlockTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestDiamondWithCallSecondBlockTest),
    pub setup:
        unsafe fn(*mut RegisterAllocatorTestDiamondWithCallSecondBlockTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestDiamondWithCallSecondBlockTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_SECOND_BLOCK_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestDiamondWithCallSecondBlockTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestDiamondWithCallSecondBlockTestVtable {
        destroy: RegisterAllocatorTestDiamondWithCallSecondBlockTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestDiamondWithCallSecondBlockTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestDiamondWithCallSecondBlockTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSingleDeferredBlockSpillTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestSingleDeferredBlockSpillTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B0
        let var = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(InstructionSequenceTest::reg(var, InstructionSequenceTest::NO_VALUE), 1, 2),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B1
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, true); // B2
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(var, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B3
        InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B4
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(var, 0),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
        let var_def_index: i32 = 1;
        let call_index: i32 = 3;
        // We should have no parallel moves at the "var_def_index" position.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"GetParallelMoveCount(var_def_index, Instruction::START, sequence())".as_ptr(),
                &0,
                &get_parallel_move_count(
                    var_def_index,
                    GapPosition::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        678,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // The spill should be performed at the position "call_index".
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_parallel_move_present(
                        call_index,
                        GapPosition::START,
                        InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                        &InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
                        &InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        682,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsParallelMovePresent(call_index, Instruction::START, sequence(), Reg(0), Slot(0))"
                                    .as_ptr(),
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
}

pub static REGISTER_ALLOCATOR_TEST_SINGLE_DEFERRED_BLOCK_SPILL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_single_deferred_block_spill_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SINGLE_DEFERRED_BLOCK_SPILL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestSingleDeferredBlockSpillTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SingleDeferredBlockSpill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    651,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                651,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                651,
            ),
            UniquePtrRegisterAllocatorTestSingleDeferredBlockSpillTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestSingleDeferredBlockSpillTest>>(TestFactoryImplVtable::<RegisterAllocatorTestSingleDeferredBlockSpillTest>::new_register_allocator_test_single_deferred_block_spill_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestSingleDeferredBlockSpillTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_SINGLE_DEFERRED_BLOCK_SPILL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSingleDeferredBlockSpillTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestSingleDeferredBlockSpillTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestSingleDeferredBlockSpillTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestSingleDeferredBlockSpillTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestSingleDeferredBlockSpillTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestSingleDeferredBlockSpillTest),
    pub setup: unsafe fn(*mut RegisterAllocatorTestSingleDeferredBlockSpillTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestSingleDeferredBlockSpillTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_SINGLE_DEFERRED_BLOCK_SPILL_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestSingleDeferredBlockSpillTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestSingleDeferredBlockSpillTestVtable {
        destroy: RegisterAllocatorTestSingleDeferredBlockSpillTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestSingleDeferredBlockSpillTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestSingleDeferredBlockSpillTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B0
        let var1 = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let var2 = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let var3 = InstructionSequenceTest::emit_oi_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(InstructionSequenceTest::reg(var1, 0), 1, 2),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, true); // B1
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(var1, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                5,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B2
        InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B3
        InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(InstructionSequenceTest::reg(var2, 0), 1, 2),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, true); // B4
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(var2, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                2,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B5
        InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false); // B6
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(var3, 2),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::fall_through(),
        );
        let def_of_v2: i32 = 2;
        let call_in_b1: i32 = 4;
        let call_in_b4: i32 = 10;
        let end_of_b1: i32 = 5;
        let end_of_b4: i32 = 11;
        let start_of_b6: i32 = 14;
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
        let var3_reg: i32 = 2;
        let var3_slot: i32 = 2;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(is_parallel_move_present(
                        def_of_v2,
                        GapPosition::START,
                        InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                        &InstructionSequenceTest::reg_i32(var3_reg, InstructionSequenceTest::NO_REP),
                        &InstructionSequenceTest::slot_i32(
                            InstructionSequenceTest::NO_VALUE,
                            InstructionSequenceTest::NO_REP
                        )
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        729,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(def_of_v2, Instruction::START, sequence(), Reg(var3_reg), Slot())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(is_parallel_move_present(
                        call_in_b1,
                        GapPosition::START,
                        InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                        &InstructionSequenceTest::reg_i32(var3_reg, InstructionSequenceTest::NO_REP),
                        &InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        731,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(call_in_b1, Instruction::START, sequence(), Reg(var3_reg), Slot(var3_slot))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(is_parallel_move_present(
                        end_of_b1,
                        GapPosition::START,
                        InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                        &InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP),
                        &InstructionSequenceTest::reg_i32(
                            InstructionSequenceTest::NO_VALUE,
                            InstructionSequenceTest::NO_REP
                        )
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        733,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(end_of_b1, Instruction::START, sequence(), Slot(var3_slot), Reg())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(is_parallel_move_present(
                        call_in_b4,
                        GapPosition::START,
                        InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                        &InstructionSequenceTest::reg_i32(var3_reg, InstructionSequenceTest::NO_REP),
                        &InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        736,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(call_in_b4, Instruction::START, sequence(), Reg(var3_reg), Slot(var3_slot))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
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
                    assertion_result: AssertionResult::from_bool(is_parallel_move_present(
                        end_of_b4,
                        GapPosition::START,
                        InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                        &InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP),
                        &InstructionSequenceTest::reg_i32(
                            InstructionSequenceTest::NO_VALUE,
                            InstructionSequenceTest::NO_REP
                        )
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        738,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(end_of_b4, Instruction::START, sequence(), Slot(var3_slot), Reg())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"GetParallelMoveCount(start_of_b6, Instruction::START, sequence())".as_ptr(),
                &0,
                &get_parallel_move_count(
                    start_of_b6,
                    GapPosition::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REGISTER_ALLOCATOR_TEST_VALID_MULTIPLE_DEFERRED_BLOCK_SPILLS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_valid_multiple_deferred_block_spills_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_VALID_MULTIPLE_DEFERRED_BLOCK_SPILLS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestValidMultipleDeferredBlockSpillsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValidMultipleDeferredBlockSpills".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    685,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                685,
            ),
            UniquePtrRegisterAllocatorTestValidMultipleDeferredBlockSpillsTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest>,
                >(TestFactoryImplVtable::<
                    RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest,
                >::new_register_allocator_test_valid_multiple_deferred_block_spills_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_VALID_MULTIPLE_DEFERRED_BLOCK_SPILLS_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestValidMultipleDeferredBlockSpillsTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest),
    pub setup:
        unsafe fn(*mut RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_VALID_MULTIPLE_DEFERRED_BLOCK_SPILLS_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestValidMultipleDeferredBlockSpillsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestValidMultipleDeferredBlockSpillsTestVtable {
        destroy: RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParameterType {
    FixedSlot,
    Slot,
    Register,
    FixedRegister,
}

pub static PARAMETER_TYPES: rt::Const<[ParameterType; 4]> = rt::Const::new([
    ParameterType::FixedSlot,
    ParameterType::Slot,
    ParameterType::Register,
    ParameterType::FixedRegister,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTest {
    pub base_register_allocator_test: RegisterAllocatorTest,
    pub base_with_param_interface: WithParamInterfaceParameterType,
}

impl SlotConstraintTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        (*this).base_with_param_interface = WithParamInterfaceParameterType::new();
        *(this as *mut *const rt::Table) = &raw const SLOT_CONSTRAINT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_with_param_interface.vptr = &raw const SLOT_CONSTRAINT_TEST_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        WithParamInterfaceParameterType::destroy(&raw mut (*this).base_with_param_interface);
        RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest);
    }

    pub const MAX_VARIANT: i32 = 5;

    #[inline]
    pub unsafe fn parameter_type(this: *const Self) -> ParameterType {
        *get_t_0_tuple_2::<ParameterType, i32>(WithParamInterfaceParameterType::get_param())
    }

    #[inline]
    pub unsafe fn variant(this: *const Self) -> i32 {
        *get_t_1_tuple_2::<ParameterType, i32>(WithParamInterfaceParameterType::get_param())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTestVtable {
    pub destroy: unsafe fn(*mut SlotConstraintTest),
    pub delete: unsafe fn(*mut SlotConstraintTest),
    pub set_up: unsafe fn(*mut SlotConstraintTest),
    pub tear_down: unsafe fn(*mut SlotConstraintTest),
    pub test_body: unsafe fn(*mut SlotConstraintTest),
    pub setup: unsafe fn(*mut SlotConstraintTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const SlotConstraintTest) -> bool,
}

pub static SLOT_CONSTRAINT_TEST_VTABLE: rt::Const<(
    rt::VTable<SlotConstraintTestVtable>,
    rt::VTable<WithParamInterfaceVtableParameterType>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SlotConstraintTestVtable {
            destroy: SlotConstraintTest::destroy,
            delete: |p0| unsafe {
                SlotConstraintTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            does_register_allocation: |p0| unsafe {
                InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SlotConstraintTest, base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableParameterType {
            destroy: |p0| unsafe {
                SlotConstraintTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SlotConstraintTest, base_with_param_interface))
                        as *mut SlotConstraintTest,
                )
            },
            delete: |p0| unsafe {
                SlotConstraintTest::destroy(
                    (p0 as *mut u8).sub(offset_of!(SlotConstraintTest, base_with_param_interface))
                        as *mut SlotConstraintTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SlotConstraintTest, base_with_param_interface)) as *mut rt::c_void
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTestSlotConstraintTest {
    pub base: SlotConstraintTest,
}

impl SlotConstraintTestSlotConstraintTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let p_0: VReg = match SlotConstraintTest::parameter_type(this as *const SlotConstraintTest) {
            ParameterType::FixedSlot => InstructionSequenceTest::parameter(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            ),
            ParameterType::Slot => InstructionSequenceTest::parameter(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            ),
            ParameterType::Register => InstructionSequenceTest::parameter(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
            ),
            ParameterType::FixedRegister => InstructionSequenceTest::parameter(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            ),
        };
        match SlotConstraintTest::variant(this as *const SlotConstraintTest) {
            0 => {
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    InstructionSequenceTest::reg(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            1 => {
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            2 => {
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::reg(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            3 => {
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::reg(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            4 => {
                InstructionSequenceTest::emit_i_test_operand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::slot(p_0, -1),
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    InstructionSequenceTest::reg(p_0, InstructionSequenceTest::NO_VALUE),
                    InstructionSequenceTest::reg(p_0, 1),
                );
            }
            _ => {
                unreachable!();
            }
        }
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p() = SlotConstraintTestSlotConstraintTest::add_to_registry();
}

impl SlotConstraintTestSlotConstraintTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SlotConstraintTest::destroy(this as *mut SlotConstraintTest); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfoSlotConstraintTest::add_test_pattern(
                ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_slot_constraint_test(
                    UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"SlotConstraintTest".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    {
                        CodeLocation::construct(
                            t_2.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t_3.p(),
                                    c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_3.live()
                            },
                            770,
                        );
                        t_2.live()
                    },
                ),
                c"SlotConstraintTest".as_ptr(),
                c"SlotConstraint".as_ptr(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactorySlotConstraintTestSlotConstraintTest>())
                        as *mut TestMetaFactorySlotConstraintTestSlotConstraintTest,
                    TestMetaFactorySlotConstraintTestSlotConstraintTest::new(),
                ) as *mut TestMetaFactoryBaseParameterType,
                {
                    CodeLocation::construct(
                        t_5.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_4.p(),
                                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_4.live()
                        },
                        770,
                    );
                    t_5.live()
                },
            );
        }
        0
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        SlotConstraintTest::construct(this as *mut SlotConstraintTest);
        *(this as *mut *const rt::Table) =
            &raw const SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_with_param_interface.vptr =
            &raw const SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE.0.1.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTestSlotConstraintTestVtable {
    pub destroy: unsafe fn(*mut SlotConstraintTestSlotConstraintTest),
    pub delete: unsafe fn(*mut SlotConstraintTestSlotConstraintTest),
    pub set_up: unsafe fn(*mut SlotConstraintTestSlotConstraintTest),
    pub tear_down: unsafe fn(*mut SlotConstraintTestSlotConstraintTest),
    pub test_body: unsafe fn(*mut SlotConstraintTestSlotConstraintTest),
    pub setup: unsafe fn(*mut SlotConstraintTestSlotConstraintTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const SlotConstraintTestSlotConstraintTest) -> bool,
}

pub static SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE: rt::Const<(
    rt::VTable<SlotConstraintTestSlotConstraintTestVtable>,
    rt::VTable<WithParamInterfaceVtableParameterType>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SlotConstraintTestSlotConstraintTestVtable {
            destroy: SlotConstraintTestSlotConstraintTest::destroy,
            delete: |p0| unsafe {
                SlotConstraintTestSlotConstraintTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: SlotConstraintTestSlotConstraintTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
            does_register_allocation: |p0| unsafe {
                InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterfaceVtableParameterType {
            destroy: |p0| unsafe {
                SlotConstraintTestSlotConstraintTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface))
                        as *mut SlotConstraintTestSlotConstraintTest,
                )
            },
            delete: |p0| unsafe {
                SlotConstraintTestSlotConstraintTest::destroy(
                    (p0 as *mut u8)
                        .sub(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface))
                        as *mut SlotConstraintTestSlotConstraintTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8)
                        .sub(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

pub unsafe fn gtest_register_allocator_test_slot_constraint_test_eval_generate_name_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfoParameterType,
) {
    if always_false() {
        let mut t = rt::room!(tuple<CartesianProductHolderI32>);
        {
            rt::temp!(t_2, ParamGenerator<ParameterType>);
            rt::temp!(t_3, ParamGenerator<i32>);
            rt::temp!(t_4, CartesianProductHolderI32);
            combine::<ParamGenerator<ParameterType>, ParamGenerator<i32>, *const ParamGenerator<ParameterType>>(
                t_4.p(),
                {
                    values_in::<ParameterType, 4>(t_2.p(), PARAMETER_TYPES.p());
                    t_2.live()
                },
                {
                    range(t_3.p(), 0, SlotConstraintTest::MAX_VARIANT);
                    t_3.live()
                },
            );
            make_tuple_move::<CartesianProductHolderI32>(&raw mut t, t_4.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    default_param_name_2::<tuple_2<ParameterType, i32>>(ret, *info);
}

pub unsafe fn gtest_register_allocator_test_slot_constraint_test_eval_generator_(
    ret: *mut ParamGeneratorParameterType,
) {
    {
        rt::temp!(t, ParamGenerator<ParameterType>);
        rt::temp!(t_2, ParamGenerator<i32>);
        rt::temp!(t_3, CartesianProductHolderI32);
        combine::<ParamGenerator<ParameterType>, ParamGenerator<i32>, *const ParamGenerator<ParameterType>>(
            t_3.p(),
            {
                values_in::<ParameterType, 4>(t.p(), PARAMETER_TYPES.p());
                t.live()
            },
            {
                range(t_2.p(), 0, SlotConstraintTest::MAX_VARIANT);
                t_2.live()
            },
        );
        CartesianProductHolderI32::to_parameter_type_tuple_param_generator(ret, t_3.live());
    }
}

pub static GTEST_REGISTER_ALLOCATOR_TEST_SLOT_CONSTRAINT_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_register_allocator_test_slot_constraint_test_dummy() {
    *GTEST_REGISTER_ALLOCATOR_TEST_SLOT_CONSTRAINT_TEST_DUMMY.p() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfoSlotConstraintTest::add_test_suite_instantiation(
            ParameterizedTestSuiteRegistry::get_test_suite_pattern_holder_slot_constraint_test(
                UnitTest::parameterized_test_registry(UnitTest::get_instance()),
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"SlotConstraintTest".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        816,
                    );
                    t_2.live()
                },
            ),
            {
                <basic_string<i8>>::construct_with_s(
                    t_4.p(),
                    c"RegisterAllocatorTest".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t_4.live()
            },
            Some(gtest_register_allocator_test_slot_constraint_test_eval_generator_),
            Some(gtest_register_allocator_test_slot_constraint_test_eval_generate_name_),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
            816,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::set_num_regs(this as *mut InstructionSequenceTest, 3, 1);
        // B0 (non-deferred): branch selector `c`, value `d` used at the deferred
        // jump, and phi inputs `w0..w2` creating register pressure.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let c = InstructionSequenceTest::parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let d = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let w0 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let w1 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let w2 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::branch(InstructionSequenceTest::reg(c, InstructionSequenceTest::NO_VALUE), 1, 2),
        ); // succs: B1 (deferred), B2
        // B1 (deferred): a call clobbers all registers, defs re-occupy all
        // registers, ending with a jump that uses `d` in a register. The next block
        // in RPO order (B2) is not deferred.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, true);
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let z0 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let z1 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        let z2 = InstructionSequenceTest::define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg_i32(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::NO_REP),
        );
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(2, InstructionSequenceTest::reg(d, InstructionSequenceTest::NO_VALUE)),
        ); // succ: B3
        // B2 (non-deferred; predecessor B0).
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::emit_nop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::end_block(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::jump(
                1,
                TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
            ),
        ); // succ: B3
        // B3: merge with phis keeping `z0..z2` live out of B1, and a late use of `d`
        // so that its split child survives past the B2 block boundary.
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let p0 = VReg::from_phi_instruction(InstructionSequenceTest::phi_v_reg(
            this as *mut InstructionSequenceTest,
            z0,
            w0,
            VReg::new(),
            VReg::new(),
        ));
        let p1 = VReg::from_phi_instruction(InstructionSequenceTest::phi_v_reg(
            this as *mut InstructionSequenceTest,
            z1,
            w1,
            VReg::new(),
            VReg::new(),
        ));
        let p2 = VReg::from_phi_instruction(InstructionSequenceTest::phi_v_reg(
            this as *mut InstructionSequenceTest,
            z2,
            w2,
            VReg::new(),
            VReg::new(),
        ));
        InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::use_(d),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::use_(p0),
            InstructionSequenceTest::use_(p1),
            InstructionSequenceTest::use_(p2),
            TestOperand::new(),
        );
        InstructionSequenceTest::return_(this as *mut InstructionSequenceTest, p0);
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static REGISTER_ALLOCATOR_TEST_ALLOCATE_BLOCKED_REG_DEFERRED_CLAMP_BELOW_START_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_allocate_blocked_reg_deferred_clamp_below_start_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_ALLOCATE_BLOCKED_REG_DEFERRED_CLAMP_BELOW_START_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AllocateBlockedRegDeferredClampBelowStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    818,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                818,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                818,
            ),
            UniquePtrRegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest>>(TestFactoryImplVtable::<RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest>::new_register_allocator_test_allocate_blocked_reg_deferred_clamp_below_start_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_ALLOCATE_BLOCKED_REG_DEFERRED_CLAMP_BELOW_START_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest),
    pub setup: unsafe fn(
        *mut RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation:
        unsafe fn(*const RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_ALLOCATE_BLOCKED_REG_DEFERRED_CLAMP_BELOW_START_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTestVtable {
        destroy: RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestTaggedConstantSlotReferenceMapTest {
    pub base: RegisterAllocatorTest,
}

impl RegisterAllocatorTestTaggedConstantSlotReferenceMapTest {
    pub unsafe fn test_body(this: *mut Self) {
        InstructionSequenceTest::start_block(this as *mut InstructionSequenceTest, false);
        let tagged_const = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        InstructionSequence::mark_as_representation(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            MachineRepresentation::Tagged,
            tagged_const.value,
        );
        let compressed_const = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        InstructionSequence::mark_as_representation(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            MachineRepresentation::Compressed,
            compressed_const.value,
        );
        let untagged_const = InstructionSequenceTest::define_constant(this as *mut InstructionSequenceTest, 0);
        // First call uses reference constants in registers before any slot
        // constraint; their constant spill slots are not yet initialized here.
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::reg(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        let call1_index = InstructionSequence::last_instruction_index(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Second call requires stack slots for all three constants, including
        // duplicate slot inputs for `tagged_const`.
        let mut call2_inputs: [TestOperand; 4] = [
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(compressed_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(untagged_const, InstructionSequenceTest::NO_VALUE),
        ];
        InstructionSequenceTest::emit_call(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
            arraysize!(call2_inputs),
            &raw mut call2_inputs as *mut TestOperand,
        );
        let call2_index = InstructionSequence::last_instruction_index(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Third call uses reference constants in registers rather than slots.
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-3, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::reg(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        let call3_index = InstructionSequence::last_instruction_index(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Fourth call again requires stack slots for both reference constants.
        InstructionSequenceTest::emit_call_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot_i32(-4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        let call4_index = InstructionSequence::last_instruction_index(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Non-call instruction requiring stack slots (e.g. eager deoptimize) has no
        // ReferenceMap; verify slots are assigned without null-dereferencing it.
        let non_call = InstructionSequenceTest::emit_i_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        ) as *const Instruction;
        InstructionSequenceTest::return_test_operand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::reg(tagged_const, InstructionSequenceTest::NO_VALUE),
        );
        InstructionSequenceTest::end_block(this as *mut InstructionSequenceTest, InstructionSequenceTest::last());
        RegisterAllocatorTest::allocate(this as *mut RegisterAllocatorTest);
        let call1 = InstructionSequence::instruction_at(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call1_index,
        ) as *const Instruction;
        let call2 = InstructionSequence::instruction_at(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call2_index,
        ) as *const Instruction;
        let call3 = InstructionSequence::instruction_at(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call3_index,
        ) as *const Instruction;
        let call4 = InstructionSequence::instruction_at(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call4_index,
        ) as *const Instruction;
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Instruction::has_reference_map(call1)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        904,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call1->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Instruction::has_reference_map(call2)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        905,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call2->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Instruction::has_reference_map(call3)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        906,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call3->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Instruction::has_reference_map(call4)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        907,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call4->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Instruction::has_reference_map(non_call)),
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        908,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"non_call->HasReferenceMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let tagged_slot = *Instruction::input_at(call2, 0);
        let compressed_slot = *Instruction::input_at(call2, 2);
        let untagged_slot = *Instruction::input_at(call2, 3);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::is_stack_slot(
                        &raw const tagged_slot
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        913,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.IsStackSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::is_stack_slot(
                        &raw const compressed_slot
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        914,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compressed_slot.IsStackSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::is_stack_slot(
                        &raw const untagged_slot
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
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        915,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"untagged_slot.IsStackSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(InstructionOperand::equals(
                        &raw const tagged_slot,
                        Instruction::input_at(call2, 1)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.Equals(*call2->InputAt(1))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(InstructionOperand::equals(
                        &raw const tagged_slot,
                        Instruction::input_at(call4, 0)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        917,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.Equals(*call4->InputAt(0))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(InstructionOperand::equals(
                        &raw const compressed_slot,
                        Instruction::input_at(call4, 1)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        918,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compressed_slot.Equals(*call4->InputAt(1))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(InstructionOperand::equals(
                        &raw const tagged_slot,
                        Instruction::input_at(non_call, 0)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        919,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.Equals(*non_call->InputAt(0))".as_ptr(),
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
                    assertion_result: AssertionResult::from_bool(InstructionOperand::equals(
                        &raw const compressed_slot,
                        Instruction::input_at(non_call, 1)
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
                            __data: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size: 69,
                            _of: std::marker::PhantomData,
                        },
                        920,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compressed_slot.Equals(*non_call->InputAt(1))".as_ptr(),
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
        let count_in_ref_map = RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure { _empty: 0 };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call1, tagged_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call1,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        928,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call1, compressed_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call1,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        929,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call2, tagged_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call2,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        930,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call2, compressed_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call2,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        931,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call2, untagged_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call2,
                    &raw const untagged_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        932,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call3, tagged_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call3,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        933,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call3, compressed_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call3,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        934,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call4, tagged_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call4,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        935,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, isize>(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call4, compressed_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure::call(
                    &raw const count_in_ref_map,
                    call4,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        936,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static REGISTER_ALLOCATOR_TEST_TAGGED_CONSTANT_SLOT_REFERENCE_MAP_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_tagged_constant_slot_reference_map_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_TAGGED_CONSTANT_SLOT_REFERENCE_MAP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrRegisterAllocatorTestTaggedConstantSlotReferenceMapTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TaggedConstantSlotReferenceMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    860,
                );
                t_2.live()
            },
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                860,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                860,
            ),
            UniquePtrRegisterAllocatorTestTaggedConstantSlotReferenceMapTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<RegisterAllocatorTestTaggedConstantSlotReferenceMapTest>>(TestFactoryImplVtable::<RegisterAllocatorTestTaggedConstantSlotReferenceMapTest>::new_register_allocator_test_tagged_constant_slot_reference_map_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure {
    pub _empty: u8,
}

impl RegisterAllocatorTestTaggedConstantSlotReferenceMapTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, call: *const Instruction, op: *const InstructionOperand) -> isize {
        let refs = ReferenceMap::reference_operands(Instruction::reference_map(call));
        count::<*const InstructionOperand, *const InstructionOperand>(
            ZoneVector::<InstructionOperand>::begin_const(refs),
            ZoneVector::<InstructionOperand>::end_const(refs),
            op,
        )
    }
}

impl RegisterAllocatorTestTaggedConstantSlotReferenceMapTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        RegisterAllocatorTest::construct(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const REGISTER_ALLOCATOR_TEST_TAGGED_CONSTANT_SLOT_REFERENCE_MAP_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { RegisterAllocatorTest::destroy(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestTaggedConstantSlotReferenceMapTestVtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTestTaggedConstantSlotReferenceMapTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTestTaggedConstantSlotReferenceMapTest),
    pub set_up: unsafe fn(*mut RegisterAllocatorTestTaggedConstantSlotReferenceMapTest),
    pub tear_down: unsafe fn(*mut RegisterAllocatorTestTaggedConstantSlotReferenceMapTest),
    pub test_body: unsafe fn(*mut RegisterAllocatorTestTaggedConstantSlotReferenceMapTest),
    pub setup:
        unsafe fn(*mut RegisterAllocatorTestTaggedConstantSlotReferenceMapTest) -> *mut TestSetupShouldBeSpelledSetUp,
    pub does_register_allocation: unsafe fn(*const RegisterAllocatorTestTaggedConstantSlotReferenceMapTest) -> bool,
}

pub static REGISTER_ALLOCATOR_TEST_TAGGED_CONSTANT_SLOT_REFERENCE_MAP_TEST_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTestTaggedConstantSlotReferenceMapTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTestTaggedConstantSlotReferenceMapTestVtable {
        destroy: RegisterAllocatorTestTaggedConstantSlotReferenceMapTest::destroy,
        delete: |p0| unsafe {
            RegisterAllocatorTestTaggedConstantSlotReferenceMapTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: RegisterAllocatorTestTaggedConstantSlotReferenceMapTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        does_register_allocation: |p0| unsafe {
            InstructionSequenceTest::does_register_allocation(p0 as *const InstructionSequenceTest)
        },
    },
},));
