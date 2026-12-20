// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/regalloc/register-allocator-unittest.cc

use crate::builtin_definitions::builtin;
use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0ef4_f0ef4, __Cr_unique_ptr_6efe_66efe, __Cr_unique_ptr_6f3a_b6f3a, __Cr_unique_ptr_9a20_f9a20,
    __Cr_unique_ptr_d2dc_dd2dc, make_unique_T_712, unique_ptr_1ae9, unique_ptr_3646, unique_ptr_3ed1, unique_ptr_6778,
    unique_ptr_6b40, unique_ptr_6f29, unique_ptr_77fc, unique_ptr_81de, unique_ptr_85ac, unique_ptr_9cd2,
    unique_ptr_9e3e, unique_ptr_a8a0, unique_ptr_c217, unique_ptr_d4d7, unique_ptr_d996, unique_ptr_df4d,
    unique_ptr_e143, unique_ptr_ec58, unique_ptr_f81f, unique_ptr_fdb2,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::ios::ios_base;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_ParameterType_i32};
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::assembler::{AssemblerOptions, JumpOptimizationInfo, builtin_call_jump_mode};
use crate::src::codegen::machine_type::machine_representation;
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::register_base::kNumRegisters;
use crate::src::codegen::x64::register_x64::kFPAliasing;
use crate::src::common::globals::{aliasing_kind, kNoSourcePosition};
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, Instruction, InstructionOperand, InstructionSequence, Instruction_GapPosition, LocationOperand,
    MoveOperands, ParallelMove, PhiInstruction, ReferenceMap,
};
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::compiler::osr::OsrHelper;
use crate::src::compiler::turbofan_graph_visualizer::TurboJsonFile;
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::pipelines::{Pipeline, kNoLinkage};
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::objects::code_kind::code_kind;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::backend::instruction_sequence_unittest::{
    InstructionSequenceTest, InstructionSequenceTest_TestOperand, InstructionSequenceTest_VReg,
};
use crate::test_::unittests::copies::lib::__algorithm::count::count_efdd;
use crate::test_::unittests::copies::lib::tuple::{get_0_ParameterType_i32, get_1_ParameterType_i32, make_tuple_ed63};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_RegisterAllocatorTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable, internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::{
    Combine_b8bc, Range_i32, ValuesIn_ParameterType_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    CartesianProductHolder_66c7, ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry,
    TestMetaFactory, TestMetaFactoryBase, TestParamInfo, internal_DefaultParamName_T_384_a79d7,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use rt::offset_of;

/// We can't just use the size of the moves collection, because of
/// redundant moves which need to be discounted.
pub unsafe fn GetMoveCount(moves: *const ParallelMove) -> i32 {
    let mut move_count: i32 = 0;
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
        ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
    ) {
        if MoveOperands::IsEliminated(move_) || MoveOperands::IsRedundant(move_) {
            continue;
        }
        move_count = move_count.wrapping_add(1);
    }
    move_count
}

pub unsafe fn AreOperandsOfSameType(
    op: *const AllocatedOperand,
    test_op: *const InstructionSequenceTest_TestOperand,
) -> bool {
    let test_op_is_reg = (*test_op).type_ == InstructionSequenceTest::kFixedRegister
        || (*test_op).type_ == InstructionSequenceTest::kRegister;
    (InstructionOperand::IsRegister(&raw const (*op).base.base) && test_op_is_reg)
        || (InstructionOperand::IsStackSlot(&raw const (*op).base.base) && !test_op_is_reg)
}

pub unsafe fn AllocatedOperandMatches(
    op: *const AllocatedOperand,
    test_op: *const InstructionSequenceTest_TestOperand,
) -> bool {
    AreOperandsOfSameType(op, test_op)
        && (if InstructionOperand::IsRegister(&raw const (*op).base.base) {
            (*op).base.GetRegister().base.code() as i32
        } else {
            (*op).base.index()
        } == (*test_op).value_
            || (*test_op).value_ == InstructionSequenceTest::kNoValue)
}

pub unsafe fn GetParallelMoveCount(
    instr_index: i32,
    gap_pos: Instruction_GapPosition,
    sequence: *const InstructionSequence,
) -> i32 {
    let moves = Instruction::GetParallelMove(InstructionSequence::InstructionAt(sequence, instr_index), gap_pos)
        as *const ParallelMove;
    if moves.is_null() {
        return 0;
    }
    GetMoveCount(moves)
}

pub unsafe fn IsParallelMovePresent(
    instr_index: i32,
    gap_pos: Instruction_GapPosition,
    sequence: *const InstructionSequence,
    src: *const InstructionSequenceTest_TestOperand,
    dest: *const InstructionSequenceTest_TestOperand,
) -> bool {
    let moves = Instruction::GetParallelMove(InstructionSequence::InstructionAt(sequence, instr_index), gap_pos)
        as *const ParallelMove;
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_973bd::<ParallelMove>(
            &raw mut gtest_ar,
            c"nullptr".as_ptr(),
            c"moves".as_ptr(),
            &std::ptr::null_mut::<rt::c_void>(),
            &raw const moves,
        );
        let _gtest_ar = rt::guard(&raw mut gtest_ar);
        if !AssertionResult::to_bool(&raw const gtest_ar) {
            {
                rt::temp!(t_1, Message);
                rt::temp!(t_3, AssertHelper);
                Message::ctor(t_1.p());
                let a_2 = t_1.live() as *const Message;
                AssertHelper::ctor(
                    t_3.p(),
                    TestPartResult::kNonFatalFailure,
                    c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                    64,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
    let mut found_match = false;
    for move_ in rt::values(
        ZoneVector::<*mut MoveOperands>::begin_const(moves as *const ZoneVector<*mut MoveOperands>),
        ZoneVector::<*mut MoveOperands>::end_const(moves as *const ZoneVector<*mut MoveOperands>),
    ) {
        if MoveOperands::IsEliminated(move_) || MoveOperands::IsRedundant(move_) {
            continue;
        }
        if AllocatedOperandMatches(&AllocatedOperand::cast_InstructionOperand_ref(MoveOperands::source(move_)), src)
            && AllocatedOperandMatches(
                &AllocatedOperand::cast_InstructionOperand_ref(MoveOperands::destination(move_)),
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest),
    pub delete: unsafe fn(*mut RegisterAllocatorTest),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest),
    pub Setup: unsafe fn(*mut RegisterAllocatorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest) -> bool,
}

pub static RegisterAllocatorTest_VTABLE: rt::Const<(rt::VTable<RegisterAllocatorTest_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RegisterAllocatorTest_vtable {
            destroy: RegisterAllocatorTest::dtor,
            delete: |p0| unsafe {
                RegisterAllocatorTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            DoesRegisterAllocation: |p0| unsafe {
                InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
            },
        },
    },));

impl RegisterAllocatorTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        InstructionSequenceTest::ctor(this as *mut InstructionSequenceTest);
        *(this as *mut *const rt::Table) = &raw const RegisterAllocatorTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { InstructionSequenceTest::dtor(this as *mut InstructionSequenceTest); }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self) {
        InstructionSequenceTest::WireBlocks(this as *mut InstructionSequenceTest);
        let sequence = InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest);
        rt::local!(info, OptimizedCompilationInfo);
        OptimizedCompilationInfo::ctor(
            info,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"testing".as_ptr(),
                __size_: 7,
                _of: std::marker::PhantomData,
            },
            InstructionSequence::zone(sequence),
            code_kind::FOR_TESTING,
            builtin::NoBuiltinId,
        );
        let _info = rt::guard(info);
        rt::local!(zone_stats, ZoneStats);
        ZoneStats::ctor(zone_stats, Isolate::allocator(InstructionSequence::isolate(sequence)));
        let _zone_stats = rt::guard(zone_stats);
        rt::local!(data, PipelineData);
        PipelineData::ctor(
            data,
            zone_stats,
            turboshaft_pipeline_kind::kCSA,
            std::ptr::null_mut::<Isolate>(),
            info,
            &{
                let mut v_1 = rt::room!(AssemblerOptions);
                v_1.record_reloc_info_for_serialization = !InstructionSequence::isolate(sequence).is_null();
                v_1.enable_root_relative_access = false;
                v_1.enable_simulator_code = false;
                v_1.isolate_independent_code = false;
                v_1.builtin_call_jump_mode = builtin_call_jump_mode::kAbsolute;
                v_1.use_pc_relative_calls_and_jumps_for_mksnapshot = false;
                v_1.generating_embedded_builtin = false;
                v_1.code_range_base = 0;
                v_1.collect_win64_unwind_info = false;
                v_1.emit_code_comments = FlagValues::code_comments.to_bool();
                v_1.is_wasm = false;
                v_1
            },
            kNoSourcePosition,
        );
        let _data = rt::guard(data);
        PipelineData::InitializeCodegenComponent(
            data,
            <shared_ptr<OsrHelper>>::__Cr_new_mutrtcvoid_870db(std::ptr::null_mut::<rt::c_void>()),
            std::ptr::null_mut::<JumpOptimizationInfo>(),
        );
        PipelineData::InitializeFrameData(data, std::ptr::null_mut::<CallDescriptor>());
        PipelineData::InitializeInstructionComponentWithSequence(data, sequence);
        if OptimizedCompilationInfo::trace_turbo_json(info) {
            rt::local!(json_of, TurboJsonFile);
            TurboJsonFile::ctor(json_of, info, ios_base::trunc);
            let _json_of = rt::guard(json_of);
            op_shl_char_traits_i8_i8_ptr(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_char_traits_i8_i8_ptr(json_of as *mut ostream, c"{\"function\":\"".as_ptr()),
                    rt::scoped(OptimizedCompilationInfo::GetDebugName(info)).0.get(),
                ),
                c"\", \"source\":\"\",\n\"phases\":[".as_ptr(),
            );
        }
        let mut pipeline = Pipeline::new(data, kNoLinkage);
        let _pipeline = rt::guard(&raw mut pipeline);
        rt::check!(
            Pipeline::AllocateRegisters_RegisterConfiguration_ptr(
                &raw mut pipeline,
                InstructionSequenceTest::config(this as *mut InstructionSequenceTest),
                true
            ),
            V8_Fatal,
            c"pipeline.AllocateRegisters(config(), true)"
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_CanAllocateThreeRegisters_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_CanAllocateThreeRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_CanAllocateThreeRegisters_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_CanAllocateThreeRegisters_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_CanAllocateThreeRegisters_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_CanAllocateThreeRegisters_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_CanAllocateThreeRegisters_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_CanAllocateThreeRegisters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_CanAllocateThreeRegisters_Test) -> bool,
}

pub static RegisterAllocatorTest_CanAllocateThreeRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_CanAllocateThreeRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_CanAllocateThreeRegisters_Test_vtable {
        destroy: RegisterAllocatorTest_CanAllocateThreeRegisters_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_CanAllocateThreeRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_CanAllocateThreeRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_CanAllocateThreeRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_CanAllocateThreeRegisters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // return p0 + p1;
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let a_reg = InstructionSequenceTest::Parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let b_reg = InstructionSequenceTest::Parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let c_reg = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg(a_reg, 1),
            InstructionSequenceTest::Reg(b_reg, 0),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::Return(this as *mut InstructionSequenceTest, c_reg);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_CanAllocateThreeRegisters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_CanAllocateThreeRegisters_Test_test_info_() {
    *RegisterAllocatorTest_CanAllocateThreeRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_df4d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanAllocateThreeRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_df4d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_CanAllocateThreeRegisters_Test>>(TestFactoryImpl::<RegisterAllocatorTest_CanAllocateThreeRegisters_Test>::internal_new_fabc7411c76e9d19());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_CanAllocateThreeRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation:
        unsafe fn(*const RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test) -> bool,
}

pub static RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_vtable {
        destroy: RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        if kFPAliasing != aliasing_kind::kCombine {
            return;
        }
        // Four double registers give two Simd128 registers under combine aliasing;
        // the second Simd128 register aliases the two upper double registers.
        InstructionSequenceTest::SetNumRegs(this as *mut InstructionSequenceTest, 4, 4);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        // Occupy the first Simd128 register for the whole block.
        let blocker = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::FPReg(0, InstructionSequenceTest::kSimd128),
        );
        // The Simd128 value below has to share resources with the fixed double
        // definition that follows, since that double aliases the only remaining
        // Simd128 register.
        let simd = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::FPReg(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kSimd128),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::FPReg(2, InstructionSequenceTest::kFloat64),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        let use_ = InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(simd, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(blocker, 0),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
        let d2 = AllocatedOperand::new(LocationOperand::REGISTER, InstructionSequenceTest::kFloat64, 2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*Instruction::InputAt(use_, 0)).IsAnyLocationOperand()),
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"use->InputAt(0)->IsAnyLocationOperand()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::InterferesWith(
                    Instruction::InputAt(use_, 0),
                    &raw const d2.base.base,
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"use->InputAt(0)->InterferesWith(d2)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_test_info_() {
    *RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9e3e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CombineFPAliasingSimd128InactiveDouble".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                120,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                120,
            ),
            unique_ptr_9e3e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test,
                >::internal_new_9caf6());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_CombineFPAliasingSimd128InactiveDouble_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_CanAllocateFPRegisters_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_CanAllocateFPRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_CanAllocateFPRegisters_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_CanAllocateFPRegisters_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_CanAllocateFPRegisters_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_CanAllocateFPRegisters_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_CanAllocateFPRegisters_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_CanAllocateFPRegisters_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_CanAllocateFPRegisters_Test) -> bool,
}

pub static RegisterAllocatorTest_CanAllocateFPRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_CanAllocateFPRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_CanAllocateFPRegisters_Test_vtable {
        destroy: RegisterAllocatorTest_CanAllocateFPRegisters_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_CanAllocateFPRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_CanAllocateFPRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_CanAllocateFPRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_CanAllocateFPRegisters_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let mut inputs: [InstructionSequenceTest_TestOperand; 6] = [
            InstructionSequenceTest::Reg(
                InstructionSequenceTest::FPParameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::kFloat64,
                ),
                InstructionSequenceTest::kNoValue,
            ),
            InstructionSequenceTest::Reg(
                InstructionSequenceTest::FPParameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::kFloat64,
                ),
                InstructionSequenceTest::kNoValue,
            ),
            InstructionSequenceTest::Reg(
                InstructionSequenceTest::FPParameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::kFloat32,
                ),
                InstructionSequenceTest::kNoValue,
            ),
            InstructionSequenceTest::Reg(
                InstructionSequenceTest::FPParameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::kFloat32,
                ),
                InstructionSequenceTest::kNoValue,
            ),
            InstructionSequenceTest::Reg(
                InstructionSequenceTest::FPParameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::kSimd128,
                ),
                InstructionSequenceTest::kNoValue,
            ),
            InstructionSequenceTest::Reg(
                InstructionSequenceTest::FPParameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::kSimd128,
                ),
                InstructionSequenceTest::kNoValue,
            ),
        ];
        let out1 = InstructionSequenceTest::EmitOI(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::FPReg(1, InstructionSequenceTest::kFloat64),
            rt::len(&raw const inputs),
            &raw mut inputs as *mut InstructionSequenceTest_TestOperand,
        );
        InstructionSequenceTest::Return(this as *mut InstructionSequenceTest, out1);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_CanAllocateFPRegisters_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_CanAllocateFPRegisters_Test_test_info_() {
    *RegisterAllocatorTest_CanAllocateFPRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e143);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CanAllocateFPRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                145,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                145,
            ),
            unique_ptr_e143::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_CanAllocateFPRegisters_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_CanAllocateFPRegisters_Test>::internal_new_14e18(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_CanAllocateFPRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleLoop_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleLoop_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SimpleLoop_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SimpleLoop_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SimpleLoop_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SimpleLoop_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SimpleLoop_Test),
    pub Setup: unsafe fn(*mut RegisterAllocatorTest_SimpleLoop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SimpleLoop_Test) -> bool,
}

pub static RegisterAllocatorTest_SimpleLoop_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SimpleLoop_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SimpleLoop_Test_vtable {
        destroy: RegisterAllocatorTest_SimpleLoop_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SimpleLoop_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SimpleLoop_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SimpleLoop_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SimpleLoop_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // i = K;
        // while(true) { i++ }
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let i_reg = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        // Add a branch around the loop to ensure the end-block
        // is connected.
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Reg(
                    InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::kNoValue,
                ),
                3,
                1,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartLoop(this as *mut InstructionSequenceTest, 1);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::Phi(this as *mut InstructionSequenceTest, i_reg, 2);
        let ipp = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Same(),
            InstructionSequenceTest::Reg(
                InstructionSequenceTest_VReg::new_PhiInstruction_ptr(phi),
                InstructionSequenceTest::kNoValue,
            ),
            InstructionSequenceTest::Use(InstructionSequenceTest::DefineConstant(
                this as *mut InstructionSequenceTest,
                0,
            )),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::SetInput(this as *mut InstructionSequenceTest, phi, 1, ipp);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                0,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        InstructionSequenceTest::EndLoop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_SimpleLoop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SimpleLoop_Test_test_info_() {
    *RegisterAllocatorTest_SimpleLoop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3ed1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                158,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                158,
            ),
            unique_ptr_3ed1::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SimpleLoop_Test>>(TestFactoryImpl::<
                        RegisterAllocatorTest_SimpleLoop_Test,
                    >::internal_new_d7323(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_SimpleLoop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleBranch_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleBranch_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SimpleBranch_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SimpleBranch_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SimpleBranch_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SimpleBranch_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SimpleBranch_Test),
    pub Setup: unsafe fn(*mut RegisterAllocatorTest_SimpleBranch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SimpleBranch_Test) -> bool,
}

pub static RegisterAllocatorTest_SimpleBranch_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SimpleBranch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SimpleBranch_Test_vtable {
        destroy: RegisterAllocatorTest_SimpleBranch_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SimpleBranch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SimpleBranch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SimpleBranch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SimpleBranch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // return i ? K1 : K2
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let i = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(InstructionSequenceTest::Reg(i, InstructionSequenceTest::kNoValue), 1, 2),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::Return(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::Return(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_SimpleBranch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SimpleBranch_Test_test_info_() {
    *RegisterAllocatorTest_SimpleBranch_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_1ae9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleBranch".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_RegisterAllocatorTest(),
                SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                    188,
                ),
                SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                    188,
                ),
                unique_ptr_1ae9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SimpleBranch_Test>>(
                        TestFactoryImpl::<RegisterAllocatorTest_SimpleBranch_Test>::internal_new_3c571(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RegisterAllocatorTest_SimpleBranch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleDiamond_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleDiamond_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamond_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamond_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamond_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamond_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamond_Test),
    pub Setup: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamond_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SimpleDiamond_Test) -> bool,
}

pub static RegisterAllocatorTest_SimpleDiamond_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SimpleDiamond_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SimpleDiamond_Test_vtable {
        destroy: RegisterAllocatorTest_SimpleDiamond_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SimpleDiamond_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SimpleDiamond_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SimpleDiamond_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SimpleDiamond_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // return p0 ? p0 : p0
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let param = InstructionSequenceTest::Parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Reg(param, InstructionSequenceTest::kNoValue),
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::Return(this as *mut InstructionSequenceTest, param);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_SimpleDiamond_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SimpleDiamond_Test_test_info_() {
    *RegisterAllocatorTest_SimpleDiamond_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_a8a0);
            <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"SimpleDiamond".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_RegisterAllocatorTest(),
                SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                    205,
                ),
                SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                    205,
                ),
                unique_ptr_a8a0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SimpleDiamond_Test>>(
                        TestFactoryImpl::<RegisterAllocatorTest_SimpleDiamond_Test>::internal_new_cb78b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl RegisterAllocatorTest_SimpleDiamond_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleDiamondPhi_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SimpleDiamondPhi_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamondPhi_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamondPhi_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamondPhi_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamondPhi_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamondPhi_Test),
    pub Setup: unsafe fn(*mut RegisterAllocatorTest_SimpleDiamondPhi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SimpleDiamondPhi_Test) -> bool,
}

pub static RegisterAllocatorTest_SimpleDiamondPhi_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SimpleDiamondPhi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SimpleDiamondPhi_Test_vtable {
        destroy: RegisterAllocatorTest_SimpleDiamondPhi_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SimpleDiamondPhi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SimpleDiamondPhi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SimpleDiamondPhi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SimpleDiamondPhi_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // return i ? K1 : K2
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Reg(
                    InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::kNoValue,
                ),
                1,
                2,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let t_val = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let f_val = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(
                InstructionSequenceTest_VReg::new_PhiInstruction_ptr(InstructionSequenceTest::Phi_VReg(
                    this as *mut InstructionSequenceTest,
                    t_val,
                    f_val,
                    InstructionSequenceTest_VReg::new(),
                    InstructionSequenceTest_VReg::new(),
                )),
                InstructionSequenceTest::kNoValue,
            ),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_SimpleDiamondPhi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SimpleDiamondPhi_Test_test_info_() {
    *RegisterAllocatorTest_SimpleDiamondPhi_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6f3a_b6f3a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SimpleDiamondPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                224,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                224,
            ),
            __Cr_unique_ptr_6f3a_b6f3a::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SimpleDiamondPhi_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_SimpleDiamondPhi_Test>::internal_new_daa14(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_SimpleDiamondPhi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DiamondManyPhis_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DiamondManyPhis_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_DiamondManyPhis_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_DiamondManyPhis_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_DiamondManyPhis_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_DiamondManyPhis_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_DiamondManyPhis_Test),
    pub Setup: unsafe fn(*mut RegisterAllocatorTest_DiamondManyPhis_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_DiamondManyPhis_Test) -> bool,
}

pub static RegisterAllocatorTest_DiamondManyPhis_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_DiamondManyPhis_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_DiamondManyPhis_Test_vtable {
        destroy: RegisterAllocatorTest_DiamondManyPhis_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_DiamondManyPhis_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_DiamondManyPhis_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_DiamondManyPhis_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_DiamondManyPhis_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPhis = kNumRegisters as i32 * 2;
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Reg(
                    InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::kNoValue,
                ),
                1,
                2,
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        rt::local!(t_vals, [InstructionSequenceTest_VReg; 32]);
        rt::construct_array(t_vals as *mut InstructionSequenceTest_VReg, rt::len(t_vals), |e_1| {
            *e_1 = InstructionSequenceTest_VReg::new()
        });
        for i in 0..kPhis {
            *(t_vals as *mut InstructionSequenceTest_VReg).offset(i as isize) =
                InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        }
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        rt::local!(f_vals, [InstructionSequenceTest_VReg; 32]);
        rt::construct_array(f_vals as *mut InstructionSequenceTest_VReg, rt::len(f_vals), |e_2| {
            *e_2 = InstructionSequenceTest_VReg::new()
        });
        for i in 0..kPhis {
            *(f_vals as *mut InstructionSequenceTest_VReg).offset(i as isize) =
                InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        }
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        rt::local!(merged, [InstructionSequenceTest_TestOperand; 32]);
        rt::construct_array(merged as *mut InstructionSequenceTest_TestOperand, rt::len(merged), |e_3| {
            *e_3 = InstructionSequenceTest_TestOperand::new()
        });
        for i in 0..kPhis {
            *(merged as *mut InstructionSequenceTest_TestOperand).offset(i as isize) = InstructionSequenceTest::Use(
                InstructionSequenceTest_VReg::new_PhiInstruction_ptr(InstructionSequenceTest::Phi_VReg(
                    this as *mut InstructionSequenceTest,
                    *(t_vals as *mut InstructionSequenceTest_VReg).offset(i as isize),
                    *(f_vals as *mut InstructionSequenceTest_VReg).offset(i as isize),
                    InstructionSequenceTest_VReg::new(),
                    InstructionSequenceTest_VReg::new(),
                )),
            );
        }
        InstructionSequenceTest::Return(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::EmitCall(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
                kPhis as usize,
                merged as *mut InstructionSequenceTest_TestOperand,
            ),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_DiamondManyPhis_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_DiamondManyPhis_Test_test_info_() {
    *RegisterAllocatorTest_DiamondManyPhis_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fdb2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondManyPhis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                244,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                244,
            ),
            unique_ptr_fdb2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_DiamondManyPhis_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_DiamondManyPhis_Test>::internal_new_48149(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_DiamondManyPhis_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test) -> bool,
}

pub static RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_vtable {
        destroy: RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kPhis = kNumRegisters as i32 * 2;
        // First diamond.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        rt::local!(vals, [InstructionSequenceTest_VReg; 32]);
        rt::construct_array(vals as *mut InstructionSequenceTest_VReg, rt::len(vals), |e_1| {
            *e_1 = InstructionSequenceTest_VReg::new()
        });
        for i in 0..kPhis {
            *(vals as *mut InstructionSequenceTest_VReg).offset(i as isize) = InstructionSequenceTest::Parameter(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::Slot_i32(-1 - i, InstructionSequenceTest::kNoRep),
            );
        }
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Reg(
                    InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::kNoValue,
                ),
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
        // Second diamond.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Reg(
                    InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::kNoValue,
                ),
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        rt::local!(merged, [InstructionSequenceTest_TestOperand; 32]);
        rt::construct_array(merged as *mut InstructionSequenceTest_TestOperand, rt::len(merged), |e_2| {
            *e_2 = InstructionSequenceTest_TestOperand::new()
        });
        for i in 0..kPhis {
            *(merged as *mut InstructionSequenceTest_TestOperand).offset(i as isize) = InstructionSequenceTest::Use(
                InstructionSequenceTest_VReg::new_PhiInstruction_ptr(InstructionSequenceTest::Phi_VReg(
                    this as *mut InstructionSequenceTest,
                    *(vals as *mut InstructionSequenceTest_VReg).offset(i as isize),
                    *(vals as *mut InstructionSequenceTest_VReg).offset(i as isize),
                    InstructionSequenceTest_VReg::new(),
                    InstructionSequenceTest_VReg::new(),
                )),
            );
        }
        InstructionSequenceTest::Return(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::EmitCall(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                kPhis as usize,
                merged as *mut InstructionSequenceTest_TestOperand,
            ),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_test_info_() {
    *RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0ef4_f0ef4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoubleDiamondManyRedundantPhis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                275,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                275,
            ),
            __Cr_unique_ptr_0ef4_f0ef4::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test,
                >::internal_new_d973f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_DoubleDiamondManyRedundantPhis_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test) -> bool,
}

pub static RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_vtable {
        destroy: RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumRegs: usize = 3;
        // Override number of registers.
        InstructionSequenceTest::SetNumRegs(this as *mut InstructionSequenceTest, kNumRegs as i32, kNumRegs as i32);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let constant = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        let mut parameters = rt::room!([InstructionSequenceTest_VReg; 4]);
        rt::construct_array(
            &raw mut parameters as *mut InstructionSequenceTest_VReg,
            rt::len(&raw const parameters),
            |e_1| *e_1 = InstructionSequenceTest_VReg::new(),
        );
        let mut i: usize = 0;
        while i < rt::len(&raw const parameters) {
            *(&raw mut parameters as *mut InstructionSequenceTest_VReg).add(i) =
                InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
            i += 1;
        }
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        let mut phis = rt::room!([*mut PhiInstruction; 4]);
        InstructionSequenceTest::StartLoop(this as *mut InstructionSequenceTest, 2);
        // Loop header.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let mut i: usize = 0;
        while i < rt::len(&raw const parameters) {
            *(&raw mut phis as *mut *mut PhiInstruction).add(i) = InstructionSequenceTest::Phi(
                this as *mut InstructionSequenceTest,
                *(&raw mut parameters as *mut InstructionSequenceTest_VReg).add(i),
                2,
            );
            i += 1;
        }
        // Perform some computations.
        // something like phi[i] += const
        let mut i: usize = 0;
        while i < rt::len(&raw const parameters) {
            let result = InstructionSequenceTest::EmitOI_TestOperand(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::Same(),
                InstructionSequenceTest::Reg(
                    InstructionSequenceTest_VReg::new_PhiInstruction_ptr(
                        *(&raw mut phis as *mut *mut PhiInstruction).add(i),
                    ),
                    InstructionSequenceTest::kNoValue,
                ),
                InstructionSequenceTest::Use(constant),
                InstructionSequenceTest_TestOperand::new(),
                InstructionSequenceTest_TestOperand::new(),
            );
            InstructionSequenceTest::SetInput(
                this as *mut InstructionSequenceTest,
                *(&raw mut phis as *mut *mut PhiInstruction).add(i),
                1,
                result,
            );
            i += 1;
        }
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Reg(
                    InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
                    InstructionSequenceTest::kNoValue,
                ),
                1,
                2,
            ),
        );
        // Jump back to loop header.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                -1,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        InstructionSequenceTest::EndLoop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::Return(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_test_info_() {
    *RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6778);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegressionPhisNeedTooManyRegisters".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                313,
            ),
            unique_ptr_6778::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test,
                >::internal_new_d556f());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_RegressionPhisNeedTooManyRegisters_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SpillPhi_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SpillPhi_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SpillPhi_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SpillPhi_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SpillPhi_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SpillPhi_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SpillPhi_Test),
    pub Setup: unsafe fn(*mut RegisterAllocatorTest_SpillPhi_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SpillPhi_Test) -> bool,
}

pub static RegisterAllocatorTest_SpillPhi_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SpillPhi_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SpillPhi_Test_vtable {
        destroy: RegisterAllocatorTest_SpillPhi_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SpillPhi_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SpillPhi_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SpillPhi_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SpillPhi_Test_VTABLE.0.0.slots as *const rt::Table;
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
        let left = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
        );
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let right = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            left,
            right,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(
                InstructionSequenceTest_VReg::new_PhiInstruction_ptr(phi),
                InstructionSequenceTest::kNoValue,
            ),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_SpillPhi_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SpillPhi_Test_test_info_() {
    *RegisterAllocatorTest_SpillPhi_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d2dc_dd2dc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SpillPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                361,
            ),
            __Cr_unique_ptr_d2dc_dd2dc::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SpillPhi_Test>>(TestFactoryImpl::<
                        RegisterAllocatorTest_SpillPhi_Test,
                    >::internal_new_0fc8d(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_SpillPhi_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_MoveLotsOfConstants_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_MoveLotsOfConstants_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_MoveLotsOfConstants_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_MoveLotsOfConstants_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_MoveLotsOfConstants_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_MoveLotsOfConstants_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_MoveLotsOfConstants_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_MoveLotsOfConstants_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_MoveLotsOfConstants_Test) -> bool,
}

pub static RegisterAllocatorTest_MoveLotsOfConstants_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_MoveLotsOfConstants_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_MoveLotsOfConstants_Test_vtable {
        destroy: RegisterAllocatorTest_MoveLotsOfConstants_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_MoveLotsOfConstants_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_MoveLotsOfConstants_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_MoveLotsOfConstants_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_MoveLotsOfConstants_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        rt::local!(constants, [InstructionSequenceTest_VReg; 16]);
        rt::construct_array(constants as *mut InstructionSequenceTest_VReg, rt::len(constants), |e_1| {
            *e_1 = InstructionSequenceTest_VReg::new()
        });
        let mut i: usize = 0;
        while i < rt::len(constants) {
            *(constants as *mut InstructionSequenceTest_VReg).add(i) =
                InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
            i += 1;
        }
        rt::local!(call_ops, [InstructionSequenceTest_TestOperand; 32]);
        rt::construct_array(call_ops as *mut InstructionSequenceTest_TestOperand, rt::len(call_ops), |e_2| {
            *e_2 = InstructionSequenceTest_TestOperand::new()
        });
        for i in 0..kNumRegisters as i32 {
            *(call_ops as *mut InstructionSequenceTest_TestOperand).offset(i as isize) =
                InstructionSequenceTest::Reg(*(constants as *mut InstructionSequenceTest_VReg).offset(i as isize), i);
        }
        for i in 0..kNumRegisters as i32 {
            *(call_ops as *mut InstructionSequenceTest_TestOperand).offset((i + kNumRegisters as i32) as isize) =
                InstructionSequenceTest::Slot(*(constants as *mut InstructionSequenceTest_VReg).offset(i as isize), i);
        }
        InstructionSequenceTest::EmitCall(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            rt::len(call_ops),
            call_ops as *mut InstructionSequenceTest_TestOperand,
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_MoveLotsOfConstants_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_MoveLotsOfConstants_Test_test_info_() {
    *RegisterAllocatorTest_MoveLotsOfConstants_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d4d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveLotsOfConstants".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                382,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                382,
            ),
            unique_ptr_d4d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_MoveLotsOfConstants_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_MoveLotsOfConstants_Test>::internal_new_01a73(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_MoveLotsOfConstants_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SplitBeforeInstruction_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SplitBeforeInstruction_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SplitBeforeInstruction_Test) -> bool,
}

pub static RegisterAllocatorTest_SplitBeforeInstruction_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SplitBeforeInstruction_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SplitBeforeInstruction_Test_vtable {
        destroy: RegisterAllocatorTest_SplitBeforeInstruction_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SplitBeforeInstruction_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SplitBeforeInstruction_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SplitBeforeInstruction_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SplitBeforeInstruction_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumRegs: i32 = 6;
        InstructionSequenceTest::SetNumRegs(this as *mut InstructionSequenceTest, kNumRegs, kNumRegs);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        // Stack parameters/spilled values.
        let p_0 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
        );
        let p_1 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-2, InstructionSequenceTest::kNoRep),
        );
        // Fill registers.
        rt::local!(values, [InstructionSequenceTest_VReg; 6]);
        rt::construct_array(values as *mut InstructionSequenceTest_VReg, rt::len(values), |e_1| {
            *e_1 = InstructionSequenceTest_VReg::new()
        });
        let mut i: usize = 0;
        while i < rt::len(values) {
            *(values as *mut InstructionSequenceTest_VReg).add(i) = InstructionSequenceTest::Define(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::Reg_i32(i as i32, InstructionSequenceTest::kNoRep),
            );
            i += 1;
        }
        // values[0] will be split in the second half of this instruction.
        // Models Intel mod instructions.
        InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg(p_0, 1),
            InstructionSequenceTest::UniqueReg(p_1),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg((*values)[0], 0),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_SplitBeforeInstruction_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SplitBeforeInstruction_Test_test_info_() {
    *RegisterAllocatorTest_SplitBeforeInstruction_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f81f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitBeforeInstruction".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                401,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                401,
            ),
            unique_ptr_f81f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SplitBeforeInstruction_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_SplitBeforeInstruction_Test>::internal_new_5c4e7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_SplitBeforeInstruction_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SplitBeforeInstruction2_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SplitBeforeInstruction2_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction2_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction2_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction2_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction2_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction2_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_SplitBeforeInstruction2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SplitBeforeInstruction2_Test) -> bool,
}

pub static RegisterAllocatorTest_SplitBeforeInstruction2_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SplitBeforeInstruction2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SplitBeforeInstruction2_Test_vtable {
        destroy: RegisterAllocatorTest_SplitBeforeInstruction2_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SplitBeforeInstruction2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SplitBeforeInstruction2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SplitBeforeInstruction2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SplitBeforeInstruction2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let kNumRegs: i32 = 6;
        InstructionSequenceTest::SetNumRegs(this as *mut InstructionSequenceTest, kNumRegs, kNumRegs);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        // Stack parameters/spilled values.
        let p_0 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
        );
        let p_1 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-2, InstructionSequenceTest::kNoRep),
        );
        // Fill registers.
        rt::local!(values, [InstructionSequenceTest_VReg; 6]);
        rt::construct_array(values as *mut InstructionSequenceTest_VReg, rt::len(values), |e_1| {
            *e_1 = InstructionSequenceTest_VReg::new()
        });
        let mut i: usize = 0;
        while i < rt::len(values) {
            *(values as *mut InstructionSequenceTest_VReg).add(i) = InstructionSequenceTest::Define(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::Reg_i32(i as i32, InstructionSequenceTest::kNoRep),
            );
            i += 1;
        }
        // values[0] and [1] will be split in the second half of this instruction.
        InstructionSequenceTest::EmitOOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg(p_0, 0),
            InstructionSequenceTest::Reg(p_1, 1),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg((*values)[0], InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Reg((*values)[1], InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_SplitBeforeInstruction2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SplitBeforeInstruction2_Test_test_info_() {
    *RegisterAllocatorTest_SplitBeforeInstruction2_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_85ac);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SplitBeforeInstruction2".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                426,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                426,
            ),
            unique_ptr_85ac::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SplitBeforeInstruction2_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_SplitBeforeInstruction2_Test>::internal_new_8ada1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_SplitBeforeInstruction2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_NestedDiamondPhiMerge_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_NestedDiamondPhiMerge_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMerge_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMerge_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMerge_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMerge_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMerge_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMerge_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_NestedDiamondPhiMerge_Test) -> bool,
}

pub static RegisterAllocatorTest_NestedDiamondPhiMerge_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_NestedDiamondPhiMerge_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_NestedDiamondPhiMerge_Test_vtable {
        destroy: RegisterAllocatorTest_NestedDiamondPhiMerge_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_NestedDiamondPhiMerge_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_NestedDiamondPhiMerge_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_NestedDiamondPhiMerge_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_NestedDiamondPhiMerge_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Outer diamond.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Imm(this as *mut InstructionSequenceTest, 0),
                1,
                5,
            ),
        );
        // Diamond 1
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
        let ll = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let lr = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let l_phi = InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            ll,
            lr,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                5,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        // Diamond 2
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
        let rl = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let rr = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let r_phi = InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            rl,
            rr,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        // Outer diamond merge.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest_VReg::new_PhiInstruction_ptr(l_phi),
            InstructionSequenceTest_VReg::new_PhiInstruction_ptr(r_phi),
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(
                InstructionSequenceTest_VReg::new_PhiInstruction_ptr(phi),
                InstructionSequenceTest::kNoValue,
            ),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_NestedDiamondPhiMerge_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_NestedDiamondPhiMerge_Test_test_info_() {
    *RegisterAllocatorTest_NestedDiamondPhiMerge_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9cd2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedDiamondPhiMerge".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                450,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                450,
            ),
            unique_ptr_9cd2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_NestedDiamondPhiMerge_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_NestedDiamondPhiMerge_Test>::internal_new_70c8f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_NestedDiamondPhiMerge_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test) -> bool,
}

pub static RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_vtable {
        destroy: RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Outer diamond.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(
                InstructionSequenceTest::Imm(this as *mut InstructionSequenceTest, 0),
                1,
                5,
            ),
        );
        // Diamond 1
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
        let ll = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
        );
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let lr = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let l_phi = InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            ll,
            lr,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                5,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        // Diamond 2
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
        let rl = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(2, InstructionSequenceTest::kNoRep),
        );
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let rr = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(3, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let r_phi = InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            rl,
            rr,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        // Outer diamond merge.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let phi = InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest_VReg::new_PhiInstruction_ptr(l_phi),
            InstructionSequenceTest_VReg::new_PhiInstruction_ptr(r_phi),
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(
                InstructionSequenceTest_VReg::new_PhiInstruction_ptr(phi),
                InstructionSequenceTest::kNoValue,
            ),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_test_info_() {
    *RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6f29);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NestedDiamondPhiMergeDifferent".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                496,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                496,
            ),
            unique_ptr_6f29::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test,
                >::internal_new_e7f59());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_NestedDiamondPhiMergeDifferent_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test) -> bool,
}

pub static RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_vtable {
        destroy: RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        // Fill registers.
        rt::local!(values, [InstructionSequenceTest_VReg; 16]);
        rt::construct_array(values as *mut InstructionSequenceTest_VReg, rt::len(values), |e_1| {
            *e_1 = InstructionSequenceTest_VReg::new()
        });
        let mut i: usize = 0;
        while i < rt::len(values) {
            'next: {
                if i == 0 || i == 1 {
                    // Leave a hole for c_1 to take.
                    break 'next;
                }
                *(values as *mut InstructionSequenceTest_VReg).add(i) = InstructionSequenceTest::Define(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Reg_i32(i as i32, InstructionSequenceTest::kNoRep),
                );
            }
            i += 1;
        }
        let c_0 = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        let c_1 = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg(c_0, 0),
            InstructionSequenceTest::UniqueReg(c_1),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        // Use previous values to force c_1 to split before the previous instruction.
        let mut i: usize = 0;
        while i < rt::len(values) {
            'next: {
                if i == 0 || i == 1 {
                    break 'next;
                }
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Reg(*(values as *mut InstructionSequenceTest_VReg).add(i), i as i32),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                );
            }
            i += 1;
        }
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_test_info_() {
    *RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegressionSplitBeforeAndMove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                542,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                542,
            ),
            unique_ptr_77fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test>::internal_new_0f722(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_RegressionSplitBeforeAndMove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionSpillTwice_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionSpillTwice_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_RegressionSpillTwice_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_RegressionSpillTwice_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_RegressionSpillTwice_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_RegressionSpillTwice_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_RegressionSpillTwice_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_RegressionSpillTwice_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_RegressionSpillTwice_Test) -> bool,
}

pub static RegisterAllocatorTest_RegressionSpillTwice_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_RegressionSpillTwice_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_RegressionSpillTwice_Test_vtable {
        destroy: RegisterAllocatorTest_RegressionSpillTwice_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_RegressionSpillTwice_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_RegressionSpillTwice_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_RegressionSpillTwice_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_RegressionSpillTwice_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let p_0 = InstructionSequenceTest::Parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-2, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Unique(p_0),
            InstructionSequenceTest::Reg(p_0, 1),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_RegressionSpillTwice_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_RegressionSpillTwice_Test_test_info_() {
    *RegisterAllocatorTest_RegressionSpillTwice_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_6efe_66efe);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegressionSpillTwice".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                568,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                568,
            ),
            __Cr_unique_ptr_6efe_66efe::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_RegressionSpillTwice_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_RegressionSpillTwice_Test>::internal_new_678c9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_RegressionSpillTwice_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test) -> bool,
}

pub static RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_vtable {
        destroy: RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        // Fill registers.
        rt::local!(values, [InstructionSequenceTest_VReg; 16]);
        rt::construct_array(values as *mut InstructionSequenceTest_VReg, rt::len(values), |e_1| {
            *e_1 = InstructionSequenceTest_VReg::new()
        });
        let mut i: usize = rt::len(values);
        while i > 0 {
            *(values as *mut InstructionSequenceTest_VReg).add(i - 1) = InstructionSequenceTest::Define(
                this as *mut InstructionSequenceTest,
                InstructionSequenceTest::Reg_i32((i - 1) as i32, InstructionSequenceTest::kNoRep),
            );
            i -= 1;
        }
        let c = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        let to_spill = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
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
        InstructionSequenceTest::StartLoop(this as *mut InstructionSequenceTest, 1);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        // Create a use for c in second half of prev block's last gap
        InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            c,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        );
        let mut i: usize = rt::len(values);
        while i > 0 {
            InstructionSequenceTest::Phi_VReg(
                this as *mut InstructionSequenceTest,
                *(values as *mut InstructionSequenceTest_VReg).add(i - 1),
                InstructionSequenceTest_VReg::new(),
                InstructionSequenceTest_VReg::new(),
                InstructionSequenceTest_VReg::new(),
            );
            i -= 1;
        }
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
        InstructionSequenceTest::EndLoop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        // Force c to split within to_spill's definition.
        InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(c, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(to_spill, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_test_info_() {
    *RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_81de);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegressionLoadConstantBeforeSpill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                577,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                577,
            ),
            unique_ptr_81de::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test,
                >::internal_new_941cc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_RegressionLoadConstantBeforeSpill_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DiamondWithCallFirstBlock_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallFirstBlock_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallFirstBlock_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallFirstBlock_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallFirstBlock_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallFirstBlock_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallFirstBlock_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_DiamondWithCallFirstBlock_Test) -> bool,
}

pub static RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_vtable {
        destroy: RegisterAllocatorTest_DiamondWithCallFirstBlock_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_DiamondWithCallFirstBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_DiamondWithCallFirstBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_DiamondWithCallFirstBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let x = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(InstructionSequenceTest::Reg(x, InstructionSequenceTest::kNoValue), 1, 2),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(x, InstructionSequenceTest::kNoValue),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_test_info_() {
    *RegisterAllocatorTest_DiamondWithCallFirstBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3646);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondWithCallFirstBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                611,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                611,
            ),
            unique_ptr_3646::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_DiamondWithCallFirstBlock_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_DiamondWithCallFirstBlock_Test>::internal_new_a497d(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_DiamondWithCallFirstBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DiamondWithCallSecondBlock_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallSecondBlock_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallSecondBlock_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallSecondBlock_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallSecondBlock_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_DiamondWithCallSecondBlock_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_DiamondWithCallSecondBlock_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_DiamondWithCallSecondBlock_Test) -> bool,
}

pub static RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_vtable {
        destroy: RegisterAllocatorTest_DiamondWithCallSecondBlock_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_DiamondWithCallSecondBlock_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_DiamondWithCallSecondBlock_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_DiamondWithCallSecondBlock_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let x = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(InstructionSequenceTest::Reg(x, InstructionSequenceTest::kNoValue), 1, 2),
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(x, InstructionSequenceTest::kNoValue),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_test_info_() {
    *RegisterAllocatorTest_DiamondWithCallSecondBlock_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_9a20_f9a20);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DiamondWithCallSecondBlock".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                631,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                631,
            ),
            __Cr_unique_ptr_9a20_f9a20::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_DiamondWithCallSecondBlock_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_DiamondWithCallSecondBlock_Test>::internal_new_73f73(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_DiamondWithCallSecondBlock_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SingleDeferredBlockSpill_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_SingleDeferredBlockSpill_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_SingleDeferredBlockSpill_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_SingleDeferredBlockSpill_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_SingleDeferredBlockSpill_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_SingleDeferredBlockSpill_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_SingleDeferredBlockSpill_Test),
    pub Setup:
        unsafe fn(*mut RegisterAllocatorTest_SingleDeferredBlockSpill_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_SingleDeferredBlockSpill_Test) -> bool,
}

pub static RegisterAllocatorTest_SingleDeferredBlockSpill_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_SingleDeferredBlockSpill_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_SingleDeferredBlockSpill_Test_vtable {
        destroy: RegisterAllocatorTest_SingleDeferredBlockSpill_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_SingleDeferredBlockSpill_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_SingleDeferredBlockSpill_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_SingleDeferredBlockSpill_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_SingleDeferredBlockSpill_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B0
        let var = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(InstructionSequenceTest::Reg(var, InstructionSequenceTest::kNoValue), 1, 2),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B1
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, true); // B2
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Slot(var, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B3
        InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B4
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(var, 0),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
        let var_def_index: i32 = 1;
        let call_index: i32 = 3;
        // We should have no parallel moves at the "var_def_index" position.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"GetParallelMoveCount(var_def_index, Instruction::START, sequence())".as_ptr(),
                &0,
                &GetParallelMoveCount(
                    var_def_index,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        678,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // The spill should be performed at the position "call_index".
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsParallelMovePresent(
                    call_index,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                    &InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
                    &InstructionSequenceTest::Slot_i32(0, InstructionSequenceTest::kNoRep),
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        682,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsParallelMovePresent(call_index, Instruction::START, sequence(), Reg(0), Slot(0))"
                                    .as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static RegisterAllocatorTest_SingleDeferredBlockSpill_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_SingleDeferredBlockSpill_Test_test_info_() {
    *RegisterAllocatorTest_SingleDeferredBlockSpill_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ec58);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleDeferredBlockSpill".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                651,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                651,
            ),
            unique_ptr_ec58::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<RegisterAllocatorTest_SingleDeferredBlockSpill_Test>>(
                    TestFactoryImpl::<RegisterAllocatorTest_SingleDeferredBlockSpill_Test>::internal_new_b1a39(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_SingleDeferredBlockSpill_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test) -> bool,
}

pub static RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_vtable {
        destroy: RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B0
        let var1 = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(0, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        let var2 = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        let var3 = InstructionSequenceTest::EmitOI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(2, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(InstructionSequenceTest::Reg(var1, 0), 1, 2),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, true); // B1
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-2, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Slot(var1, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(
                5,
                InstructionSequenceTest_TestOperand::new_TestOperandType_i32_MachineRepresentation(
                    InstructionSequenceTest::kImmediate,
                    0,
                    InstructionSequenceTest::kNoRep,
                ),
            ),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B2
        InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B3
        InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(InstructionSequenceTest::Reg(var2, 0), 1, 2),
        );
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, true); // B4
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Slot(var2, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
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
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B5
        InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false); // B6
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(var3, 2),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::FallThrough());
        let def_of_v2: i32 = 2;
        let call_in_b1: i32 = 4;
        let call_in_b4: i32 = 10;
        let end_of_b1: i32 = 5;
        let end_of_b4: i32 = 11;
        let start_of_b6: i32 = 14;
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
        let var3_reg: i32 = 2;
        let var3_slot: i32 = 2;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsParallelMovePresent(
                    def_of_v2,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                    &InstructionSequenceTest::Reg_i32(var3_reg, InstructionSequenceTest::kNoRep),
                    &InstructionSequenceTest::Slot_i32(
                        InstructionSequenceTest::kNoValue,
                        InstructionSequenceTest::kNoRep,
                    ),
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        729,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_4.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(def_of_v2, Instruction::START, sequence(), Reg(var3_reg), Slot())".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsParallelMovePresent(
                    call_in_b1,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                    &InstructionSequenceTest::Reg_i32(var3_reg, InstructionSequenceTest::kNoRep),
                    &InstructionSequenceTest::Slot_i32(var3_slot, InstructionSequenceTest::kNoRep),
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        731,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_8.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(call_in_b1, Instruction::START, sequence(), Reg(var3_reg), Slot(var3_slot))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsParallelMovePresent(
                    end_of_b1,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                    &InstructionSequenceTest::Slot_i32(var3_slot, InstructionSequenceTest::kNoRep),
                    &InstructionSequenceTest::Reg_i32(
                        InstructionSequenceTest::kNoValue,
                        InstructionSequenceTest::kNoRep,
                    ),
                )),
                expected_result: true,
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        733,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_12.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(end_of_b1, Instruction::START, sequence(), Slot(var3_slot), Reg())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsParallelMovePresent(
                    call_in_b4,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                    &InstructionSequenceTest::Reg_i32(var3_reg, InstructionSequenceTest::kNoRep),
                    &InstructionSequenceTest::Slot_i32(var3_slot, InstructionSequenceTest::kNoRep),
                )),
                expected_result: true,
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        736,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_16.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(call_in_b4, Instruction::START, sequence(), Reg(var3_reg), Slot(var3_slot))".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsParallelMovePresent(
                    end_of_b4,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                    &InstructionSequenceTest::Slot_i32(var3_slot, InstructionSequenceTest::kNoRep),
                    &InstructionSequenceTest::Reg_i32(
                        InstructionSequenceTest::kNoValue,
                        InstructionSequenceTest::kNoRep,
                    ),
                )),
                expected_result: true,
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        738,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"IsParallelMovePresent(end_of_b4, Instruction::START, sequence(), Slot(var3_slot), Reg())".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"GetParallelMoveCount(start_of_b6, Instruction::START, sequence())".as_ptr(),
                &0,
                &GetParallelMoveCount(
                    start_of_b6,
                    Instruction::START,
                    InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        741,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
    }
}

pub static RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_test_info_() {
    *RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6b40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ValidMultipleDeferredBlockSpills".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                685,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                685,
            ),
            unique_ptr_6b40::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test,
                >::internal_new_01f65());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_ValidMultipleDeferredBlockSpills_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

pub type ParameterType = i32;
pub mod parameter_type {
    pub const kFixedSlot: i32 = 0;
    pub const kSlot: i32 = 1;
    pub const kRegister: i32 = 2;
    pub const kFixedRegister: i32 = 3;
}

pub static kParameterTypes: rt::Const<[ParameterType; 4]> = rt::Const::new([
    parameter_type::kFixedSlot,
    parameter_type::kSlot,
    parameter_type::kRegister,
    parameter_type::kFixedRegister,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTest {
    pub base_RegisterAllocatorTest: RegisterAllocatorTest,
    pub base_WithParamInterface_tuple_ParameterType_i32: WithParamInterface<tuple_ParameterType_i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTest_vtable {
    pub destroy: unsafe fn(*mut SlotConstraintTest),
    pub delete: unsafe fn(*mut SlotConstraintTest),
    pub SetUp: unsafe fn(*mut SlotConstraintTest),
    pub TearDown: unsafe fn(*mut SlotConstraintTest),
    pub TestBody: unsafe fn(*mut SlotConstraintTest),
    pub Setup: unsafe fn(*mut SlotConstraintTest) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const SlotConstraintTest) -> bool,
}

pub static SlotConstraintTest_VTABLE: rt::Const<(
    rt::VTable<SlotConstraintTest_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_ParameterType_i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SlotConstraintTest_vtable {
            destroy: SlotConstraintTest::dtor,
            delete: |p0| unsafe {
                SlotConstraintTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            DoesRegisterAllocation: |p0| unsafe {
                InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SlotConstraintTest, base_WithParamInterface_tuple_ParameterType_i32) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ParameterType_i32> {
            destroy: |p0| unsafe {
                SlotConstraintTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SlotConstraintTest, base_WithParamInterface_tuple_ParameterType_i32))
                        as *mut SlotConstraintTest,
                )
            },
            delete: |p0| unsafe {
                SlotConstraintTest::dtor(
                    (p0 as *mut u8).sub(offset_of!(SlotConstraintTest, base_WithParamInterface_tuple_ParameterType_i32))
                        as *mut SlotConstraintTest,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(SlotConstraintTest, base_WithParamInterface_tuple_ParameterType_i32))
                        as *mut rt::c_void,
                );
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SlotConstraintTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        (*this).base_WithParamInterface_tuple_ParameterType_i32 =
            WithParamInterface::<tuple_ParameterType_i32>::testing_new_bed13();
        *(this as *mut *const rt::Table) = &raw const SlotConstraintTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_tuple_ParameterType_i32.vptr =
            &raw const SlotConstraintTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<tuple_ParameterType_i32>::testing_dtor_81c3a(
            &raw mut (*this).base_WithParamInterface_tuple_ParameterType_i32,
        );
        RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest);
    }

    pub const kMaxVariant: i32 = 5;

    #[inline]
    pub unsafe fn parameter_type(this: *const Self) -> ParameterType {
        *get_0_ParameterType_i32(WithParamInterface::<tuple_ParameterType_i32>::testing_GetParam_2f15b())
    }

    #[inline]
    pub unsafe fn variant(this: *const Self) -> i32 {
        *get_1_ParameterType_i32(WithParamInterface::<tuple_ParameterType_i32>::testing_GetParam_2f15b())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTest_SlotConstraint_Test {
    pub base: SlotConstraintTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlotConstraintTest_SlotConstraint_Test_vtable {
    pub destroy: unsafe fn(*mut SlotConstraintTest_SlotConstraint_Test),
    pub delete: unsafe fn(*mut SlotConstraintTest_SlotConstraint_Test),
    pub SetUp: unsafe fn(*mut SlotConstraintTest_SlotConstraint_Test),
    pub TearDown: unsafe fn(*mut SlotConstraintTest_SlotConstraint_Test),
    pub TestBody: unsafe fn(*mut SlotConstraintTest_SlotConstraint_Test),
    pub Setup: unsafe fn(*mut SlotConstraintTest_SlotConstraint_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const SlotConstraintTest_SlotConstraint_Test) -> bool,
}

pub static SlotConstraintTest_SlotConstraint_Test_VTABLE: rt::Const<(
    rt::VTable<SlotConstraintTest_SlotConstraint_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<tuple_ParameterType_i32>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SlotConstraintTest_SlotConstraint_Test_vtable {
            destroy: SlotConstraintTest_SlotConstraint_Test::dtor,
            delete: |p0| unsafe {
                SlotConstraintTest_SlotConstraint_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: SlotConstraintTest_SlotConstraint_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            DoesRegisterAllocation: |p0| unsafe {
                InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
            },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            SlotConstraintTest_SlotConstraint_Test,
            base.base_WithParamInterface_tuple_ParameterType_i32
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<tuple_ParameterType_i32> {
            destroy: |p0| unsafe {
                SlotConstraintTest_SlotConstraint_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SlotConstraintTest_SlotConstraint_Test,
                    base.base_WithParamInterface_tuple_ParameterType_i32
                ))
                    as *mut SlotConstraintTest_SlotConstraint_Test)
            },
            delete: |p0| unsafe {
                SlotConstraintTest_SlotConstraint_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    SlotConstraintTest_SlotConstraint_Test,
                    base.base_WithParamInterface_tuple_ParameterType_i32
                ))
                    as *mut SlotConstraintTest_SlotConstraint_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    SlotConstraintTest_SlotConstraint_Test,
                    base.base_WithParamInterface_tuple_ParameterType_i32
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl SlotConstraintTest_SlotConstraint_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<SlotConstraintTest, tuple_ParameterType_i32>::AddTestPattern_TestMetaFactoryBase_tuple_ParameterType_i32_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SlotConstraintTest(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"SlotConstraintTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 770);
                t_2.live()
            }), c"SlotConstraintTest".as_ptr(), c"SlotConstraint".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, tuple_ParameterType_i32>>()) as *mut TestMetaFactory<Self, tuple_ParameterType_i32>, TestMetaFactory::<Self, tuple_ParameterType_i32>::internal_new_6f7eb()) as *mut TestMetaFactoryBase<tuple_ParameterType_i32>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 770);
                t_5.live()
            });
        }
        0
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        SlotConstraintTest::ctor(this as *mut SlotConstraintTest);
        *(this as *mut *const rt::Table) =
            &raw const SlotConstraintTest_SlotConstraint_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_tuple_ParameterType_i32.vptr =
            &raw const SlotConstraintTest_SlotConstraint_Test_VTABLE.0.1.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let mut p_0 = InstructionSequenceTest_VReg::new();
        match SlotConstraintTest::parameter_type(this as *const SlotConstraintTest) {
            parameter_type::kFixedSlot => {
                p_0 = InstructionSequenceTest::Parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
                );
            }
            parameter_type::kSlot => {
                p_0 = InstructionSequenceTest::Parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
                );
            }
            parameter_type::kRegister => {
                p_0 = InstructionSequenceTest::Parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Reg_i32(
                        InstructionSequenceTest::kNoValue,
                        InstructionSequenceTest::kNoRep,
                    ),
                );
            }
            parameter_type::kFixedRegister => {
                p_0 = InstructionSequenceTest::Parameter(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Reg_i32(1, InstructionSequenceTest::kNoRep),
                );
            }
            _ => {}
        }
        match SlotConstraintTest::variant(this as *const SlotConstraintTest) {
            0 => {
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Slot(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest::Reg(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                );
            }
            1 => {
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Slot(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                );
            }
            2 => {
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Reg(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                );
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Slot(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                );
            }
            3 => {
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Slot(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                );
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Reg(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                    InstructionSequenceTest_TestOperand::new(),
                );
            }
            4 => {
                InstructionSequenceTest::EmitI_TestOperand(
                    this as *mut InstructionSequenceTest,
                    InstructionSequenceTest::Slot(p_0, -1),
                    InstructionSequenceTest::Slot(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest::Reg(p_0, InstructionSequenceTest::kNoValue),
                    InstructionSequenceTest::Reg(p_0, 1),
                );
            }
            _ => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static SlotConstraintTest_SlotConstraint_Test_gtest_registering_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_SlotConstraintTest_SlotConstraint_Test_gtest_registering_dummy_() {
    *SlotConstraintTest_SlotConstraint_Test_gtest_registering_dummy_.p() =
        SlotConstraintTest_SlotConstraint_Test::AddToRegistry();
}

impl SlotConstraintTest_SlotConstraint_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { SlotConstraintTest::dtor(this as *mut SlotConstraintTest); }
}

pub unsafe fn gtest_RegisterAllocatorTestSlotConstraintTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<tuple_ParameterType_i32>,
) {
    if AlwaysFalse() {
        let mut t = rt::room!(__Cr_tuple_39ed7<CartesianProductHolder_66c7>);
        {
            rt::temp!(t_2, ParamGenerator<i32>);
            rt::temp!(t_3, ParamGenerator<i32>);
            rt::temp!(t_1, CartesianProductHolder_66c7);
            Combine_b8bc(
                t_1.p(),
                {
                    ValuesIn_ParameterType_4(t_2.p(), kParameterTypes.p());
                    t_2.live()
                },
                {
                    Range_i32(t_3.p(), 0, SlotConstraintTest::kMaxVariant);
                    t_3.live()
                },
            );
            make_tuple_ed63(&raw mut t, t_1.live());
        }
        let _t = rt::guard(&raw mut t);
    }
    internal_DefaultParamName_T_384_a79d7::<tuple_ParameterType_i32>(ret, *info);
}

pub unsafe fn gtest_RegisterAllocatorTestSlotConstraintTest_EvalGenerator_(
    ret: *mut ParamGenerator<tuple_ParameterType_i32>,
) {
    {
        rt::temp!(t_2, ParamGenerator<i32>);
        rt::temp!(t_3, ParamGenerator<i32>);
        rt::temp!(t_1, CartesianProductHolder_66c7);
        Combine_b8bc(
            t_1.p(),
            {
                ValuesIn_ParameterType_4(t_2.p(), kParameterTypes.p());
                t_2.live()
            },
            {
                Range_i32(t_3.p(), 0, SlotConstraintTest::kMaxVariant);
                t_3.live()
            },
        );
        CartesianProductHolder_66c7::to_ParamGenerator_tuple_ParameterType_i32_ParameterType_i32(ret, t_1.live());
    }
}

pub static gtest_RegisterAllocatorTestSlotConstraintTest_dummy_: rt::Global<i32> = rt::Global::zeroed();

pub unsafe fn start_gtest_RegisterAllocatorTestSlotConstraintTest_dummy_() {
    *gtest_RegisterAllocatorTestSlotConstraintTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<SlotConstraintTest, tuple_ParameterType_i32>::AddTestSuiteInstantiation(
            ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_SlotConstraintTest(
                UnitTest::parameterized_test_registry(UnitTest::GetInstance()),
                {
                    <basic_string<i8>>::ctor_0(t_1.p(), c"SlotConstraintTest".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_1.live()
                },
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                <basic_string<i8>>::ctor_0(t_4.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_4.live()
            },
            Some(gtest_RegisterAllocatorTestSlotConstraintTest_EvalGenerator_),
            Some(gtest_RegisterAllocatorTestSlotConstraintTest_EvalGenerateName_),
            c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
            816,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation:
        unsafe fn(*const RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test) -> bool,
}

pub static RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_vtable {
        destroy: RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::SetNumRegs(this as *mut InstructionSequenceTest, 3, 1);
        // B0 (non-deferred): branch selector `c`, value `d` used at the deferred
        // jump, and phi inputs `w0..w2` creating register pressure.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let c = InstructionSequenceTest::Parameter(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let d = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let w0 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let w1 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let w2 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Branch(InstructionSequenceTest::Reg(c, InstructionSequenceTest::kNoValue), 1, 2),
        ); // succs: B1 (deferred), B2
        // B1 (deferred): a call clobbers all registers, defs re-occupy all
        // registers, ending with a jump that uses `d` in a register. The next block
        // in RPO order (B2) is not deferred.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, true);
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        let z0 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let z1 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        let z2 = InstructionSequenceTest::Define(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg_i32(InstructionSequenceTest::kNoValue, InstructionSequenceTest::kNoRep),
        );
        InstructionSequenceTest::EndBlock(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Jump(2, InstructionSequenceTest::Reg(d, InstructionSequenceTest::kNoValue)),
        ); // succ: B3
        // B2 (non-deferred; predecessor B0).
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        InstructionSequenceTest::EmitNop(this as *mut InstructionSequenceTest);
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
        ); // succ: B3
        // B3: merge with phis keeping `z0..z2` live out of B1, and a late use of `d`
        // so that its split child survives past the B2 block boundary.
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let p0 = InstructionSequenceTest_VReg::new_PhiInstruction_ptr(InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            z0,
            w0,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        ));
        let p1 = InstructionSequenceTest_VReg::new_PhiInstruction_ptr(InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            z1,
            w1,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        ));
        let p2 = InstructionSequenceTest_VReg::new_PhiInstruction_ptr(InstructionSequenceTest::Phi_VReg(
            this as *mut InstructionSequenceTest,
            z2,
            w2,
            InstructionSequenceTest_VReg::new(),
            InstructionSequenceTest_VReg::new(),
        ));
        InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Use(d),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Use(p0),
            InstructionSequenceTest::Use(p1),
            InstructionSequenceTest::Use(p2),
            InstructionSequenceTest_TestOperand::new(),
        );
        InstructionSequenceTest::Return(this as *mut InstructionSequenceTest, p0);
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
    }
}

pub static RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_test_info_() {
    *RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c217);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateBlockedRegDeferredClampBelowStart".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                818,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                818,
            ),
            unique_ptr_c217::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test,
                >::internal_new_c833e());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_AllocateBlockedRegDeferredClampBelowStart_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test {
    pub base: RegisterAllocatorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_vtable {
    pub destroy: unsafe fn(*mut RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test),
    pub delete: unsafe fn(*mut RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test),
    pub SetUp: unsafe fn(*mut RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test),
    pub TearDown: unsafe fn(*mut RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test),
    pub TestBody: unsafe fn(*mut RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test),
    pub Setup: unsafe fn(
        *mut RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub DoesRegisterAllocation: unsafe fn(*const RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test) -> bool,
}

pub static RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_VTABLE: rt::Const<(
    rt::VTable<RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_vtable {
        destroy: RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test::dtor,
        delete: |p0| unsafe {
            RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        DoesRegisterAllocation: |p0| unsafe {
            InstructionSequenceTest::DoesRegisterAllocation(p0 as *const InstructionSequenceTest)
        },
    },
},));

impl RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        RegisterAllocatorTest::ctor(this as *mut RegisterAllocatorTest);
        *(this as *mut *const rt::Table) =
            &raw const RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        InstructionSequenceTest::StartBlock(this as *mut InstructionSequenceTest, false);
        let tagged_const = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        InstructionSequence::MarkAsRepresentation(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            machine_representation::kTagged,
            tagged_const.value_,
        );
        let compressed_const = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        InstructionSequence::MarkAsRepresentation(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            machine_representation::kCompressed,
            compressed_const.value_,
        );
        let untagged_const = InstructionSequenceTest::DefineConstant(this as *mut InstructionSequenceTest, 0);
        // First call uses reference constants in registers before any slot
        // constraint; their constant spill slots are not yet initialized here.
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-1, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg(tagged_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Reg(compressed_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        let call1_index = InstructionSequence::LastInstructionIndex(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Second call requires stack slots for all three constants, including
        // duplicate slot inputs for `tagged_const`.
        let mut call2_inputs: [InstructionSequenceTest_TestOperand; 4] = [
            InstructionSequenceTest::Slot(tagged_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Slot(tagged_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Slot(compressed_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Slot(untagged_const, InstructionSequenceTest::kNoValue),
        ];
        InstructionSequenceTest::EmitCall(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-2, InstructionSequenceTest::kNoRep),
            rt::len(&raw const call2_inputs),
            &raw mut call2_inputs as *mut InstructionSequenceTest_TestOperand,
        );
        let call2_index = InstructionSequence::LastInstructionIndex(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Third call uses reference constants in registers rather than slots.
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-3, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Reg(tagged_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Reg(compressed_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        let call3_index = InstructionSequence::LastInstructionIndex(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Fourth call again requires stack slots for both reference constants.
        InstructionSequenceTest::EmitCall_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot_i32(-4, InstructionSequenceTest::kNoRep),
            InstructionSequenceTest::Slot(tagged_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Slot(compressed_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        );
        let call4_index = InstructionSequence::LastInstructionIndex(InstructionSequenceTest::sequence(
            this as *mut InstructionSequenceTest,
        ));
        // Non-call instruction requiring stack slots (e.g. eager deoptimize) has no
        // ReferenceMap; verify slots are assigned without null-dereferencing it.
        let non_call = InstructionSequenceTest::EmitI_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Slot(tagged_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest::Slot(compressed_const, InstructionSequenceTest::kNoValue),
            InstructionSequenceTest_TestOperand::new(),
            InstructionSequenceTest_TestOperand::new(),
        ) as *const Instruction;
        InstructionSequenceTest::Return_TestOperand(
            this as *mut InstructionSequenceTest,
            InstructionSequenceTest::Reg(tagged_const, InstructionSequenceTest::kNoValue),
        );
        InstructionSequenceTest::EndBlock(this as *mut InstructionSequenceTest, InstructionSequenceTest::Last());
        RegisterAllocatorTest::Allocate(this as *mut RegisterAllocatorTest);
        let call1 = InstructionSequence::InstructionAt(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call1_index,
        ) as *const Instruction;
        let call2 = InstructionSequence::InstructionAt(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call2_index,
        ) as *const Instruction;
        let call3 = InstructionSequence::InstructionAt(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call3_index,
        ) as *const Instruction;
        let call4 = InstructionSequence::InstructionAt(
            InstructionSequenceTest::sequence(this as *mut InstructionSequenceTest),
            call4_index,
        ) as *const Instruction;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Instruction::HasReferenceMap(call1)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        904,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call1->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Instruction::HasReferenceMap(call2)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        905,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call2->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Instruction::HasReferenceMap(call3)),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        906,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call3->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Instruction::HasReferenceMap(call4)),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        907,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"call4->HasReferenceMap()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Instruction::HasReferenceMap(non_call)),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        908,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"non_call->HasReferenceMap()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
                return;
            }
        }
        let tagged_slot = *Instruction::InputAt_const(call2, 0);
        let compressed_slot = *Instruction::InputAt_const(call2, 2);
        let untagged_slot = *Instruction::InputAt_const(call2, 3);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::IsStackSlot(&raw const tagged_slot)),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        913,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.IsStackSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_24.live()
                        }),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::IsStackSlot(
                    &raw const compressed_slot,
                )),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        914,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compressed_slot.IsStackSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::IsStackSlot(
                    &raw const untagged_slot,
                )),
                expected_result: true,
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        915,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_32.p(),
                                &raw const gtest_are_.assertion_result,
                                c"untagged_slot.IsStackSlot()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_32.live()
                        }),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
                return;
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::Equals(
                    &raw const tagged_slot,
                    Instruction::InputAt_const(call2, 1),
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        916,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_36.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.Equals(*call2->InputAt(1))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_36.live()
                        }),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::Equals(
                    &raw const tagged_slot,
                    Instruction::InputAt_const(call4, 0),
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        917,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_40.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.Equals(*call4->InputAt(0))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_40.live()
                        }),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::Equals(
                    &raw const compressed_slot,
                    Instruction::InputAt_const(call4, 1),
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        918,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_44.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compressed_slot.Equals(*call4->InputAt(1))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_44.live()
                        }),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::Equals(
                    &raw const tagged_slot,
                    Instruction::InputAt_const(non_call, 0),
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        919,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_48.p(),
                                &raw const gtest_are_.assertion_result,
                                c"tagged_slot.Equals(*non_call->InputAt(0))".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_48.live()
                        }),
                    );
                    AssertHelper::op_assign(t_47.live(), a_46);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(InstructionOperand::Equals(
                    &raw const compressed_slot,
                    Instruction::InputAt_const(non_call, 1),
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
                            __data_: c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                            __size_: 69,
                            _of: std::marker::PhantomData,
                        },
                        920,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_52.p(),
                                &raw const gtest_are_.assertion_result,
                                c"compressed_slot.Equals(*non_call->InputAt(1))".as_ptr(),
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
        let count_in_ref_map = RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda { _empty: 0 };
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call1, tagged_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call1,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_53, Message);
                    rt::temp!(t_55, AssertHelper);
                    Message::ctor(t_53.p());
                    let a_54 = t_53.live() as *const Message;
                    AssertHelper::ctor(
                        t_55.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        928,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_55.live(), a_54);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call1, compressed_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call1,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_56, Message);
                    rt::temp!(t_58, AssertHelper);
                    Message::ctor(t_56.p());
                    let a_57 = t_56.live() as *const Message;
                    AssertHelper::ctor(
                        t_58.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        929,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_58.live(), a_57);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call2, tagged_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call2,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_59, Message);
                    rt::temp!(t_61, AssertHelper);
                    Message::ctor(t_59.p());
                    let a_60 = t_59.live() as *const Message;
                    AssertHelper::ctor(
                        t_61.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        930,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_61.live(), a_60);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call2, compressed_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call2,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_62, Message);
                    rt::temp!(t_64, AssertHelper);
                    Message::ctor(t_62.p());
                    let a_63 = t_62.live() as *const Message;
                    AssertHelper::ctor(
                        t_64.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        931,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_64.live(), a_63);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call2, untagged_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call2,
                    &raw const untagged_slot,
                ),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_65, Message);
                    rt::temp!(t_67, AssertHelper);
                    Message::ctor(t_65.p());
                    let a_66 = t_65.live() as *const Message;
                    AssertHelper::ctor(
                        t_67.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        932,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_67.live(), a_66);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call3, tagged_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call3,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_68, Message);
                    rt::temp!(t_70, AssertHelper);
                    Message::ctor(t_68.p());
                    let a_69 = t_68.live() as *const Message;
                    AssertHelper::ctor(
                        t_70.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        933,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_70.live(), a_69);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"count_in_ref_map(call3, compressed_slot)".as_ptr(),
                &0,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call3,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_71, Message);
                    rt::temp!(t_73, AssertHelper);
                    Message::ctor(t_71.p());
                    let a_72 = t_71.live() as *const Message;
                    AssertHelper::ctor(
                        t_73.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        934,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_73.live(), a_72);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call4, tagged_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call4,
                    &raw const tagged_slot,
                ),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_74, Message);
                    rt::temp!(t_76, AssertHelper);
                    Message::ctor(t_74.p());
                    let a_75 = t_74.live() as *const Message;
                    AssertHelper::ctor(
                        t_76.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        935,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_76.live(), a_75);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_isize(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"count_in_ref_map(call4, compressed_slot)".as_ptr(),
                &1,
                &RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda::call(
                    &raw const count_in_ref_map,
                    call4,
                    &raw const compressed_slot,
                ),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_77, Message);
                    rt::temp!(t_79, AssertHelper);
                    Message::ctor(t_77.p());
                    let a_78 = t_77.live() as *const Message;
                    AssertHelper::ctor(
                        t_79.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                        936,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_79.live(), a_78);
                }
            }
        }
    }
}

pub static RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_test_info_() {
    *RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d996);
        <basic_string<i8>>::ctor_0(t_1.p(), c"RegisterAllocatorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TaggedConstantSlotReferenceMap".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_RegisterAllocatorTest(),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                860,
            ),
            SuiteApiResolver::<RegisterAllocatorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/regalloc/register-allocator-unittest.cc".as_ptr(),
                860,
            ),
            unique_ptr_d996::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test>,
                >(TestFactoryImpl::<
                    RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test,
                >::internal_new_a452d());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { RegisterAllocatorTest::dtor(this as *mut RegisterAllocatorTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl RegisterAllocatorTest_TaggedConstantSlotReferenceMap_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, call: *const Instruction, op: *const InstructionOperand) -> isize {
        let refs = ReferenceMap::reference_operands(Instruction::reference_map(call));
        count_efdd(
            ZoneVector::<InstructionOperand>::begin_const(refs),
            ZoneVector::<InstructionOperand>::end_const(refs),
            op,
        )
    }
}
