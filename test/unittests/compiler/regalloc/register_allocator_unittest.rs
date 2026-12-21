// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/register-allocator-unittest.cc

use std::marker::PhantomData;
use std::ptr;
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
use crate::lib::ostream::print_str;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{TupleCartesianProductHolder, TupleParamGeneratorParamGenerator, make_tuple};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::macros::arraysize;
use crate::src::codegen::assembler::{AssemblerOptions, BuiltinCallJumpMode};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_base::NUM_REGISTERS;
use crate::src::codegen::x64::register_x64::FP_ALIASING;
use crate::src::common::globals::{AliasingKind, NO_SOURCE_POSITION};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, GapPosition, Instruction, InstructionOperand, InstructionSequence, LocationKind, ParallelMove,
    PhiInstruction,
};
use crate::src::compiler::turbofan_graph_visualizer::TurboJsonFile;
use crate::src::compiler::turboshaft::phase::{PipelineData, TurboshaftPipelineKind};
use crate::src::compiler::turboshaft::pipelines::{NO_LINKAGE, Pipeline};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::code_kind::CodeKind;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest, TestOperand, TestOperandType, VReg,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleParameterType, get_copy_i32_parameter_type_0, get_copy_i32_parameter_type_1,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_register_allocator_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, UnitTest, WithParamInterface, WithParamInterfaceVtable,
    assert_false, assert_true, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_ne_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{combine, range, values_in};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl, always_false,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolderParameterType, ParamGenerator, TestMetaFactory, TestParamInfo, default_param_name_2,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

/// We can't just use the size of the moves collection, because of
/// redundant moves which need to be discounted.
pub unsafe fn get_move_count(moves: Ptr<ParallelMove>) -> i32 {
    let mut move_count: i32 = 0;
    for move_ in rt::values(moves.begin(), moves.end()) {
        if move_.is_eliminated() || move_.is_redundant() {
            continue;
        }
        move_count = move_count.wrapping_add(1);
    }
    move_count
}

pub unsafe fn are_operands_of_same_type(op: Ptr<AllocatedOperand>, test_op: Ptr<TestOperand>) -> bool {
    let test_op_is_reg = matches!(test_op.type_, TestOperandType::FixedRegister | TestOperandType::Register);
    (op.is_register() && test_op_is_reg) || (op.is_stack_slot() && !test_op_is_reg)
}

pub unsafe fn allocated_operand_matches(op: Ptr<AllocatedOperand>, test_op: Ptr<TestOperand>) -> bool {
    are_operands_of_same_type(op, test_op)
        && (if op.is_register() { op.get_register().code() as i32 } else { op.index() } == test_op.value
            || test_op.value == InstructionSequenceTest::NO_VALUE)
}

pub unsafe fn get_parallel_move_count(
    instr_index: i32,
    gap_pos: GapPosition,
    sequence: Ptr<InstructionSequence>,
) -> i32 {
    let moves = sequence.instruction_at(instr_index).get_parallel_move_mut(gap_pos);
    if moves.is_null() {
        return 0;
    }
    get_move_count(moves)
}

pub unsafe fn is_parallel_move_present(
    instr_index: i32,
    gap_pos: GapPosition,
    sequence: Ptr<InstructionSequence>,
    src: Ptr<TestOperand>,
    dest: Ptr<TestOperand>,
) -> bool {
    let moves = sequence.instruction_at(instr_index).get_parallel_move_mut(gap_pos);
    expect_ne_2!(
        Ptr::to(&mut Ptr::null()),
        moves.p(),
        ParallelMove,
        c"moves",
        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
        64
    );
    let mut found_match = false;
    for move_ in rt::values(moves.begin(), moves.end()) {
        if move_.is_eliminated() || move_.is_redundant() {
            continue;
        }
        if allocated_operand_matches(Ptr::to(&mut AllocatedOperand::cast_instruction_operand(move_.source_mut())), src)
            && allocated_operand_matches(
                Ptr::to(&mut AllocatedOperand::cast_instruction_operand(move_.destination_mut())),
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

rt::derives!(RegisterAllocatorTest, base: InstructionSequenceTest);

impl RegisterAllocatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        InstructionSequenceTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { InstructionSequenceTest::destroy(self); }

    #[inline]
    pub unsafe fn allocate(&self) {
        self.wire_blocks();
        let sequence = self.sequence();
        rt::object!(
            info = OptimizedCompilationInfo::construct(
                string_view::of(c"testing"),
                sequence.zone(),
                CodeKind::FOR_TESTING,
                builtin::NoBuiltinId
            )
        );
        rt::object!(zone_stats = ZoneStats::construct(sequence.isolate().allocator()));
        rt::object!(
            data = PipelineData::construct(
                zone_stats,
                TurboshaftPipelineKind::CSA,
                Ptr::null(),
                info,
                Ptr::to(&mut {
                    let mut v = rt::room!(AssemblerOptions);
                    v.record_reloc_info_for_serialization = !sequence.isolate().is_null();
                    v.enable_root_relative_access = false;
                    v.enable_simulator_code = false;
                    v.isolate_independent_code = false;
                    v.builtin_call_jump_mode = BuiltinCallJumpMode::Absolute;
                    v.use_pc_relative_calls_and_jumps_for_mksnapshot = false;
                    v.generating_embedded_builtin = false;
                    v.code_range_base = 0;
                    v.collect_win64_unwind_info = false;
                    v.emit_code_comments = FlagValues::CODE_COMMENTS.to_value();
                    v.is_wasm = false;
                    v
                }),
                NO_SOURCE_POSITION
            )
        );
        data.initialize_codegen_component(shared_ptr::from_ptrrtcvoid(Ptr::null()), Ptr::null());
        data.initialize_frame_data(Ptr::null());
        data.initialize_instruction_component_with_sequence(sequence);
        if info.trace_turbo_json() {
            rt::object!(json_of = TurboJsonFile::construct(info, ios_base::TRUNC));
            print_str(
                print_str(
                    print_str(json_of.cast(), c"{\"function\":\"".p()),
                    rt::scoped(info.get_debug_name()).0.get(),
                ),
                c"\", \"source\":\"\",\n\"phases\":[".p(),
            );
        }
        rt::scoped!(Pipeline, pipeline = Pipeline::new_no_linkage(data, NO_LINKAGE));
        check!(
            pipeline.allocate_registers_register_configuration(self.config(), true),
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
        type_info: ptr::null(),
        slots: RegisterAllocatorTestVtable {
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
            does_register_allocation: |p0| unsafe {
                Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCanAllocateThreeRegistersTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestCanAllocateThreeRegistersTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestCanAllocateThreeRegistersTest {
    pub unsafe fn test_body(&self) {
        // return p0 + p1;
        self.start_block(false);
        let a_reg = self.parameter(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let b_reg = self.parameter(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let c_reg = self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(a_reg, 1),
            InstructionSequenceTest::reg(b_reg, 0),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.return_(c_reg);
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanAllocateThreeRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 108)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 108), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 108), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestCanAllocateThreeRegistersTest>(TestFactoryImpl::<RegisterAllocatorTestCanAllocateThreeRegistersTest>::new_register_allocator_test_can_allocate_three_registers_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestCanAllocateThreeRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_THREE_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestCanAllocateThreeRegistersTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest {
    pub unsafe fn test_body(&self) {
        if !matches!(FP_ALIASING, AliasingKind::Combine) {
            return;
        }
        // Four double registers give two Simd128 registers under combine aliasing;
        // the second Simd128 register aliases the two upper double registers.
        self.set_num_regs(4, 4);
        self.start_block(false);
        // Occupy the first Simd128 register for the whole block.
        let blocker = self.define(InstructionSequenceTest::fp_reg(0, InstructionSequenceTest::SIMD128));
        // The Simd128 value below has to share resources with the fixed double
        // definition that follows, since that double aliases the only remaining
        // Simd128 register.
        let simd = self.emit_oi_test_operand(
            InstructionSequenceTest::fp_reg(InstructionSequenceTest::NO_VALUE, InstructionSequenceTest::SIMD128),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_oi_test_operand(
            InstructionSequenceTest::fp_reg(2, InstructionSequenceTest::FLOAT64),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let use_ = self.emit_i_test_operand(
            InstructionSequenceTest::reg(simd, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_i_test_operand(
            InstructionSequenceTest::reg(blocker, 0),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
        let d2 = AllocatedOperand::new(LocationKind::REGISTER, InstructionSequenceTest::FLOAT64, 2);
        expect_true!(
            use_.input_at_mut(0).is_any_location_operand(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"use->InputAt(0)->IsAnyLocationOperand()",
            141
        );
        expect_false_2!(
            use_.input_at_mut(0).interferes_with(d2.base.base.p()),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"use->InputAt(0)->InterferesWith(d2)",
            142
        );
    }
}

pub static REGISTER_ALLOCATOR_TEST_COMBINE_FP_ALIASING_SIMD128_INACTIVE_DOUBLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_combine_fp_aliasing_simd128_inactive_double_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_COMBINE_FP_ALIASING_SIMD128_INACTIVE_DOUBLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CombineFPAliasingSimd128InactiveDouble".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 120)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 120), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 120), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest>(TestFactoryImpl::<RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest>::new_register_allocator_test_combine_fp_aliasing_simd128_inactive_double_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_COMBINE_FP_ALIASING_SIMD128_INACTIVE_DOUBLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestCombineFPAliasingSimd128InactiveDoubleTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestCanAllocateFPRegistersTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestCanAllocateFPRegistersTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestCanAllocateFPRegistersTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let mut inputs: [TestOperand; 6] = [
            InstructionSequenceTest::reg(
                self.fp_parameter(InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                self.fp_parameter(InstructionSequenceTest::FLOAT64),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                self.fp_parameter(InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                self.fp_parameter(InstructionSequenceTest::FLOAT32),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                self.fp_parameter(InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::NO_VALUE,
            ),
            InstructionSequenceTest::reg(
                self.fp_parameter(InstructionSequenceTest::SIMD128),
                InstructionSequenceTest::NO_VALUE,
            ),
        ];
        let out1 = self.emit_oi(
            InstructionSequenceTest::fp_reg(1, InstructionSequenceTest::FLOAT64),
            arraysize!(inputs),
            inputs.p().cast(),
        );
        self.return_(out1);
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_FP_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_can_allocate_fp_registers_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_FP_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"CanAllocateFPRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 145)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 145), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 145), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestCanAllocateFPRegistersTest>(TestFactoryImpl::<RegisterAllocatorTestCanAllocateFPRegistersTest>::new_register_allocator_test_can_allocate_fp_registers_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestCanAllocateFPRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_CAN_ALLOCATE_FP_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestCanAllocateFPRegistersTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleLoopTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSimpleLoopTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSimpleLoopTest {
    pub unsafe fn test_body(&self) {
        // i = K;
        // while(true) { i++ }
        self.start_block(false);
        let i_reg = self.define_constant(0);
        // Add a branch around the loop to ensure the end-block
        // is connected.
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(self.define_constant(0), InstructionSequenceTest::NO_VALUE),
            3,
            1,
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_loop(1);
        self.start_block(false);
        let phi = self.phi(i_reg, 2);
        let ipp = self.emit_oi_test_operand(
            InstructionSequenceTest::same(),
            InstructionSequenceTest::reg(VReg::from_phi_instruction(phi), InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::use_(self.define_constant(0)),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.set_input(phi, 1, ipp);
        self.end_block(InstructionSequenceTest::jump(
            0,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.end_loop();
        self.start_block(false);
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_loop_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleLoop".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 158)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 158), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 158), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSimpleLoopTest>(TestFactoryImpl::<RegisterAllocatorTestSimpleLoopTest>::new_register_allocator_test_simple_loop_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestSimpleLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SIMPLE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSimpleLoopTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleBranchTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSimpleBranchTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSimpleBranchTest {
    pub unsafe fn test_body(&self) {
        // return i ? K1 : K2
        self.start_block(false);
        let i = self.define_constant(0);
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(i, InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        self.return_(self.define_constant(0));
        self.end_block(InstructionSequenceTest::last());
        self.start_block(false);
        self.return_(self.define_constant(0));
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_BRANCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_branch_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_BRANCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleBranch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 188)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 188), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 188), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSimpleBranchTest>(TestFactoryImpl::<RegisterAllocatorTestSimpleBranchTest>::new_register_allocator_test_simple_branch_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestSimpleBranchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SIMPLE_BRANCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSimpleBranchTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleDiamondTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSimpleDiamondTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSimpleDiamondTest {
    pub unsafe fn test_body(&self) {
        // return p0 ? p0 : p0
        self.start_block(false);
        let param = self.parameter(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(param, InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        self.return_(param);
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_diamond_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleDiamond".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 205)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 205), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 205), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSimpleDiamondTest>(TestFactoryImpl::<RegisterAllocatorTestSimpleDiamondTest>::new_register_allocator_test_simple_diamond_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestSimpleDiamondTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSimpleDiamondTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSimpleDiamondPhiTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSimpleDiamondPhiTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSimpleDiamondPhiTest {
    pub unsafe fn test_body(&self) {
        // return i ? K1 : K2
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(self.define_constant(0), InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        let t_val = self.define_constant(0);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        let f_val = self.define_constant(0);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        self.return_test_operand(InstructionSequenceTest::reg(
            VReg::from_phi_instruction(self.phi_v_reg(t_val, f_val, VReg::new(), VReg::new())),
            InstructionSequenceTest::NO_VALUE,
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_PHI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_simple_diamond_phi_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_PHI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleDiamondPhi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 224)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 224), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 224), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSimpleDiamondPhiTest>(TestFactoryImpl::<RegisterAllocatorTestSimpleDiamondPhiTest>::new_register_allocator_test_simple_diamond_phi_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestSimpleDiamondPhiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SIMPLE_DIAMOND_PHI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSimpleDiamondPhiTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondManyPhisTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestDiamondManyPhisTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestDiamondManyPhisTest {
    pub unsafe fn test_body(&self) {
        let phis = NUM_REGISTERS as i32 * 2;
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(self.define_constant(0), InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        rt::local!(t_vals, [VReg; 32]);
        rt::construct_array(t_vals.cast::<VReg>(), rt::len(t_vals), |e_1| *e_1.m() = VReg::new());
        for i in 0..phis {
            *t_vals.cast::<VReg>().offset(i as isize).m() = self.define_constant(0);
        }
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        rt::local!(f_vals, [VReg; 32]);
        rt::construct_array(f_vals.cast::<VReg>(), rt::len(f_vals), |e_2| *e_2.m() = VReg::new());
        for i in 0..phis {
            *f_vals.cast::<VReg>().offset(i as isize).m() = self.define_constant(0);
        }
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        rt::local!(merged, [TestOperand; 32]);
        rt::construct_array(merged.cast::<TestOperand>(), rt::len(merged), |e_3| *e_3.m() = TestOperand::new());
        for i in 0..phis {
            *merged.cast::<TestOperand>().offset(i as isize).m() =
                InstructionSequenceTest::use_(VReg::from_phi_instruction(self.phi_v_reg(
                    *t_vals.cast::<VReg>().offset(i as isize),
                    *f_vals.cast::<VReg>().offset(i as isize),
                    VReg::new(),
                    VReg::new(),
                )));
        }
        self.return_(self.emit_call(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            phis as usize,
            merged.cast(),
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_MANY_PHIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_diamond_many_phis_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DIAMOND_MANY_PHIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondManyPhis".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 244)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 244), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 244), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestDiamondManyPhisTest>(TestFactoryImpl::<RegisterAllocatorTestDiamondManyPhisTest>::new_register_allocator_test_diamond_many_phis_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestDiamondManyPhisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_DIAMOND_MANY_PHIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestDiamondManyPhisTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest {
    pub unsafe fn test_body(&self) {
        let phis = NUM_REGISTERS as i32 * 2;
        // First diamond.
        self.start_block(false);
        rt::local!(vals, [VReg; 32]);
        rt::construct_array(vals.cast::<VReg>(), rt::len(vals), |e_1| *e_1.m() = VReg::new());
        for i in 0..phis {
            *vals.cast::<VReg>().offset(i as isize).m() =
                self.parameter(InstructionSequenceTest::slot_i32(-1 - i, InstructionSequenceTest::NO_REP));
        }
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(self.define_constant(0), InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        // Second diamond.
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(self.define_constant(0), InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        rt::local!(merged, [TestOperand; 32]);
        rt::construct_array(merged.cast::<TestOperand>(), rt::len(merged), |e_2| *e_2.m() = TestOperand::new());
        for i in 0..phis {
            *merged.cast::<TestOperand>().offset(i as isize).m() =
                InstructionSequenceTest::use_(VReg::from_phi_instruction(self.phi_v_reg(
                    *vals.cast::<VReg>().offset(i as isize),
                    *vals.cast::<VReg>().offset(i as isize),
                    VReg::new(),
                    VReg::new(),
                )));
        }
        self.return_(self.emit_call(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            phis as usize,
            merged.cast(),
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_DOUBLE_DIAMOND_MANY_REDUNDANT_PHIS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_double_diamond_many_redundant_phis_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DOUBLE_DIAMOND_MANY_REDUNDANT_PHIS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DoubleDiamondManyRedundantPhis".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 275)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 275), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 275), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestDoubleDiamondManyRedundantPhisTest>(TestFactoryImpl::<RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest>::new_register_allocator_test_double_diamond_many_redundant_phis_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestDoubleDiamondManyRedundantPhisTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_DOUBLE_DIAMOND_MANY_REDUNDANT_PHIS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestDoubleDiamondManyRedundantPhisTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest {
    pub unsafe fn test_body(&self) {
        let num_regs: usize = 3;
        // Override number of registers.
        self.set_num_regs(num_regs as i32, num_regs as i32);
        self.start_block(false);
        let constant = self.define_constant(0);
        let mut parameters = rt::room!([VReg; 4]);
        rt::construct_array(parameters.p().cast::<VReg>(), rt::len(parameters.p()), |e_1| *e_1.m() = VReg::new());
        let mut i: usize = 0;
        while i < arraysize!(parameters) {
            *parameters.p().cast::<VReg>().add(i).m() = self.define_constant(0);
            i += 1;
        }
        self.end_block(InstructionSequenceTest::fall_through());
        let mut phis = rt::room!([Ptr<PhiInstruction>; 4]);
        self.start_loop(2);
        // Loop header.
        self.start_block(false);
        let mut i: usize = 0;
        while i < arraysize!(parameters) {
            *phis.p().cast::<Ptr<PhiInstruction>>().add(i).m() = self.phi(*parameters.p().cast::<VReg>().add(i), 2);
            i += 1;
        }
        // Perform some computations.
        // something like phi[i] += const
        let mut i: usize = 0;
        while i < arraysize!(parameters) {
            let result = self.emit_oi_test_operand(
                InstructionSequenceTest::same(),
                InstructionSequenceTest::reg(
                    VReg::from_phi_instruction(*phis.p().cast::<Ptr<PhiInstruction>>().add(i)),
                    InstructionSequenceTest::NO_VALUE,
                ),
                InstructionSequenceTest::use_(constant),
                TestOperand::new(),
                TestOperand::new(),
            );
            self.set_input(*phis.p().cast::<Ptr<PhiInstruction>>().add(i), 1, result);
            i += 1;
        }
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(self.define_constant(0), InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        // Jump back to loop header.
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            -1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.end_loop();
        self.start_block(false);
        self.return_(self.define_constant(0));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_PHIS_NEED_TOO_MANY_REGISTERS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_phis_need_too_many_registers_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_PHIS_NEED_TOO_MANY_REGISTERS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegressionPhisNeedTooManyRegisters".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 313)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 313), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 313), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest>(TestFactoryImpl::<RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest>::new_register_allocator_test_regression_phis_need_too_many_registers_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_REGRESSION_PHIS_NEED_TOO_MANY_REGISTERS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestRegressionPhisNeedTooManyRegistersTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSpillPhiTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSpillPhiTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSpillPhiTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        let left = self.define(InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP));
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        let right = self.define(InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP));
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false);
        let phi = self.phi_v_reg(left, right, VReg::new(), VReg::new());
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.return_test_operand(InstructionSequenceTest::reg(
            VReg::from_phi_instruction(phi),
            InstructionSequenceTest::NO_VALUE,
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_SPILL_PHI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_spill_phi_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SPILL_PHI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SpillPhi".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    361,
                ))
                .0,
            ),
            get_type_id_register_allocator_test(),
            SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(),
                361,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(),
                361,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSpillPhiTest>(
                    TestFactoryImpl::<RegisterAllocatorTestSpillPhiTest>::new_register_allocator_test_spill_phi_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl RegisterAllocatorTestSpillPhiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SPILL_PHI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSpillPhiTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestMoveLotsOfConstantsTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestMoveLotsOfConstantsTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestMoveLotsOfConstantsTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        rt::local!(constants, [VReg; 16]);
        rt::construct_array(constants.cast::<VReg>(), rt::len(constants), |e_1| *e_1.m() = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(constants) {
            *constants.cast::<VReg>().add(i).m() = self.define_constant(0);
            i += 1;
        }
        rt::local!(call_ops, [TestOperand; 32]);
        rt::construct_array(call_ops.cast::<TestOperand>(), rt::len(call_ops), |e_2| *e_2.m() = TestOperand::new());
        for i in 0..NUM_REGISTERS as i32 {
            *call_ops.cast::<TestOperand>().offset(i as isize).m() =
                InstructionSequenceTest::reg(*constants.cast::<VReg>().offset(i as isize), i);
        }
        for i in 0..NUM_REGISTERS as i32 {
            *call_ops.cast::<TestOperand>().offset((i + NUM_REGISTERS as i32) as isize).m() =
                InstructionSequenceTest::slot(*constants.cast::<VReg>().offset(i as isize), i);
        }
        self.emit_call(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            rt::len(call_ops),
            call_ops.cast(),
        );
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_MOVE_LOTS_OF_CONSTANTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_move_lots_of_constants_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_MOVE_LOTS_OF_CONSTANTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveLotsOfConstants".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 382)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 382), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 382), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestMoveLotsOfConstantsTest>(TestFactoryImpl::<RegisterAllocatorTestMoveLotsOfConstantsTest>::new_register_allocator_test_move_lots_of_constants_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestMoveLotsOfConstantsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_MOVE_LOTS_OF_CONSTANTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestMoveLotsOfConstantsTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSplitBeforeInstructionTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSplitBeforeInstructionTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSplitBeforeInstructionTest {
    pub unsafe fn test_body(&self) {
        let num_regs: i32 = 6;
        self.set_num_regs(num_regs, num_regs);
        self.start_block(false);
        // Stack parameters/spilled values.
        let p_0 = self.define(InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP));
        let p_1 = self.define(InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP));
        // Fill registers.
        rt::local!(values, [VReg; 6]);
        rt::construct_array(values.cast::<VReg>(), rt::len(values), |e_1| *e_1.m() = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(values) {
            *values.cast::<VReg>().add(i).m() =
                self.define(InstructionSequenceTest::reg_i32(i as i32, InstructionSequenceTest::NO_REP));
            i += 1;
        }
        // values[0] will be split in the second half of this instruction.
        // Models Intel mod instructions.
        self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(p_0, 1),
            InstructionSequenceTest::unique_reg(p_1),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_i_test_operand(
            InstructionSequenceTest::reg(values[0], 0),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_split_before_instruction_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitBeforeInstruction".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 401)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 401), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 401), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSplitBeforeInstructionTest>(TestFactoryImpl::<RegisterAllocatorTestSplitBeforeInstructionTest>::new_register_allocator_test_split_before_instruction_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestSplitBeforeInstructionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSplitBeforeInstructionTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSplitBeforeInstruction2Test {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSplitBeforeInstruction2Test, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSplitBeforeInstruction2Test {
    pub unsafe fn test_body(&self) {
        let num_regs: i32 = 6;
        self.set_num_regs(num_regs, num_regs);
        self.start_block(false);
        // Stack parameters/spilled values.
        let p_0 = self.define(InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP));
        let p_1 = self.define(InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP));
        // Fill registers.
        rt::local!(values, [VReg; 6]);
        rt::construct_array(values.cast::<VReg>(), rt::len(values), |e_1| *e_1.m() = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(values) {
            *values.cast::<VReg>().add(i).m() =
                self.define(InstructionSequenceTest::reg_i32(i as i32, InstructionSequenceTest::NO_REP));
            i += 1;
        }
        // values[0] and [1] will be split in the second half of this instruction.
        self.emit_ooi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(p_0, 0),
            InstructionSequenceTest::reg(p_1, 1),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_i_test_operand(
            InstructionSequenceTest::reg(values[0], InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::reg(values[1], InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION2_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_split_before_instruction2_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION2_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SplitBeforeInstruction2".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 426)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 426), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 426), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSplitBeforeInstruction2Test>(TestFactoryImpl::<RegisterAllocatorTestSplitBeforeInstruction2Test>::new_register_allocator_test_split_before_instruction2_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestSplitBeforeInstruction2Test {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SPLIT_BEFORE_INSTRUCTION2_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSplitBeforeInstruction2TestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestNestedDiamondPhiMergeTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestNestedDiamondPhiMergeTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestNestedDiamondPhiMergeTest {
    pub unsafe fn test_body(&self) {
        // Outer diamond.
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 5));
        // Diamond 1
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        let ll = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        let lr = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false);
        let l_phi = self.phi_v_reg(ll, lr, VReg::new(), VReg::new());
        self.end_block(InstructionSequenceTest::jump(
            5,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        // Diamond 2
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        let rl = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        let rr = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false);
        let r_phi = self.phi_v_reg(rl, rr, VReg::new(), VReg::new());
        self.end_block(InstructionSequenceTest::fall_through());
        // Outer diamond merge.
        self.start_block(false);
        let phi = self.phi_v_reg(
            VReg::from_phi_instruction(l_phi),
            VReg::from_phi_instruction(r_phi),
            VReg::new(),
            VReg::new(),
        );
        self.return_test_operand(InstructionSequenceTest::reg(
            VReg::from_phi_instruction(phi),
            InstructionSequenceTest::NO_VALUE,
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_nested_diamond_phi_merge_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedDiamondPhiMerge".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 450)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 450), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 450), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeTest>(TestFactoryImpl::<RegisterAllocatorTestNestedDiamondPhiMergeTest>::new_register_allocator_test_nested_diamond_phi_merge_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestNestedDiamondPhiMergeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestNestedDiamondPhiMergeTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest {
    pub unsafe fn test_body(&self) {
        // Outer diamond.
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 5));
        // Diamond 1
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        let ll = self.define(InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP));
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        let lr = self.define(InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP));
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false);
        let l_phi = self.phi_v_reg(ll, lr, VReg::new(), VReg::new());
        self.end_block(InstructionSequenceTest::jump(
            5,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        // Diamond 2
        self.start_block(false);
        self.end_block(InstructionSequenceTest::branch(self.imm(0), 1, 2));
        self.start_block(false);
        let rl = self.define(InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP));
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        let rr = self.define(InstructionSequenceTest::reg_i32(3, InstructionSequenceTest::NO_REP));
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false);
        let r_phi = self.phi_v_reg(rl, rr, VReg::new(), VReg::new());
        self.end_block(InstructionSequenceTest::fall_through());
        // Outer diamond merge.
        self.start_block(false);
        let phi = self.phi_v_reg(
            VReg::from_phi_instruction(l_phi),
            VReg::from_phi_instruction(r_phi),
            VReg::new(),
            VReg::new(),
        );
        self.return_test_operand(InstructionSequenceTest::reg(
            VReg::from_phi_instruction(phi),
            InstructionSequenceTest::NO_VALUE,
        ));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_DIFFERENT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_nested_diamond_phi_merge_different_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_DIFFERENT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"NestedDiamondPhiMergeDifferent".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 496)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 496), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 496), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestNestedDiamondPhiMergeDifferentTest>(TestFactoryImpl::<RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest>::new_register_allocator_test_nested_diamond_phi_merge_different_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestNestedDiamondPhiMergeDifferentTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_NESTED_DIAMOND_PHI_MERGE_DIFFERENT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestNestedDiamondPhiMergeDifferentTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionSplitBeforeAndMoveTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestRegressionSplitBeforeAndMoveTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestRegressionSplitBeforeAndMoveTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        // Fill registers.
        rt::local!(values, [VReg; 16]);
        rt::construct_array(values.cast::<VReg>(), rt::len(values), |e_1| *e_1.m() = VReg::new());
        let mut i: usize = 0;
        while i < rt::len(values) {
            'next: {
                if i == 0 || i == 1 {
                    // Leave a hole for c_1 to take.
                    break 'next;
                }
                *values.cast::<VReg>().add(i).m() =
                    self.define(InstructionSequenceTest::reg_i32(i as i32, InstructionSequenceTest::NO_REP));
            }
            i += 1;
        }
        let c_0 = self.define_constant(0);
        let c_1 = self.define_constant(0);
        self.emit_oi_test_operand(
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
                self.emit_i_test_operand(
                    InstructionSequenceTest::reg(*values.cast::<VReg>().add(i), i as i32),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            i += 1;
        }
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_SPLIT_BEFORE_AND_MOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_split_before_and_move_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_SPLIT_BEFORE_AND_MOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegressionSplitBeforeAndMove".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 542)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 542), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 542), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestRegressionSplitBeforeAndMoveTest>(TestFactoryImpl::<RegisterAllocatorTestRegressionSplitBeforeAndMoveTest>::new_register_allocator_test_regression_split_before_and_move_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestRegressionSplitBeforeAndMoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_REGRESSION_SPLIT_BEFORE_AND_MOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestRegressionSplitBeforeAndMoveTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionSpillTwiceTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestRegressionSpillTwiceTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestRegressionSpillTwiceTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let p_0 = self.parameter(InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP));
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::unique(p_0),
            InstructionSequenceTest::reg(p_0, 1),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_SPILL_TWICE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_spill_twice_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_SPILL_TWICE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegressionSpillTwice".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 568)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 568), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 568), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestRegressionSpillTwiceTest>(TestFactoryImpl::<RegisterAllocatorTestRegressionSpillTwiceTest>::new_register_allocator_test_regression_spill_twice_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestRegressionSpillTwiceTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_REGRESSION_SPILL_TWICE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestRegressionSpillTwiceTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        // Fill registers.
        rt::local!(values, [VReg; 16]);
        rt::construct_array(values.cast::<VReg>(), rt::len(values), |e_1| *e_1.m() = VReg::new());
        let mut i: usize = rt::len(values);
        while i > 0 {
            *values.cast::<VReg>().add(i - 1).m() =
                self.define(InstructionSequenceTest::reg_i32((i - 1) as i32, InstructionSequenceTest::NO_REP));
            i -= 1;
        }
        let c = self.define_constant(0);
        let to_spill = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_loop(1);
        self.start_block(false);
        // Create a use for c in second half of prev block's last gap
        self.phi_v_reg(c, VReg::new(), VReg::new(), VReg::new());
        let mut i: usize = rt::len(values);
        while i > 0 {
            self.phi_v_reg(*values.cast::<VReg>().add(i - 1), VReg::new(), VReg::new(), VReg::new());
            i -= 1;
        }
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.end_loop();
        self.start_block(false);
        // Force c to split within to_spill's definition.
        self.emit_i_test_operand(
            InstructionSequenceTest::reg(c, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_i_test_operand(
            InstructionSequenceTest::reg(to_spill, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_REGRESSION_LOAD_CONSTANT_BEFORE_SPILL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_regression_load_constant_before_spill_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_REGRESSION_LOAD_CONSTANT_BEFORE_SPILL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"RegressionLoadConstantBeforeSpill".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 577)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 577), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 577), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestRegressionLoadConstantBeforeSpillTest>(TestFactoryImpl::<RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest>::new_register_allocator_test_regression_load_constant_before_spill_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestRegressionLoadConstantBeforeSpillTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_REGRESSION_LOAD_CONSTANT_BEFORE_SPILL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestRegressionLoadConstantBeforeSpillTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondWithCallFirstBlockTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestDiamondWithCallFirstBlockTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestDiamondWithCallFirstBlockTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let x = self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false);
        self.return_test_operand(InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_FIRST_BLOCK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_diamond_with_call_first_block_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_FIRST_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondWithCallFirstBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 611)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 611), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 611), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestDiamondWithCallFirstBlockTest>(TestFactoryImpl::<RegisterAllocatorTestDiamondWithCallFirstBlockTest>::new_register_allocator_test_diamond_with_call_first_block_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestDiamondWithCallFirstBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_FIRST_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestDiamondWithCallFirstBlockTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestDiamondWithCallSecondBlockTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestDiamondWithCallSecondBlockTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestDiamondWithCallSecondBlockTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let x = self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false);
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false);
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false);
        self.return_test_operand(InstructionSequenceTest::reg(x, InstructionSequenceTest::NO_VALUE));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_SECOND_BLOCK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_diamond_with_call_second_block_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_SECOND_BLOCK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"DiamondWithCallSecondBlock".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 631)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 631), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 631), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestDiamondWithCallSecondBlockTest>(TestFactoryImpl::<RegisterAllocatorTestDiamondWithCallSecondBlockTest>::new_register_allocator_test_diamond_with_call_second_block_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestDiamondWithCallSecondBlockTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_DIAMOND_WITH_CALL_SECOND_BLOCK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestDiamondWithCallSecondBlockTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestSingleDeferredBlockSpillTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestSingleDeferredBlockSpillTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestSingleDeferredBlockSpillTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false); // B0
        let var = self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(var, InstructionSequenceTest::NO_VALUE),
            1,
            2,
        ));
        self.start_block(false); // B1
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(true); // B2
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(var, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false); // B3
        self.emit_nop();
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false); // B4
        self.return_test_operand(InstructionSequenceTest::reg(var, 0));
        self.end_block(InstructionSequenceTest::fall_through());
        self.allocate();
        let var_def_index: i32 = 1;
        let call_index: i32 = 3;
        // We should have no parallel moves at the "var_def_index" position.
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_parallel_move_count(var_def_index, GapPosition::START, self.sequence())),
            i32,
            i32,
            c"0",
            c"GetParallelMoveCount(var_def_index, Instruction::START, sequence())",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            678
        );
        // The spill should be performed at the position "call_index".
        expect_true_2!(
            is_parallel_move_present(
                call_index,
                GapPosition::START,
                self.sequence(),
                Ptr::to(&mut InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP)),
                Ptr::to(&mut InstructionSequenceTest::slot_i32(0, InstructionSequenceTest::NO_REP))
            ),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"IsParallelMovePresent(call_index, Instruction::START, sequence(), Reg(0), Slot(0))",
            682
        );
    }
}

pub static REGISTER_ALLOCATOR_TEST_SINGLE_DEFERRED_BLOCK_SPILL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_single_deferred_block_spill_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_SINGLE_DEFERRED_BLOCK_SPILL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"SingleDeferredBlockSpill".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 651)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 651), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 651), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestSingleDeferredBlockSpillTest>(TestFactoryImpl::<RegisterAllocatorTestSingleDeferredBlockSpillTest>::new_register_allocator_test_single_deferred_block_spill_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestSingleDeferredBlockSpillTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_SINGLE_DEFERRED_BLOCK_SPILL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestSingleDeferredBlockSpillTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false); // B0
        let var1 = self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(0, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let var2 = self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let var3 = self.emit_oi_test_operand(
            InstructionSequenceTest::reg_i32(2, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::branch(InstructionSequenceTest::reg(var1, 0), 1, 2));
        self.start_block(true); // B1
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(var1, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::jump(
            5,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false); // B2
        self.emit_nop();
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false); // B3
        self.emit_nop();
        self.end_block(InstructionSequenceTest::branch(InstructionSequenceTest::reg(var2, 0), 1, 2));
        self.start_block(true); // B4
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(var2, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.end_block(InstructionSequenceTest::jump(
            2,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        ));
        self.start_block(false); // B5
        self.emit_nop();
        self.end_block(InstructionSequenceTest::fall_through());
        self.start_block(false); // B6
        self.return_test_operand(InstructionSequenceTest::reg(var3, 2));
        self.end_block(InstructionSequenceTest::fall_through());
        let def_of_v2: i32 = 2;
        let call_in_b1: i32 = 4;
        let call_in_b4: i32 = 10;
        let end_of_b1: i32 = 5;
        let end_of_b4: i32 = 11;
        let start_of_b6: i32 = 14;
        self.allocate();
        let var3_reg: i32 = 2;
        let var3_slot: i32 = 2;
        expect_false!(
            is_parallel_move_present(
                def_of_v2,
                GapPosition::START,
                self.sequence(),
                Ptr::to(&mut InstructionSequenceTest::reg_i32(var3_reg, InstructionSequenceTest::NO_REP)),
                Ptr::to(&mut InstructionSequenceTest::slot_i32(
                    InstructionSequenceTest::NO_VALUE,
                    InstructionSequenceTest::NO_REP
                ))
            ),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"IsParallelMovePresent(def_of_v2, Instruction::START, sequence(), Reg(var3_reg), Slot())",
            729
        );
        expect_true!(
            is_parallel_move_present(
                call_in_b1,
                GapPosition::START,
                self.sequence(),
                Ptr::to(&mut InstructionSequenceTest::reg_i32(var3_reg, InstructionSequenceTest::NO_REP)),
                Ptr::to(&mut InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP))
            ),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"IsParallelMovePresent(call_in_b1, Instruction::START, sequence(), Reg(var3_reg), Slot(var3_slot))",
            731
        );
        expect_true!(
            is_parallel_move_present(
                end_of_b1,
                GapPosition::START,
                self.sequence(),
                Ptr::to(&mut InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP)),
                Ptr::to(&mut InstructionSequenceTest::reg_i32(
                    InstructionSequenceTest::NO_VALUE,
                    InstructionSequenceTest::NO_REP
                ))
            ),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"IsParallelMovePresent(end_of_b1, Instruction::START, sequence(), Slot(var3_slot), Reg())",
            733
        );
        expect_true!(
            is_parallel_move_present(
                call_in_b4,
                GapPosition::START,
                self.sequence(),
                Ptr::to(&mut InstructionSequenceTest::reg_i32(var3_reg, InstructionSequenceTest::NO_REP)),
                Ptr::to(&mut InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP))
            ),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"IsParallelMovePresent(call_in_b4, Instruction::START, sequence(), Reg(var3_reg), Slot(var3_slot))",
            736
        );
        expect_true!(
            is_parallel_move_present(
                end_of_b4,
                GapPosition::START,
                self.sequence(),
                Ptr::to(&mut InstructionSequenceTest::slot_i32(var3_slot, InstructionSequenceTest::NO_REP)),
                Ptr::to(&mut InstructionSequenceTest::reg_i32(
                    InstructionSequenceTest::NO_VALUE,
                    InstructionSequenceTest::NO_REP
                ))
            ),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"IsParallelMovePresent(end_of_b4, Instruction::START, sequence(), Slot(var3_slot), Reg())",
            738
        );
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut get_parallel_move_count(start_of_b6, GapPosition::START, self.sequence())),
            i32,
            i32,
            c"0",
            c"GetParallelMoveCount(start_of_b6, Instruction::START, sequence())",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            741
        );
    }
}

pub static REGISTER_ALLOCATOR_TEST_VALID_MULTIPLE_DEFERRED_BLOCK_SPILLS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_valid_multiple_deferred_block_spills_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_VALID_MULTIPLE_DEFERRED_BLOCK_SPILLS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"ValidMultipleDeferredBlockSpills".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 685)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 685), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 685), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestValidMultipleDeferredBlockSpillsTest>(TestFactoryImpl::<RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest>::new_register_allocator_test_valid_multiple_deferred_block_spills_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestValidMultipleDeferredBlockSpillsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_VALID_MULTIPLE_DEFERRED_BLOCK_SPILLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestValidMultipleDeferredBlockSpillsTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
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
    pub base_with_param_interface: WithParamInterface<TupleParameterType>,
}

rt::derives!(SlotConstraintTest, base_register_allocator_test: RegisterAllocatorTest);

impl SlotConstraintTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *rt::base_after!(self.p(), RegisterAllocatorTest, WithParamInterface<TupleParameterType>).m() =
            WithParamInterface::<TupleParameterType>::new();
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SLOT_CONSTRAINT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr = Ptr::new(rt::table!(SLOT_CONSTRAINT_TEST_VTABLE, 1));
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::base_after!(self.p(), RegisterAllocatorTest, WithParamInterface<TupleParameterType>).destroy();
        RegisterAllocatorTest::destroy(self);
    }

    pub const MAX_VARIANT: i32 = 5;

    #[inline]
    pub unsafe fn parameter_type(&self) -> ParameterType {
        *get_copy_i32_parameter_type_0(WithParamInterface::<TupleParameterType>::get_param())
    }

    #[inline]
    pub unsafe fn variant(&self) -> i32 {
        *get_copy_i32_parameter_type_1(WithParamInterface::<TupleParameterType>::get_param())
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
    rt::VTable<WithParamInterfaceVtable<TupleParameterType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SlotConstraintTestVtable {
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
            does_register_allocation: |p0| unsafe {
                Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SlotConstraintTest, base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleParameterType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SlotConstraintTest, base_with_param_interface))
                    .cast::<SlotConstraintTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SlotConstraintTest, base_with_param_interface))
                    .cast::<SlotConstraintTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SlotConstraintTest, base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTestSlotConstraintTest {
    pub base: SlotConstraintTest,
}

rt::derives!(SlotConstraintTestSlotConstraintTest, base: SlotConstraintTest);

impl SlotConstraintTestSlotConstraintTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let p_0: VReg = match self.parameter_type() {
            ParameterType::FixedSlot => {
                self.parameter(InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP))
            }
            ParameterType::Slot => {
                self.parameter(InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP))
            }
            ParameterType::Register => self.parameter(InstructionSequenceTest::reg_i32(
                InstructionSequenceTest::NO_VALUE,
                InstructionSequenceTest::NO_REP,
            )),
            ParameterType::FixedRegister => {
                self.parameter(InstructionSequenceTest::reg_i32(1, InstructionSequenceTest::NO_REP))
            }
        };
        match self.variant() {
            0 => {
                self.emit_i_test_operand(
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    InstructionSequenceTest::reg(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            1 => {
                self.emit_i_test_operand(
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            2 => {
                self.emit_i_test_operand(
                    InstructionSequenceTest::reg(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
                self.emit_i_test_operand(
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            3 => {
                self.emit_i_test_operand(
                    InstructionSequenceTest::slot(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
                self.emit_i_test_operand(
                    InstructionSequenceTest::reg(p_0, InstructionSequenceTest::NO_VALUE),
                    TestOperand::new(),
                    TestOperand::new(),
                    TestOperand::new(),
                );
            }
            4 => {
                self.emit_i_test_operand(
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
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static GTEST_REGISTERING_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_registering_dummy() {
    *GTEST_REGISTERING_DUMMY.p().m() = SlotConstraintTestSlotConstraintTest::add_to_registry();
}

impl SlotConstraintTestSlotConstraintTest {
    #[inline]
    pub unsafe fn destroy(&self) { SlotConstraintTest::destroy(self); }

    #[inline]
    pub unsafe fn add_to_registry() -> i32 {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_slot_constraint_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"SlotConstraintTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        770,
                    ))
                    .0,
                ),
            )
            .add_test_pattern(
                c"SlotConstraintTest".p(),
                c"SlotConstraint".p(),
                rt::new_at(
                    rt::operator_new(size_of::<TestMetaFactory<Self, TupleParameterType>>())
                        .cast::<TestMetaFactory<Self, TupleParameterType>>(),
                    TestMetaFactory::<Self, TupleParameterType>::new(),
                )
                .cast(),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        770,
                    ))
                    .0,
                ),
            );
        0
    }

    #[inline]
    pub unsafe fn construct(&self) {
        SlotConstraintTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE));
        self.m().base_with_param_interface.vptr =
            Ptr::new(rt::table!(SLOT_CONSTRAINT_TEST_SLOT_CONSTRAINT_TEST_VTABLE, 1));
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
    rt::VTable<WithParamInterfaceVtable<TupleParameterType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SlotConstraintTestSlotConstraintTestVtable {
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
            does_register_allocation: |p0| unsafe {
                Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface) as isize),
        type_info: ptr::null(),
        slots: WithParamInterfaceVtable::<TupleParameterType> {
            destroy: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface))
                    .cast::<SlotConstraintTestSlotConstraintTest>()
                    .destroy()
            },
            delete: |p0| unsafe {
                Ptr::new(p0 as *mut u8)
                    .sub(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface))
                    .cast::<SlotConstraintTestSlotConstraintTest>()
                    .destroy();
                rt::operator_delete(
                    Ptr::new(p0 as *mut u8)
                        .sub(offset_of!(SlotConstraintTestSlotConstraintTest, base.base_with_param_interface))
                        .cast::<rt::c_void>(),
                );
            },
            _of: PhantomData,
        },
    },
));

pub unsafe fn gtest_register_allocator_test_slot_constraint_test_eval_generate_name_plain(
    p0: *mut string,
    p1: *const TestParamInfo<TupleParameterType>,
) {
    gtest_register_allocator_test_slot_constraint_test_eval_generate_name_(Ptr::new(p0), Ptr::new(p1))
}

pub unsafe fn gtest_register_allocator_test_slot_constraint_test_eval_generate_name_(
    ret: Ptr<string>,
    info: Ptr<TestParamInfo<TupleParameterType>>,
) {
    if always_false() {
        let mut t = rt::room!(TupleCartesianProductHolder<CartesianProductHolderParameterType>);
        {
            rt::temp!(t_2, ParamGenerator<ParameterType>);
            values_in::<ParameterType, 4>(t_2.p(), PARAMETER_TYPES.p());
            let a = t_2.live();
            rt::temp!(t_3, ParamGenerator<i32>);
            range(t_3.p(), 0, SlotConstraintTest::MAX_VARIANT);
            rt::temp!(t_4, CartesianProductHolderParameterType);
            combine::<
                ParamGenerator<i32>,
                TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>,
                _,
            >(t_4.p(), a, t_3.live());
            make_tuple(t.p(), t_4.live());
        }
        let _t = rt::guard(t.p());
    }
    default_param_name_2(ret, *info);
}

pub unsafe fn gtest_register_allocator_test_slot_constraint_test_eval_generator_plain(
    p0: *mut ParamGenerator<TupleParameterType>,
) {
    gtest_register_allocator_test_slot_constraint_test_eval_generator_(Ptr::new(p0))
}

pub unsafe fn gtest_register_allocator_test_slot_constraint_test_eval_generator_(
    ret: Ptr<ParamGenerator<TupleParameterType>>,
) {
    rt::temp!(t, ParamGenerator<ParameterType>);
    values_in::<ParameterType, 4>(t.p(), PARAMETER_TYPES.p());
    let a = t.live();
    rt::temp!(t_2, ParamGenerator<i32>);
    range(t_2.p(), 0, SlotConstraintTest::MAX_VARIANT);
    rt::temp!(t_3, CartesianProductHolderParameterType);
    combine::<
        ParamGenerator<i32>,
        TupleParamGeneratorParamGenerator<ParamGenerator<ParameterType>, ParamGenerator<i32>>,
        _,
    >(t_3.p(), a, t_2.live());
    t_3.live().to_param_generator_2(ret);
}

pub static GTEST_REGISTER_ALLOCATOR_TEST_SLOT_CONSTRAINT_TEST_DUMMY: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_register_allocator_test_slot_constraint_test_dummy() {
    *GTEST_REGISTER_ALLOCATOR_TEST_SLOT_CONSTRAINT_TEST_DUMMY.p().m() = {
        UnitTest::get_instance()
            .parameterized_test_registry()
            .get_test_suite_pattern_holder_slot_constraint_test(
                Ptr::to(&mut rt::scoped(string::with_value(c"SlotConstraintTest".p(), rt::zeroed!(allocator<i8>))).0),
                Ptr::to(
                    &mut rt::scoped(CodeLocation::new(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        816,
                    ))
                    .0,
                ),
            )
            .add_test_suite_instantiation(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                Some(gtest_register_allocator_test_slot_constraint_test_eval_generator_plain),
                Some(gtest_register_allocator_test_slot_constraint_test_eval_generate_name_plain),
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(),
                816,
            )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest {
    pub unsafe fn test_body(&self) {
        self.set_num_regs(3, 1);
        // B0 (non-deferred): branch selector `c`, value `d` used at the deferred
        // jump, and phi inputs `w0..w2` creating register pressure.
        self.start_block(false);
        let c = self.parameter(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let d = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let w0 = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let w1 = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let w2 = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::branch(
            InstructionSequenceTest::reg(c, InstructionSequenceTest::NO_VALUE),
            1,
            2,
        )); // succs: B1 (deferred), B2
        // B1 (deferred): a call clobbers all registers, defs re-occupy all
        // registers, ending with a jump that uses `d` in a register. The next block
        // in RPO order (B2) is not deferred.
        self.start_block(true);
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        let z0 = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let z1 = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        let z2 = self.define(InstructionSequenceTest::reg_i32(
            InstructionSequenceTest::NO_VALUE,
            InstructionSequenceTest::NO_REP,
        ));
        self.end_block(InstructionSequenceTest::jump(
            2,
            InstructionSequenceTest::reg(d, InstructionSequenceTest::NO_VALUE),
        )); // succ: B3
        // B2 (non-deferred; predecessor B0).
        self.start_block(false);
        self.emit_nop();
        self.end_block(InstructionSequenceTest::jump(
            1,
            TestOperand::with_type_and_value(TestOperandType::Immediate, 0, InstructionSequenceTest::NO_REP),
        )); // succ: B3
        // B3: merge with phis keeping `z0..z2` live out of B1, and a late use of `d`
        // so that its split child survives past the B2 block boundary.
        self.start_block(false);
        let p0 = VReg::from_phi_instruction(self.phi_v_reg(z0, w0, VReg::new(), VReg::new()));
        let p1 = VReg::from_phi_instruction(self.phi_v_reg(z1, w1, VReg::new(), VReg::new()));
        let p2 = VReg::from_phi_instruction(self.phi_v_reg(z2, w2, VReg::new(), VReg::new()));
        self.emit_i_test_operand(
            InstructionSequenceTest::use_(d),
            TestOperand::new(),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.emit_i_test_operand(
            InstructionSequenceTest::use_(p0),
            InstructionSequenceTest::use_(p1),
            InstructionSequenceTest::use_(p2),
            TestOperand::new(),
        );
        self.return_(p0);
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
    }
}

pub static REGISTER_ALLOCATOR_TEST_ALLOCATE_BLOCKED_REG_DEFERRED_CLAMP_BELOW_START_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_allocate_blocked_reg_deferred_clamp_below_start_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_ALLOCATE_BLOCKED_REG_DEFERRED_CLAMP_BELOW_START_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"AllocateBlockedRegDeferredClampBelowStart".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 818)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 818), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 818), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest>(TestFactoryImpl::<RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest>::new_register_allocator_test_allocate_blocked_reg_deferred_clamp_below_start_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_ALLOCATE_BLOCKED_REG_DEFERRED_CLAMP_BELOW_START_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestAllocateBlockedRegDeferredClampBelowStartTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTestTaggedConstantSlotReferenceMapTest {
    pub base: RegisterAllocatorTest,
}

rt::derives!(RegisterAllocatorTestTaggedConstantSlotReferenceMapTest, base: RegisterAllocatorTest);

impl RegisterAllocatorTestTaggedConstantSlotReferenceMapTest {
    pub unsafe fn test_body(&self) {
        self.start_block(false);
        let tagged_const = self.define_constant(0);
        self.sequence().mark_as_representation(MachineRepresentation::Tagged, tagged_const.value);
        let compressed_const = self.define_constant(0);
        self.sequence().mark_as_representation(MachineRepresentation::Compressed, compressed_const.value);
        let untagged_const = self.define_constant(0);
        // First call uses reference constants in registers before any slot
        // constraint; their constant spill slots are not yet initialized here.
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-1, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::reg(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        let call1_index = self.sequence().last_instruction_index();
        // Second call requires stack slots for all three constants, including
        // duplicate slot inputs for `tagged_const`.
        let mut call2_inputs: [TestOperand; 4] = [
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(compressed_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(untagged_const, InstructionSequenceTest::NO_VALUE),
        ];
        self.emit_call(
            InstructionSequenceTest::slot_i32(-2, InstructionSequenceTest::NO_REP),
            arraysize!(call2_inputs),
            call2_inputs.p().cast(),
        );
        let call2_index = self.sequence().last_instruction_index();
        // Third call uses reference constants in registers rather than slots.
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-3, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::reg(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::reg(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        let call3_index = self.sequence().last_instruction_index();
        // Fourth call again requires stack slots for both reference constants.
        self.emit_call_test_operand(
            InstructionSequenceTest::slot_i32(-4, InstructionSequenceTest::NO_REP),
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        let call4_index = self.sequence().last_instruction_index();
        // Non-call instruction requiring stack slots (e.g. eager deoptimize) has no
        // ReferenceMap; verify slots are assigned without null-dereferencing it.
        let non_call = self.emit_i_test_operand(
            InstructionSequenceTest::slot(tagged_const, InstructionSequenceTest::NO_VALUE),
            InstructionSequenceTest::slot(compressed_const, InstructionSequenceTest::NO_VALUE),
            TestOperand::new(),
            TestOperand::new(),
        );
        self.return_test_operand(InstructionSequenceTest::reg(tagged_const, InstructionSequenceTest::NO_VALUE));
        self.end_block(InstructionSequenceTest::last());
        self.allocate();
        let call1 = self.sequence().instruction_at(call1_index);
        let call2 = self.sequence().instruction_at(call2_index);
        let call3 = self.sequence().instruction_at(call3_index);
        let call4 = self.sequence().instruction_at(call4_index);
        assert_true!(
            call1.has_reference_map(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"call1->HasReferenceMap()",
            904
        );
        assert_true!(
            call2.has_reference_map(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"call2->HasReferenceMap()",
            905
        );
        assert_true!(
            call3.has_reference_map(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"call3->HasReferenceMap()",
            906
        );
        assert_true!(
            call4.has_reference_map(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"call4->HasReferenceMap()",
            907
        );
        assert_false!(
            non_call.has_reference_map(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"non_call->HasReferenceMap()",
            908
        );
        let tagged_slot = *call2.input_at(0);
        let compressed_slot = *call2.input_at(2);
        let untagged_slot = *call2.input_at(3);
        assert_true!(
            tagged_slot.is_stack_slot(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"tagged_slot.IsStackSlot()",
            913
        );
        assert_true!(
            compressed_slot.is_stack_slot(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"compressed_slot.IsStackSlot()",
            914
        );
        assert_true!(
            untagged_slot.is_stack_slot(),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"untagged_slot.IsStackSlot()",
            915
        );
        expect_true!(
            tagged_slot.equals(call2.input_at(1)),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"tagged_slot.Equals(*call2->InputAt(1))",
            916
        );
        expect_true!(
            tagged_slot.equals(call4.input_at(0)),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"tagged_slot.Equals(*call4->InputAt(0))",
            917
        );
        expect_true!(
            compressed_slot.equals(call4.input_at(1)),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"compressed_slot.Equals(*call4->InputAt(1))",
            918
        );
        expect_true!(
            tagged_slot.equals(non_call.input_at(0)),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"tagged_slot.Equals(*non_call->InputAt(0))",
            919
        );
        expect_true!(
            compressed_slot.equals(non_call.input_at(1)),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            c"compressed_slot.Equals(*non_call->InputAt(1))",
            920
        );
        let count_in_ref_map = |call: Ptr<Instruction>, op: Ptr<InstructionOperand>| -> isize {
            let refs = call.reference_map().reference_operands();
            count(refs.begin(), refs.end(), op)
        };
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_in_ref_map(call1, tagged_slot.p())),
            i32,
            isize,
            c"0",
            c"count_in_ref_map(call1, tagged_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            928
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_in_ref_map(call1, compressed_slot.p())),
            i32,
            isize,
            c"0",
            c"count_in_ref_map(call1, compressed_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            929
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_in_ref_map(call2, tagged_slot.p())),
            i32,
            isize,
            c"1",
            c"count_in_ref_map(call2, tagged_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            930
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_in_ref_map(call2, compressed_slot.p())),
            i32,
            isize,
            c"1",
            c"count_in_ref_map(call2, compressed_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            931
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_in_ref_map(call2, untagged_slot.p())),
            i32,
            isize,
            c"0",
            c"count_in_ref_map(call2, untagged_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            932
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_in_ref_map(call3, tagged_slot.p())),
            i32,
            isize,
            c"0",
            c"count_in_ref_map(call3, tagged_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            933
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut count_in_ref_map(call3, compressed_slot.p())),
            i32,
            isize,
            c"0",
            c"count_in_ref_map(call3, compressed_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            934
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_in_ref_map(call4, tagged_slot.p())),
            i32,
            isize,
            c"1",
            c"count_in_ref_map(call4, tagged_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            935
        );
        expect_eq_2!(
            Ptr::to(&mut 1),
            Ptr::to(&mut count_in_ref_map(call4, compressed_slot.p())),
            i32,
            isize,
            c"1",
            c"count_in_ref_map(call4, compressed_slot)",
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc",
            936
        );
    }
}

pub static REGISTER_ALLOCATOR_TEST_TAGGED_CONSTANT_SLOT_REFERENCE_MAP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_register_allocator_test_tagged_constant_slot_reference_map_test_test_info() {
    *REGISTER_ALLOCATOR_TEST_TAGGED_CONSTANT_SLOT_REFERENCE_MAP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"RegisterAllocatorTest".p(), rt::zeroed!(allocator<i8>))).0), c"TaggedConstantSlotReferenceMap".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 860)).0), get_type_id_register_allocator_test(), SuiteApiResolver::<RegisterAllocatorTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 860), SuiteApiResolver::<RegisterAllocatorTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".p(), 860), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrRegisterAllocatorTestTaggedConstantSlotReferenceMapTest>(TestFactoryImpl::<RegisterAllocatorTestTaggedConstantSlotReferenceMapTest>::new_register_allocator_test_tagged_constant_slot_reference_map_test())).0).release().cast())
    };
}

impl RegisterAllocatorTestTaggedConstantSlotReferenceMapTest {
    #[inline]
    pub unsafe fn construct(&self) {
        RegisterAllocatorTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(REGISTER_ALLOCATOR_TEST_TAGGED_CONSTANT_SLOT_REFERENCE_MAP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { RegisterAllocatorTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: RegisterAllocatorTestTaggedConstantSlotReferenceMapTestVtable {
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
        does_register_allocation: |p0| unsafe {
            Ptr::new(p0 as *mut InstructionSequenceTest).does_register_allocation()
        },
    },
},));
