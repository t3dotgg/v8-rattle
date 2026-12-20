// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc, test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_014e_8014e, make_unique_T_712, unique_ptr_6297, unique_ptr_8374, unique_ptr_PipelineData,
    unique_ptr_dc73, unique_ptr_e0d9, unique_ptr_e726,
};
use crate::lib::__ostream::basic_ostream::{endl_i8_char_traits_i8, op_shl_i8_array_ref};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr_op_ne_T_T_76893, __tree_const_iterator_8b6e, __tree_const_iterator_9e97,
    __tree_iterator_0c80, __tree_node___value_type_u32_i32_void_ptr, __tree_node_caf4,
};
use crate::lib::__utility::pair::__Cr_make_pair_T_T_525_9be21;
use crate::lib::deque::__Cr_deque_04573;
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::{
    __Cr_op_eq_T_T_70eaf, __Cr_op_ne_T_T_02a41, __Cr_op_ne_T_T_c0603, __map_const_iterator, __map_iterator,
    map_i32_Constant, map_u32_i32,
};
use crate::lib::set::set_i32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::enum_set::EnumSet;
use crate::src::base::flags::Flags;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::base::vector::base_VectorOf_T_256_de741;
use crate::src::codegen::assembler::AssemblerOptions;
use crate::src::codegen::cpu_features::CpuFeature;
use crate::src::codegen::linkage_location::LinkageLocation;
use crate::src::codegen::machine_type::{ElementSizeInBytes, MachineRepresentation, MachineType};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::codegen::reglist_base::RegListBase;
use crate::src::codegen::signature::{Signature, SignatureBuilder_8166, SignatureBuilder_MachineSignature_MachineType};
use crate::src::codegen::tick_counter::TickCounter;
use crate::src::codegen::x64::register_x64::{Register, XMMRegister};
use crate::src::common::globals::{
    branch_hint, kDontAdaptArgumentsSentinel, kInvalidWasmSignatureHash, kNoSourcePosition, kSystemPointerSize,
};
use crate::src::compiler::backend::instruction::{
    Constant, ConstantOperand, DeoptimizationEntry, FrameStateDescriptor, ImmediateOperand, Instruction,
    InstructionBlock, InstructionOperand, InstructionSequence, PhiInstruction, UnallocatedOperand,
    op_shl_InstructionSequence_ref,
};
use crate::src::compiler::backend::instruction_codes::{
    kAVXFloat32Add, kAVXFloat32Cmp, kAVXFloat32Div, kAVXFloat32Mul, kAVXFloat32Sub, kAVXFloat64Add, kAVXFloat64Cmp,
    kAVXFloat64Div, kAVXFloat64Mul, kAVXFloat64Sub, kArchJmp, kArchNop, kArchRet, kArchTruncateDoubleToI,
    kSSEFloat16RawBitsToFloat64, kSSEFloat32Add, kSSEFloat32Cmp, kSSEFloat32Div, kSSEFloat32Max, kSSEFloat32Min,
    kSSEFloat32Mul, kSSEFloat32Round, kSSEFloat32Sqrt, kSSEFloat32Sub, kSSEFloat32ToFloat64, kSSEFloat32ToInt32,
    kSSEFloat32ToInt64, kSSEFloat32ToUint32, kSSEFloat32ToUint64, kSSEFloat64Add, kSSEFloat64Cmp, kSSEFloat64Div,
    kSSEFloat64ExtractHighWord32, kSSEFloat64ExtractLowWord32, kSSEFloat64InsertHighWord32, kSSEFloat64InsertLowWord32,
    kSSEFloat64LoadLowWord32, kSSEFloat64Max, kSSEFloat64Min, kSSEFloat64Mod, kSSEFloat64Mul, kSSEFloat64Round,
    kSSEFloat64SilenceNaN, kSSEFloat64Sqrt, kSSEFloat64Sub, kSSEFloat64ToFloat16RawBits, kSSEFloat64ToFloat32,
    kSSEFloat64ToInt32, kSSEFloat64ToInt64, kSSEFloat64ToUint32, kSSEFloat64ToUint64, kSSEInt32ToFloat32,
    kSSEInt32ToFloat64, kSSEInt64ToFloat32, kSSEInt64ToFloat64, kSSEUint32ToFloat32, kSSEUint32ToFloat64,
    kSSEUint64ToFloat32, kSSEUint64ToFloat64, kX64Add, kX64Add128, kX64Add32, kX64Add64_3, kX64And, kX64And32,
    kX64BitcastDL, kX64BitcastFI, kX64BitcastIF, kX64BitcastLD, kX64Blendvpd, kX64Blendvps, kX64Bswap, kX64Bswap32,
    kX64Cmp, kX64Cmp16, kX64Cmp32, kX64Cmp8, kX64Cvttpd2dq, kX64Cvttps2dq, kX64Dec32, kX64ExtractF128,
    kX64F16x8DemoteF32x4Zero, kX64F16x8DemoteF64x2Zero, kX64F16x8Qfma, kX64F16x8Qfms, kX64F16x8Round,
    kX64F16x8SConvertI16x8, kX64F16x8UConvertI16x8, kX64F32x4DemoteF64x2Zero, kX64F32x4PromoteLowF16x8, kX64F32x4Qfma,
    kX64F32x4Qfms, kX64F32x4Round, kX64F32x4SConvertI32x4, kX64F32x4UConvertI32x4, kX64F32x8Pmax, kX64F32x8Pmin,
    kX64F32x8Qfma, kX64F32x8Qfms, kX64F32x8Round, kX64F32x8SConvertI32x8, kX64F32x8UConvertI32x8,
    kX64F64x2ConvertLowI32x4S, kX64F64x2ConvertLowI32x4U, kX64F64x2PromoteLowF32x4, kX64F64x2Qfma, kX64F64x2Qfms,
    kX64F64x2Round, kX64F64x4Pmax, kX64F64x4Pmin, kX64F64x4Qfma, kX64F64x4Qfms, kX64FAbs, kX64FAdd, kX64FDiv, kX64FEq,
    kX64FExtractLane, kX64FLe, kX64FLt, kX64FMax, kX64FMin, kX64FMul, kX64FNe, kX64FNeg, kX64FReplaceLane, kX64FSplat,
    kX64FSqrt, kX64FSub, kX64Float32Abs, kX64Float32Neg, kX64Float64Abs, kX64Float64Neg, kX64I16x16DotI8x32I7x32S,
    kX64I16x16ExtAddPairwiseI8x32S, kX64I16x16ExtAddPairwiseI8x32U, kX64I16x16ExtMulI8x16S, kX64I16x16ExtMulI8x16U,
    kX64I16x16SConvertI32x8, kX64I16x16SConvertI8x16, kX64I16x16UConvertI32x8, kX64I16x16UConvertI8x16,
    kX64I16x8DotI8x16I7x16S, kX64I16x8ExtAddPairwiseI8x16S, kX64I16x8ExtAddPairwiseI8x16U, kX64I16x8ExtMulHighI8x16S,
    kX64I16x8ExtMulHighI8x16U, kX64I16x8ExtMulLowI8x16S, kX64I16x8ExtMulLowI8x16U, kX64I16x8Q15MulRSatS,
    kX64I16x8RelaxedQ15MulRS, kX64I16x8SConvertF16x8, kX64I16x8SConvertI32x4, kX64I16x8SConvertI8x16High,
    kX64I16x8SConvertI8x16Low, kX64I16x8UConvertF16x8, kX64I16x8UConvertI32x4, kX64I16x8UConvertI8x16High,
    kX64I16x8UConvertI8x16Low, kX64I32X4ShiftZeroExtendI8x16, kX64I32x4DotI16x8S, kX64I32x4DotI8x16I7x16AddS,
    kX64I32x4ExtAddPairwiseI16x8S, kX64I32x4ExtAddPairwiseI16x8U, kX64I32x4ExtMulHighI16x8S, kX64I32x4ExtMulHighI16x8U,
    kX64I32x4ExtMulLowI16x8S, kX64I32x4ExtMulLowI16x8U, kX64I32x4SConvertF32x4, kX64I32x4SConvertI16x8High,
    kX64I32x4SConvertI16x8Low, kX64I32x4TruncF32x4U, kX64I32x4TruncF64x2UZero, kX64I32x4TruncSatF64x2SZero,
    kX64I32x4TruncSatF64x2UZero, kX64I32x4UConvertF32x4, kX64I32x4UConvertI16x8High, kX64I32x4UConvertI16x8Low,
    kX64I32x8DotI16x16S, kX64I32x8DotI8x32I7x32AddS, kX64I32x8ExtAddPairwiseI16x16S, kX64I32x8ExtAddPairwiseI16x16U,
    kX64I32x8ExtMulI16x8S, kX64I32x8ExtMulI16x8U, kX64I32x8SConvertF32x8, kX64I32x8SConvertI16x8, kX64I32x8TruncF32x8U,
    kX64I32x8UConvertF32x8, kX64I32x8UConvertI16x8, kX64I64x2ExtMulHighI32x4S, kX64I64x2ExtMulHighI32x4U,
    kX64I64x2ExtMulLowI32x4S, kX64I64x2ExtMulLowI32x4U, kX64I64x2SConvertI32x4High, kX64I64x2SConvertI32x4Low,
    kX64I64x2UConvertI32x4High, kX64I64x2UConvertI32x4Low, kX64I64x4ExtMulI32x4S, kX64I64x4ExtMulI32x4U,
    kX64I64x4SConvertI32x4, kX64I64x4UConvertI32x4, kX64I8x16Popcnt, kX64I8x16SConvertI16x8, kX64I8x16Shuffle,
    kX64I8x16Swizzle, kX64I8x16UConvertI16x8, kX64I8x32SConvertI16x16, kX64I8x32UConvertI16x16, kX64IAbs, kX64IAdd,
    kX64IAddSatS, kX64IAddSatU, kX64IAllTrue, kX64IBitMask, kX64IEq, kX64IExtractLane, kX64IExtractLaneS, kX64IGeS,
    kX64IGeU, kX64IGtS, kX64IGtU, kX64IMaxS, kX64IMaxU, kX64IMinS, kX64IMinU, kX64IMul, kX64INe, kX64INeg,
    kX64IRoundingAverageU, kX64IShl, kX64IShrS, kX64IShrU, kX64ISplat, kX64ISub, kX64ISubSatS, kX64ISubSatU, kX64Idiv,
    kX64Idiv32, kX64Imul, kX64Imul32, kX64ImulHigh32, kX64ImulWide, kX64Inc32, kX64InsertI128, kX64LFence, kX64Lea,
    kX64Lea32, kX64Lzcnt, kX64Lzcnt32, kX64MFence, kX64Maxpd, kX64Maxph, kX64Maxps, kX64Minpd, kX64Minph, kX64Minps,
    kX64Movb, kX64Movdqu, kX64Movdqu256, kX64Movl, kX64Movq, kX64MovqCompressTagged, kX64MovqDecodeSandboxedPointer,
    kX64MovqDecompressProtected, kX64MovqDecompressTagged, kX64MovqDecompressTaggedSigned,
    kX64MovqEncodeSandboxedPointer, kX64MovqStoreTrustedPointer, kX64Movsd, kX64Movsh, kX64Movss, kX64Movsxbl,
    kX64Movsxbq, kX64Movsxlq, kX64Movsxwl, kX64Movsxwq, kX64Movw, kX64Movzxbl, kX64Movzxbq, kX64Movzxwl, kX64Movzxwq,
    kX64Neg, kX64Neg32, kX64Not, kX64Not32, kX64Or, kX64Or32, kX64Pblendvb, kX64Peek, kX64Pextrb, kX64Pextrw,
    kX64Pinsrb, kX64Pinsrd, kX64Pinsrq, kX64Pinsrw, kX64Poke, kX64Popcnt, kX64Popcnt32, kX64Push, kX64Rol, kX64Rol32,
    kX64Ror, kX64Ror32, kX64S128Const, kX64S128Load16Splat, kX64S128Load16x4S, kX64S128Load16x4U, kX64S128Load32Splat,
    kX64S128Load32x2S, kX64S128Load32x2U, kX64S128Load64Splat, kX64S128Load8Splat, kX64S128Load8x8S, kX64S128Load8x8U,
    kX64S128Store32Lane, kX64S128Store64Lane, kX64S16x8Blend, kX64S16x8Dup, kX64S16x8HalfShuffle1,
    kX64S16x8HalfShuffle2, kX64S16x8UnpackHigh, kX64S16x8UnpackLow, kX64S16x8UnzipHigh, kX64S16x8UnzipLow,
    kX64S256Const, kX64S256Load16Splat, kX64S256Load16x8S, kX64S256Load16x8U, kX64S256Load32Splat, kX64S256Load32x4S,
    kX64S256Load32x4U, kX64S256Load64Splat, kX64S256Load8Splat, kX64S256Load8x16S, kX64S256Load8x16U, kX64S256Load8x8U,
    kX64S32x4Rotate, kX64S32x4Shuffle, kX64S32x4Swizzle, kX64S32x4UnpackHigh, kX64S32x4UnpackLow, kX64S32x8UnpackHigh,
    kX64S32x8UnpackLow, kX64S64x2UnpackHigh, kX64S64x2UnpackLow, kX64S8x16Alignr, kX64S8x16Dup, kX64S8x16TransposeHigh,
    kX64S8x16TransposeLow, kX64S8x16UnpackHigh, kX64S8x16UnpackLow, kX64S8x16UnzipHigh, kX64S8x16UnzipLow,
    kX64S8x2Reverse, kX64S8x4Reverse, kX64S8x8Reverse, kX64SAllOnes, kX64SAnd, kX64SAndNot, kX64SNot, kX64SOr,
    kX64SSelect, kX64SXor, kX64SZero, kX64Sar, kX64Sar32, kX64Shl, kX64Shl32, kX64Shr, kX64Shr32, kX64Shufps, kX64Sub,
    kX64Sub128, kX64Sub32, kX64Test, kX64Test16, kX64Test32, kX64Test8, kX64TraceInstruction, kX64Tzcnt, kX64Tzcnt32,
    kX64Udiv, kX64Udiv32, kX64UmulHigh32, kX64UmulWide, kX64V128AnyTrue, kX64Vpshufd, kX64Word64AtomicAddUint64,
    kX64Word64AtomicAndUint64, kX64Word64AtomicCompareExchangeUint64, kX64Word64AtomicExchangeUint64,
    kX64Word64AtomicOrUint64, kX64Word64AtomicStoreWord64, kX64Word64AtomicSubUint64, kX64Word64AtomicXorUint64,
    kX64Xor, kX64Xor32,
};
use crate::src::compiler::backend::instruction_selector::{
    InstructionSelector, InstructionSelector_EnableScheduling, InstructionSelector_SourcePositionMode,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::frame::Frame;
use crate::src::compiler::frame_states::{FrameStateFunctionInfo, frame_state_type};
use crate::src::compiler::js_heap_broker::JSHeapBroker;
use crate::src::compiler::linkage::{CallDescriptor, Linkage};
use crate::src::compiler::operator::Operator;
use crate::src::compiler::turboshaft::assembler::{AssemblerOpInterface, GraphEmitter_aafa, ReducerBase};
use crate::src::compiler::turboshaft::graph::{Graph, graph_origin, op_shl_Graph_ref};
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV_Float32_f32, ConstOrV_Float64_f64, ConstOrV_Word32_u32, ConstOrV_Word64_usize, OpIndex,
    OptionalOpIndex, V, WordWithBits,
};
use crate::src::compiler::turboshaft::instruction_selection_phase::{PropagateDeferred, TurboshaftSpecialRPONumberer};
use crate::src::compiler::turboshaft::operations::{
    LoadOp_Kind, MakeTupleOp, Operation, OperationT, simd128_binop_op_kind, simd128_shift_op_kind,
    simd128_splat_op_kind, simd128_unary_op_kind,
};
use crate::src::compiler::turboshaft::phase::{PipelineData, turboshaft_pipeline_kind};
use crate::src::compiler::turboshaft::representations::{MemoryRepresentation, RegisterRepresentation};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::compiler::zone_stats::ZoneStats;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::v8_flags;
use crate::src::handles::handles::Handle;
use crate::src::handles::maybe_handles::MaybeHandle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::sandbox::code_entrypoint_tag::kCodeEntrypointTagForTesting;
use crate::src::sandbox::trusted_pointer_tag::kTrustedPointerNullTag;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::x64::turboshaft_instruction_selector_x64_unittest::{
    AddOrSub128, ArchShuffle, BinaryOperation, LoadWithToInt64Extension, MachInst2, MemoryAccess, OverflowBinopOp,
    ShuffleWithZeroInput, SwizzleConstants,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::make_unique_PipelineData_0;
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::Assembler_bf97;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperFloatingPointEQ_f32, CmpHelperLT_usize_usize, CmpHelperNE_Kind_Kind, CmpHelperNE_u32_usize,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_034e;
use crate::test_::unittests::test_utils::{
    TestWithIsolate, TestWithNativeContextAndZone, WithContextMixin, WithDefaultPlatformMixin, WithInternalIsolateMixin,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp, UnitTest, WithParamInterface,
    WithParamInterface_vtable,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_param_test::Values_MachineType_57f7;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    AlwaysFalse, CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_param_util::{
    ParamGenerator, ParameterizedTestSuiteInfo, ParameterizedTestSuiteRegistry, TestMetaFactory, TestMetaFactoryBase,
    TestParamInfo, internal_DefaultParamName_T_384_a79d7, internal_ValueArray_8966d,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};
use rt::offset_of;

impl TurboshaftInstructionSelectorTest {
    pub unsafe fn ctor(this: *mut Self) {
        TestWithNativeContextAndZone::internal_ctor_68185(this as *mut TestWithNativeContextAndZone);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_VTABLE.0.0.slots as *const rt::Table;
        ZoneStats::ctor(
            &raw mut (*this).zone_stats_,
            Zone::allocator(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone)),
        );
        RandomNumberGenerator::ctor_isize(&raw mut (*this).rng_, (*v8_flags.p()).random_seed.to_i32() as isize);
        (*this).isolate_ = WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
            WithDefaultPlatformMixin<Test>,
            0,
        >(this as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>);
        (*this).pipeline_data_ = unique_ptr_PipelineData::new_157();
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_VTABLE.0.0.slots as *const rt::Table;
        unique_ptr_PipelineData::__Cr_dtor_3d289(&raw mut (*this).pipeline_data_);
        ZoneStats::dtor(&raw mut (*this).zone_stats_);
        TestWithNativeContextAndZone::internal_dtor_28ead(this as *mut TestWithNativeContextAndZone);
    }
}

impl TurboshaftInstructionSelectorTest_StreamBuilder {
    pub unsafe fn Build_CpuFeatureSet(
        ret: *mut TurboshaftInstructionSelectorTest_Stream,
        this: *mut Self,
        features: EnumSet<u32>,
        mode: TurboshaftInstructionSelectorTest_StreamBuilderMode,
        source_position_mode: InstructionSelector_SourcePositionMode,
        scheduling_mode: InstructionSelector_EnableScheduling,
    ) {
        if (*v8_flags.p()).trace_turbo.to_bool() {
            {
                rt::temp!(t_1, StdoutStream);
                StdoutStream::ctor(t_1.p());
                op_shl_Graph_ref(
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 43>(
                            t_1.live(),
                            rt::literal(b"=== Graph before instruction selection ===\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    ),
                    Assembler_bf97::output_graph(this as *const Assembler_bf97),
                );
            }
        }
        let node_count =
            Graph::NumberOfOperationsForDebugging(Assembler_bf97::output_graph(this as *const Assembler_bf97)) as usize;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_u32_usize(&raw mut gtest_ar, c"0u".as_ptr(), c"node_count".as_ptr(), &0, &raw const node_count);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        let mut linkage = Linkage::new(Self::call_descriptor(this));
        let graph = Assembler_bf97::output_graph(this as *const Assembler_bf97);
        // Compute special RPO order....
        let mut numberer = TurboshaftSpecialRPONumberer::new(
            graph,
            TestWithNativeContextAndZone::zone((*this).test_ as *mut TestWithNativeContextAndZone),
        );
        let _numberer = rt::guard(&raw mut numberer);
        rt::local!(schedule, ZoneVector<u32>);
        TurboshaftSpecialRPONumberer::ComputeSpecialRPO(schedule, &raw mut numberer);
        Graph::ReorderBlocks(graph, base_VectorOf_T_256_de741::<u32>(schedule));
        // Determine deferred blocks.
        PropagateDeferred(graph);
        // Initialize an instruction sequence.
        let instruction_blocks = InstructionSequence::InstructionBlocksFor(
            TestWithNativeContextAndZone::zone((*this).test_ as *mut TestWithNativeContextAndZone),
            graph,
        );
        let is_wasm = CallDescriptor::IsAnyWasmFunctionCall(Self::call_descriptor(this));
        rt::local!(sequence, InstructionSequence);
        InstructionSequence::ctor(
            sequence,
            if is_wasm {
                std::ptr::null_mut::<Isolate>()
            } else {
                WithInternalIsolateMixin::<WithContextMixin<TestWithIsolate>>::isolate::<
                    WithDefaultPlatformMixin<Test>,
                    0,
                >((*this).test_ as *const WithInternalIsolateMixin<WithContextMixin<TestWithIsolate>>)
            },
            TestWithNativeContextAndZone::zone((*this).test_ as *mut TestWithNativeContextAndZone),
            instruction_blocks,
        );
        let _sequence = rt::guard(sequence);
        let mut tick_counter = TickCounter::new();
        let mut max_unoptimized_frame_height: usize = 0;
        let mut max_pushed_argument_count: usize = 0;
        rt::local!(selector, InstructionSelector);
        InstructionSelector::ForTurboshaft(
            selector,
            TestWithNativeContextAndZone::zone((*this).test_ as *mut TestWithNativeContextAndZone),
            Graph::op_id_count(graph) as usize,
            &raw mut linkage,
            sequence,
            graph,
            std::ptr::null_mut::<Frame>(),
            InstructionSelector::kEnableSwitchJumpTable,
            &raw mut tick_counter,
            std::ptr::null_mut::<JSHeapBroker>(),
            &raw mut max_unoptimized_frame_height,
            &raw mut max_pushed_argument_count,
            source_position_mode,
            features,
            scheduling_mode,
            if is_wasm {
                InstructionSelector::kDisableRootsRelativeAddressing
            } else {
                InstructionSelector::kEnableRootsRelativeAddressing
            },
            InstructionSelector::kDisableTraceTurboJson,
            InstructionSelector::kNoDeterministicNan,
        );
        let _selector = rt::guard(selector);
        InstructionSelector::SelectInstructions(selector);
        if (*v8_flags.p()).trace_turbo.to_bool() {
            {
                rt::temp!(t_5, StdoutStream);
                StdoutStream::ctor(t_5.p());
                op_shl_InstructionSequence_ref(
                    ostream::__Cr_op_shl_fn_54236(
                        op_shl_i8_array_ref::<StdoutStream, 50>(
                            t_5.live(),
                            rt::literal(b"=== Code sequence after instruction selection ===\0"),
                        ) as *mut ostream,
                        Some(endl_i8_char_traits_i8),
                    ),
                    sequence,
                );
            }
        }
        TurboshaftInstructionSelectorTest_Stream::ctor(ret);
        let _s = rt::guard(ret);
        {
            rt::temp!(t_6, map_u32_i32);
            InstructionSelector::GetVirtualRegistersForTesting(t_6.p(), selector);
            map_u32_i32::__Cr_op_assign_T_704eb(&raw mut (*ret).virtual_registers_, t_6.live());
        }
        (*ret).instruction_blocks_ = instruction_blocks;
        // Map virtual registers.
        for instr in rt::values(InstructionSequence::begin(sequence), InstructionSequence::end(sequence)) {
            if Instruction::opcode(instr) < 0 {
                continue;
            }
            if mode == TurboshaftInstructionSelectorTest::kTargetInstructions {
                match Instruction::arch_opcode(instr) {
                    kX64F64x2PromoteLowF32x4 => {}
                    kX64Movb => {}
                    kX64Movdqu => {}
                    kX64Movl => {}
                    kX64Movq => {}
                    kX64Movsd => {}
                    kX64Movss => {}
                    kX64Movsh => {}
                    kX64Movsxbl => {}
                    kX64Movsxbq => {}
                    kX64Movsxlq => {}
                    kX64Movsxwl => {}
                    kX64Movsxwq => {}
                    kX64Movw => {}
                    kX64Movzxbl => {}
                    kX64Movzxbq => {}
                    kX64Movzxwl => {}
                    kX64Movzxwq => {}
                    kX64Pextrb => {}
                    kX64Pextrw => {}
                    kX64Pinsrb => {}
                    kX64Pinsrd => {}
                    kX64Pinsrq => {}
                    kX64Pinsrw => {}
                    kX64S128Load16Splat => {}
                    kX64S128Load16x4S => {}
                    kX64S128Load16x4U => {}
                    kX64S128Load32Splat => {}
                    kX64S128Load32x2S => {}
                    kX64S128Load32x2U => {}
                    kX64S128Load64Splat => {}
                    kX64S128Load8Splat => {}
                    kX64S128Load8x8S => {}
                    kX64S128Load8x8U => {}
                    kX64S128Store32Lane => {}
                    kX64S128Store64Lane => {}
                    kX64Word64AtomicStoreWord64 => {}
                    kX64Word64AtomicAddUint64 => {}
                    kX64Word64AtomicSubUint64 => {}
                    kX64Word64AtomicAndUint64 => {}
                    kX64Word64AtomicOrUint64 => {}
                    kX64Word64AtomicXorUint64 => {}
                    kX64Word64AtomicExchangeUint64 => {}
                    kX64Word64AtomicCompareExchangeUint64 => {}
                    kX64Movdqu256 => {}
                    kX64MovqDecompressTaggedSigned => {}
                    kX64MovqDecompressTagged => {}
                    kX64MovqCompressTagged => {}
                    kX64MovqDecompressProtected => {}
                    kX64S256Load8Splat => {}
                    kX64S256Load16Splat => {}
                    kX64S256Load32Splat => {}
                    kX64S256Load64Splat => {}
                    kX64S256Load8x16S => {}
                    kX64S256Load8x16U => {}
                    kX64S256Load8x8U => {}
                    kX64S256Load16x8S => {}
                    kX64S256Load16x8U => {}
                    kX64S256Load32x4S => {}
                    kX64S256Load32x4U => {}
                    kSSEFloat32Add => {}
                    kSSEFloat32Sub => {}
                    kSSEFloat32Mul => {}
                    kSSEFloat32Div => {}
                    kSSEFloat64Add => {}
                    kSSEFloat64Sub => {}
                    kSSEFloat64Mul => {}
                    kSSEFloat64Div => {}
                    kAVXFloat32Add => {}
                    kAVXFloat32Sub => {}
                    kAVXFloat32Mul => {}
                    kAVXFloat32Div => {}
                    kAVXFloat64Add => {}
                    kAVXFloat64Sub => {}
                    kAVXFloat64Mul => {}
                    kAVXFloat64Div => {}
                    kX64Add => {}
                    kX64Add64_3 => {}
                    kX64Add128 => {}
                    kX64Add32 => {}
                    kX64Sub128 => {}
                    kX64And => {}
                    kX64And32 => {}
                    kX64Cmp => {}
                    kX64Cmp32 => {}
                    kX64Cmp16 => {}
                    kX64Cmp8 => {}
                    kX64Test => {}
                    kX64Test32 => {}
                    kX64Test16 => {}
                    kX64Test8 => {}
                    kX64Or => {}
                    kX64Or32 => {}
                    kX64Xor => {}
                    kX64Xor32 => {}
                    kX64Sub => {}
                    kX64Sub32 => {}
                    kX64Imul => {}
                    kX64ImulWide => {}
                    kX64UmulWide => {}
                    kX64Imul32 => {}
                    kX64ImulHigh32 => {}
                    kX64UmulHigh32 => {}
                    kX64Idiv => {}
                    kX64Idiv32 => {}
                    kX64Udiv => {}
                    kX64Udiv32 => {}
                    kX64Not => {}
                    kX64Not32 => {}
                    kX64Neg => {}
                    kX64Neg32 => {}
                    kX64Shl => {}
                    kX64Shl32 => {}
                    kX64Shr => {}
                    kX64Shr32 => {}
                    kX64Sar => {}
                    kX64Sar32 => {}
                    kX64Rol => {}
                    kX64Rol32 => {}
                    kX64Ror => {}
                    kX64Ror32 => {}
                    kX64Lzcnt => {}
                    kX64Lzcnt32 => {}
                    kX64Tzcnt => {}
                    kX64Tzcnt32 => {}
                    kX64Popcnt => {}
                    kX64Popcnt32 => {}
                    kX64Bswap => {}
                    kX64Bswap32 => {}
                    kX64MFence => {}
                    kX64LFence => {}
                    kSSEFloat32Cmp => {}
                    kSSEFloat32Sqrt => {}
                    kSSEFloat32ToFloat64 => {}
                    kSSEFloat32ToInt32 => {}
                    kSSEFloat32ToUint32 => {}
                    kSSEFloat32Round => {}
                    kSSEFloat64Cmp => {}
                    kSSEFloat64Mod => {}
                    kSSEFloat64Sqrt => {}
                    kSSEFloat64Round => {}
                    kSSEFloat32Max => {}
                    kSSEFloat64Max => {}
                    kSSEFloat32Min => {}
                    kSSEFloat64Min => {}
                    kSSEFloat64ToFloat32 => {}
                    kSSEFloat64ToFloat16RawBits => {}
                    kSSEFloat16RawBitsToFloat64 => {}
                    kSSEFloat64ToInt32 => {}
                    kSSEFloat64ToUint32 => {}
                    kSSEFloat32ToInt64 => {}
                    kSSEFloat64ToInt64 => {}
                    kSSEFloat32ToUint64 => {}
                    kSSEFloat64ToUint64 => {}
                    kSSEInt32ToFloat64 => {}
                    kSSEInt32ToFloat32 => {}
                    kSSEInt64ToFloat32 => {}
                    kSSEInt64ToFloat64 => {}
                    kSSEUint64ToFloat32 => {}
                    kSSEUint64ToFloat64 => {}
                    kSSEUint32ToFloat64 => {}
                    kSSEUint32ToFloat32 => {}
                    kSSEFloat64ExtractLowWord32 => {}
                    kSSEFloat64ExtractHighWord32 => {}
                    kSSEFloat64InsertLowWord32 => {}
                    kSSEFloat64InsertHighWord32 => {}
                    kSSEFloat64LoadLowWord32 => {}
                    kSSEFloat64SilenceNaN => {}
                    kAVXFloat32Cmp => {}
                    kAVXFloat64Cmp => {}
                    kX64Float64Abs => {}
                    kX64Float64Neg => {}
                    kX64Float32Abs => {}
                    kX64Float32Neg => {}
                    kX64MovqStoreTrustedPointer => {}
                    kX64MovqEncodeSandboxedPointer => {}
                    kX64MovqDecodeSandboxedPointer => {}
                    kX64BitcastFI => {}
                    kX64BitcastDL => {}
                    kX64BitcastIF => {}
                    kX64BitcastLD => {}
                    kX64Lea32 => {}
                    kX64Lea => {}
                    kX64Dec32 => {}
                    kX64Inc32 => {}
                    kX64Push => {}
                    kX64Poke => {}
                    kX64Peek => {}
                    kX64Cvttps2dq => {}
                    kX64Cvttpd2dq => {}
                    kX64I32x4TruncF64x2UZero => {}
                    kX64I32x4TruncF32x4U => {}
                    kX64I32x8TruncF32x8U => {}
                    kX64FSplat => {}
                    kX64FExtractLane => {}
                    kX64FReplaceLane => {}
                    kX64FAbs => {}
                    kX64FNeg => {}
                    kX64FSqrt => {}
                    kX64FAdd => {}
                    kX64FSub => {}
                    kX64FMul => {}
                    kX64FDiv => {}
                    kX64FMin => {}
                    kX64FMax => {}
                    kX64FEq => {}
                    kX64FNe => {}
                    kX64FLt => {}
                    kX64FLe => {}
                    kX64F64x2Qfma => {}
                    kX64F64x2Qfms => {}
                    kX64Minpd => {}
                    kX64Maxpd => {}
                    kX64F64x2Round => {}
                    kX64F64x2ConvertLowI32x4S => {}
                    kX64F64x2ConvertLowI32x4U => {}
                    kX64F32x4SConvertI32x4 => {}
                    kX64F32x8SConvertI32x8 => {}
                    kX64F32x4UConvertI32x4 => {}
                    kX64F32x8UConvertI32x8 => {}
                    kX64F32x4Qfma => {}
                    kX64F32x4Qfms => {}
                    kX64Minps => {}
                    kX64Maxps => {}
                    kX64F32x4Round => {}
                    kX64F32x4DemoteF64x2Zero => {}
                    kX64F16x8Round => {}
                    kX64I16x8SConvertF16x8 => {}
                    kX64I16x8UConvertF16x8 => {}
                    kX64F16x8SConvertI16x8 => {}
                    kX64F16x8UConvertI16x8 => {}
                    kX64F16x8DemoteF32x4Zero => {}
                    kX64F16x8DemoteF64x2Zero => {}
                    kX64F32x4PromoteLowF16x8 => {}
                    kX64F16x8Qfma => {}
                    kX64F16x8Qfms => {}
                    kX64Minph => {}
                    kX64Maxph => {}
                    kX64ISplat => {}
                    kX64IExtractLane => {}
                    kX64IAbs => {}
                    kX64INeg => {}
                    kX64IBitMask => {}
                    kX64IShl => {}
                    kX64IShrS => {}
                    kX64IAdd => {}
                    kX64ISub => {}
                    kX64IMul => {}
                    kX64IEq => {}
                    kX64IGtS => {}
                    kX64IGeS => {}
                    kX64INe => {}
                    kX64IShrU => {}
                    kX64I64x2ExtMulLowI32x4S => {}
                    kX64I64x2ExtMulHighI32x4S => {}
                    kX64I64x2ExtMulLowI32x4U => {}
                    kX64I64x2ExtMulHighI32x4U => {}
                    kX64I64x2SConvertI32x4Low => {}
                    kX64I64x2SConvertI32x4High => {}
                    kX64I64x4SConvertI32x4 => {}
                    kX64I64x2UConvertI32x4Low => {}
                    kX64I64x2UConvertI32x4High => {}
                    kX64I64x4UConvertI32x4 => {}
                    kX64I32x4SConvertF32x4 => {}
                    kX64I32x8SConvertF32x8 => {}
                    kX64I32x4SConvertI16x8Low => {}
                    kX64I32x4SConvertI16x8High => {}
                    kX64I32x8SConvertI16x8 => {}
                    kX64IMinS => {}
                    kX64IMaxS => {}
                    kX64I32x4UConvertF32x4 => {}
                    kX64I32x8UConvertF32x8 => {}
                    kX64I32x4UConvertI16x8Low => {}
                    kX64I32x4UConvertI16x8High => {}
                    kX64I32x8UConvertI16x8 => {}
                    kX64IMinU => {}
                    kX64IMaxU => {}
                    kX64IGtU => {}
                    kX64IGeU => {}
                    kX64I32x4DotI16x8S => {}
                    kX64I32x8DotI16x16S => {}
                    kX64I32x4DotI8x16I7x16AddS => {}
                    kX64I32x4ExtMulLowI16x8S => {}
                    kX64I32x4ExtMulHighI16x8S => {}
                    kX64I32x4ExtMulLowI16x8U => {}
                    kX64I32x4ExtMulHighI16x8U => {}
                    kX64I32x4ExtAddPairwiseI16x8S => {}
                    kX64I32x8ExtAddPairwiseI16x16S => {}
                    kX64I32x4ExtAddPairwiseI16x8U => {}
                    kX64I32x8ExtAddPairwiseI16x16U => {}
                    kX64I32x4TruncSatF64x2SZero => {}
                    kX64I32x4TruncSatF64x2UZero => {}
                    kX64I32X4ShiftZeroExtendI8x16 => {}
                    kX64IExtractLaneS => {}
                    kX64I16x8SConvertI8x16Low => {}
                    kX64I16x8SConvertI8x16High => {}
                    kX64I16x16SConvertI8x16 => {}
                    kX64I16x8SConvertI32x4 => {}
                    kX64I16x16SConvertI32x8 => {}
                    kX64IAddSatS => {}
                    kX64ISubSatS => {}
                    kX64I16x8UConvertI8x16Low => {}
                    kX64I16x8UConvertI8x16High => {}
                    kX64I16x16UConvertI8x16 => {}
                    kX64I16x8UConvertI32x4 => {}
                    kX64I16x16UConvertI32x8 => {}
                    kX64IAddSatU => {}
                    kX64ISubSatU => {}
                    kX64IRoundingAverageU => {}
                    kX64I16x8ExtMulLowI8x16S => {}
                    kX64I16x8ExtMulHighI8x16S => {}
                    kX64I16x8ExtMulLowI8x16U => {}
                    kX64I16x8ExtMulHighI8x16U => {}
                    kX64I16x8ExtAddPairwiseI8x16S => {}
                    kX64I16x16ExtAddPairwiseI8x32S => {}
                    kX64I16x8ExtAddPairwiseI8x16U => {}
                    kX64I16x16ExtAddPairwiseI8x32U => {}
                    kX64I16x8Q15MulRSatS => {}
                    kX64I16x8RelaxedQ15MulRS => {}
                    kX64I16x8DotI8x16I7x16S => {}
                    kX64I8x16SConvertI16x8 => {}
                    kX64I8x32SConvertI16x16 => {}
                    kX64I8x16UConvertI16x8 => {}
                    kX64I8x32UConvertI16x16 => {}
                    kX64S128Const => {}
                    kX64S256Const => {}
                    kX64SZero => {}
                    kX64SAllOnes => {}
                    kX64SNot => {}
                    kX64SAnd => {}
                    kX64SOr => {}
                    kX64SXor => {}
                    kX64SSelect => {}
                    kX64SAndNot => {}
                    kX64I8x16Swizzle => {}
                    kX64I8x16Shuffle => {}
                    kX64Vpshufd => {}
                    kX64I8x16Popcnt => {}
                    kX64Shufps => {}
                    kX64S32x4Rotate => {}
                    kX64S32x4Swizzle => {}
                    kX64S32x4Shuffle => {}
                    kX64S16x8Blend => {}
                    kX64S16x8HalfShuffle1 => {}
                    kX64S16x8HalfShuffle2 => {}
                    kX64S8x16Alignr => {}
                    kX64S16x8Dup => {}
                    kX64S8x16Dup => {}
                    kX64S16x8UnzipHigh => {}
                    kX64S16x8UnzipLow => {}
                    kX64S8x16UnzipHigh => {}
                    kX64S8x16UnzipLow => {}
                    kX64S64x2UnpackHigh => {}
                    kX64S32x4UnpackHigh => {}
                    kX64S16x8UnpackHigh => {}
                    kX64S8x16UnpackHigh => {}
                    kX64S32x8UnpackHigh => {}
                    kX64S64x2UnpackLow => {}
                    kX64S32x4UnpackLow => {}
                    kX64S16x8UnpackLow => {}
                    kX64S8x16UnpackLow => {}
                    kX64S32x8UnpackLow => {}
                    kX64S8x16TransposeLow => {}
                    kX64S8x16TransposeHigh => {}
                    kX64S8x8Reverse => {}
                    kX64S8x4Reverse => {}
                    kX64S8x2Reverse => {}
                    kX64V128AnyTrue => {}
                    kX64IAllTrue => {}
                    kX64Blendvpd => {}
                    kX64Blendvps => {}
                    kX64Pblendvb => {}
                    kX64I64x4ExtMulI32x4S => {}
                    kX64I64x4ExtMulI32x4U => {}
                    kX64I32x8ExtMulI16x8S => {}
                    kX64I32x8ExtMulI16x8U => {}
                    kX64I16x16ExtMulI8x16S => {}
                    kX64I16x16ExtMulI8x16U => {}
                    kX64TraceInstruction => {}
                    kX64F32x8Pmin => {}
                    kX64F32x8Pmax => {}
                    kX64F64x4Pmin => {}
                    kX64F64x4Pmax => {}
                    kX64ExtractF128 => {}
                    kX64F32x8Qfma => {}
                    kX64F32x8Qfms => {}
                    kX64F64x4Qfma => {}
                    kX64F64x4Qfms => {}
                    kX64InsertI128 => {}
                    kX64I32x8DotI8x32I7x32AddS => {}
                    kX64I16x16DotI8x32I7x32S => {}
                    kX64F32x8Round => {}
                    _ => continue,
                }
            }
            if mode == TurboshaftInstructionSelectorTest::kAllExceptNopInstructions
                && Instruction::arch_opcode(instr) == kArchNop
            {
                continue;
            }
            let mut i: usize = 0;
            while i < Instruction::OutputCount(instr) {
                let output = Instruction::OutputAt(instr, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperNE_Kind_Kind(
                        &raw mut gtest_ar,
                        c"InstructionOperand::IMMEDIATE".as_ptr(),
                        c"output->kind()".as_ptr(),
                        &InstructionOperand::IMMEDIATE,
                        &(*output).kind(),
                    );
                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_7, Message);
                            rt::temp!(t_9, AssertHelper);
                            Message::ctor(t_7.p());
                            let a_8 = t_7.live() as *const Message;
                            AssertHelper::ctor(
                                t_9.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                103,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                if (*output).IsConstant() {
                    let vreg =
                        (*ConstantOperand::compiler_cast_InstructionOperand_ptr_50454(output)).virtual_register();
                    let a_11 = InstructionSequence::GetConstant(sequence, vreg);
                    map_i32_Constant::insert_pair_i32_Constant_0(
                        &raw mut (*ret).constants_,
                        &mut __Cr_make_pair_T_T_525_9be21::<i32, Constant>(vreg, a_11),
                    );
                }
                i += 1;
            }
            let mut i: usize = 0;
            while i < Instruction::InputCount(instr) {
                let input = Instruction::InputAt(instr, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperNE_Kind_Kind(
                        &raw mut gtest_ar,
                        c"InstructionOperand::CONSTANT".as_ptr(),
                        c"input->kind()".as_ptr(),
                        &InstructionOperand::CONSTANT,
                        &(*input).kind(),
                    );
                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_12, Message);
                            rt::temp!(t_14, AssertHelper);
                            Message::ctor(t_12.p());
                            let a_13 = t_12.live() as *const Message;
                            AssertHelper::ctor(
                                t_14.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                                111,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_14.live(), a_13);
                        }
                    }
                }
                if (*input).IsImmediate() {
                    let imm = ImmediateOperand::compiler_cast_InstructionOperand_ptr_f8844(input);
                    if (*imm).type_() == ImmediateOperand::INDEXED_IMM {
                        let index = (*imm).indexed_value();
                        let a_16 = InstructionSequence::GetImmediate(sequence, imm);
                        map_i32_Constant::insert_pair_i32_Constant_0(
                            &raw mut (*ret).immediates_,
                            &mut __Cr_make_pair_T_T_525_9be21::<i32, Constant>(index, a_16),
                        );
                    }
                }
                i += 1;
            }
            __Cr_deque_04573::<*mut Instruction>::__Cr_push_back_T_8d4f9::<64>(
                &raw mut (*ret).instructions_,
                &raw const instr,
            );
        }
        let mut begin_2 =
            map_u32_i32::begin::<__tree_node___value_type_u32_i32_void_ptr>(&raw mut (*ret).virtual_registers_);
        let end_2 = map_u32_i32::end::<__tree_node___value_type_u32_i32_void_ptr>(&raw mut (*ret).virtual_registers_);
        while __Cr_op_ne_T_T_c0603::<u32, i32, __tree_node___value_type_u32_i32_void_ptr>(begin_2, end_2) {
            let mut i = *__map_iterator::<__tree_iterator_0c80>::__Cr_op_deref_const_a5d6b(&raw const begin_2);
            let virtual_register = i.second;
            if InstructionSequence::IsFP(sequence, virtual_register) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(InstructionSequence::IsReference(
                            sequence,
                            virtual_register,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_17, Message);
                            rt::temp!(t_20, basic_string<i8>);
                            rt::temp!(t_19, AssertHelper);
                            Message::ctor(t_17.p());
                            let a_18 = t_17.live() as *const Message;
                            AssertHelper::ctor_string_view(t_19.p(), TestPartResult::kNonFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), __size_: 81, _of: std::marker::PhantomData }, 126, <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_20.p(), &raw const gtest_are_.assertion_result, c"sequence.IsReference(virtual_register)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_20.live()
                            }));
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                    }
                }
                set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut (*ret).doubles_, &raw const virtual_register);
            }
            if InstructionSequence::IsReference(sequence, virtual_register) {
                {
                    let mut gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::new_bool_0(InstructionSequence::IsFP(
                            sequence,
                            virtual_register,
                        )),
                        expected_result: false,
                    };
                    let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                        {
                            rt::temp!(t_21, Message);
                            rt::temp!(t_24, basic_string<i8>);
                            rt::temp!(t_23, AssertHelper);
                            Message::ctor(t_21.p());
                            let a_22 = t_21.live() as *const Message;
                            AssertHelper::ctor_string_view(t_23.p(), TestPartResult::kNonFatalFailure, basic_string_view::<i8, char_traits_i8> { __data_: c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), __size_: 81, _of: std::marker::PhantomData }, 130, <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(t_24.p(), &raw const gtest_are_.assertion_result, c"sequence.IsFP(virtual_register)".as_ptr(), c"true".as_ptr(), c"false".as_ptr());
                                t_24.live()
                            }));
                            AssertHelper::op_assign(t_23.live(), a_22);
                        }
                    }
                }
                set_i32::__Cr_insert_i32_ref_4ba5f(&raw mut (*ret).references_, &raw const virtual_register);
            }
            __map_iterator::<__tree_iterator_0c80>::op_inc(&raw mut begin_2);
        }
        let mut i: i32 = 0;
        while i < InstructionSequence::GetDeoptimizationEntryCount(sequence) {
            __Cr_deque_04573::<*mut FrameStateDescriptor>::__Cr_push_back_T_c3cdb::<64>(
                &raw mut (*ret).deoptimization_entries_,
                &mut DeoptimizationEntry::descriptor(InstructionSequence::GetDeoptimizationEntry(sequence, i)),
            );
            i += 1;
        }
        core::mem::forget(_s);
    }
}

impl TurboshaftInstructionSelectorTest_Stream {
    pub unsafe fn ToVreg(this: *const Self, index: OpIndex) -> i32 {
        let i = map_u32_i32::__Cr_find_u32_ref_const_50df9(&raw const (*this).virtual_registers_, &index.id());
        rt::check!(
            __Cr_op_ne_T_T_02a41::<u32, i32, __tree_node___value_type_u32_i32_void_ptr>(
                i,
                map_u32_i32::end_const::<__tree_node___value_type_u32_i32_void_ptr>(
                    &raw const (*this).virtual_registers_
                )
            ),
            V8_Fatal,
            c"i != virtual_registers_.end()"
        );
        (*__map_const_iterator::<__tree_const_iterator_9e97>::__Cr_op_arrow_const_58c93(&raw const i)).second
    }

    pub unsafe fn IsFixed(this: *const Self, operand: *const InstructionOperand, reg: Register) -> bool {
        if !(*operand).IsUnallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(operand);
        if !(*unallocated).HasFixedRegisterPolicy() {
            return false;
        }
        (*unallocated).fixed_register_index() == reg.base.code() as i32
    }

    pub unsafe fn IsSameAsFirst(this: *const Self, operand: *const InstructionOperand) -> bool {
        if !(*operand).IsUnallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(operand);
        (*unallocated).HasSameAsInputPolicy()
    }

    pub unsafe fn IsSameAsInput(this: *const Self, operand: *const InstructionOperand, input_index: i32) -> bool {
        if !(*operand).IsUnallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(operand);
        (*unallocated).HasSameAsInputPolicy() && (*unallocated).input_index() == input_index
    }

    pub unsafe fn IsUsedAtStart(this: *const Self, operand: *const InstructionOperand) -> bool {
        if !(*operand).IsUnallocated() {
            return false;
        }
        let unallocated = UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(operand);
        (*unallocated).IsUsedAtStart()
    }
}

impl TurboshaftInstructionSelectorTest_StreamBuilder {
    pub unsafe fn GetFrameStateFunctionInfo(
        this: *mut Self,
        parameter_count: u16,
        local_count: i32,
    ) -> *const FrameStateFunctionInfo {
        let max_arguments: u16 = 0;
        Zone::internal_New_T_102_41a51::<FrameStateFunctionInfo>(
            TestWithNativeContextAndZone::zone((*this).test_ as *mut TestWithNativeContextAndZone),
            FrameStateFunctionInfo::new(
                frame_state_type::kUnoptimizedFunction,
                parameter_count,
                max_arguments,
                local_count,
                Handle::<SharedFunctionInfo>::new(),
                MaybeHandle::<BytecodeArray>::new_T_39::<BytecodeArray>(Handle::<BytecodeArray>::new()),
                0,
                u32::MAX,
            ),
        )
    }
}

// -----------------------------------------------------------------------------
// Return.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test {
    pub base: TurboshaftInstructionSelectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_vtable {
        destroy: TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest) },
        TearDown: |p0| unsafe {
            TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        TestBody: TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let kValue: f32 = 4.2;
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::ctor(
            m,
            this as *mut TurboshaftInstructionSelectorTest,
            MachineType::Float32(),
        );
        let _m = rt::guard(m);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32Constant_f32_813c5(
                &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
                kValue,
            )
            .base,
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s.size()".as_ptr(),
                &2,
                &TurboshaftInstructionSelectorTest_Stream::size(s),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &kArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"InstructionOperand::CONSTANT".as_ptr(),
                c"s[0]->OutputAt(0)->kind()".as_ptr(),
                &InstructionOperand::CONSTANT,
                &(*Instruction::OutputAt_const(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0), 0)).kind(),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        196,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f32(
                &raw mut gtest_ar,
                c"kValue".as_ptr(),
                c"s.ToFloat32(s[0]->OutputAt(0))".as_ptr(),
                kValue,
                TurboshaftInstructionSelectorTest_Stream::ToFloat32(
                    s,
                    Instruction::OutputAt_const(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0), 0),
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &kArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        198,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &2,
                &Instruction::InputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Return.
    }
}

pub static TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_test_info_() {
    *TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_014e_8014e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnFloat32Constant".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    189,
                );
                t_2.live()
            },
            GetTypeId_034e(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                189,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                189,
            ),
            __Cr_unique_ptr_014e_8014e::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test>,
                >(TestFactoryImpl::<
                    TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test,
                >::internal_new_b91b7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTest_ReturnFloat32Constant_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReturnParameter_Test {
    pub base: TurboshaftInstructionSelectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReturnParameter_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnParameter_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnParameter_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnParameter_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnParameter_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnParameter_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftInstructionSelectorTest_ReturnParameter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorTest_ReturnParameter_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTest_ReturnParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTest_ReturnParameter_Test_vtable {
        destroy: TurboshaftInstructionSelectorTest_ReturnParameter_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest_ReturnParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest) },
        TearDown: |p0| unsafe {
            TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        TestBody: TurboshaftInstructionSelectorTest_ReturnParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftInstructionSelectorTest_ReturnParameter_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_92d4d(m, this as *mut TurboshaftInstructionSelectorTest, MachineType::Int32(), MachineType::Int32());
        let _m = rt::guard(m);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 0),
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s.size()".as_ptr(),
                &2,
                &TurboshaftInstructionSelectorTest_Stream::size(s),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &kArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[0]->OutputCount()".as_ptr(),
                &1,
                &Instruction::OutputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &kArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &2,
                &Instruction::InputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        210,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_ReturnParameter_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftInstructionSelectorTest_ReturnParameter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorTest_ReturnParameter_Test_test_info_() {
    *TurboshaftInstructionSelectorTest_ReturnParameter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6297);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    202,
                );
                t_2.live()
            },
            GetTypeId_034e(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                202,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                202,
            ),
            unique_ptr_6297::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TurboshaftInstructionSelectorTest_ReturnParameter_Test>>(TestFactoryImpl::<TurboshaftInstructionSelectorTest_ReturnParameter_Test>::internal_new_9e5e163ad5b68f37());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTest_ReturnParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReturnZero_Test {
    pub base: TurboshaftInstructionSelectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReturnZero_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnZero_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnZero_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnZero_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnZero_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnZero_Test),
    pub Setup:
        unsafe fn(*mut TurboshaftInstructionSelectorTest_ReturnZero_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorTest_ReturnZero_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTest_ReturnZero_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTest_ReturnZero_Test_vtable {
        destroy: TurboshaftInstructionSelectorTest_ReturnZero_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest_ReturnZero_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest) },
        TearDown: |p0| unsafe {
            TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        TestBody: TurboshaftInstructionSelectorTest_ReturnZero_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftInstructionSelectorTest_ReturnZero_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::ctor(
            m,
            this as *mut TurboshaftInstructionSelectorTest,
            MachineType::Int32(),
        );
        let _m = rt::guard(m);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            TurboshaftInstructionSelectorTest_StreamBuilder::Int32Constant(m, 0).base,
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s.size()".as_ptr(),
                &2,
                &TurboshaftInstructionSelectorTest_Stream::size(s),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        217,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &kArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        218,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[0]->OutputCount()".as_ptr(),
                &1,
                &Instruction::OutputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"InstructionOperand::CONSTANT".as_ptr(),
                c"s[0]->OutputAt(0)->kind()".as_ptr(),
                &InstructionOperand::CONSTANT,
                &(*Instruction::OutputAt_const(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0), 0)).kind(),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        220,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"s.ToInt32(s[0]->OutputAt(0))".as_ptr(),
                &0,
                &TurboshaftInstructionSelectorTest_Stream::ToInt32(
                    s,
                    Instruction::OutputAt_const(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0), 0),
                ),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        221,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &kArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &2,
                &Instruction::InputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        223,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_ReturnZero_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftInstructionSelectorTest_ReturnZero_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorTest_ReturnZero_Test_test_info_() {
    *TurboshaftInstructionSelectorTest_ReturnZero_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e726);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReturnZero".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            GetTypeId_034e(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                213,
            ),
            unique_ptr_e726::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TurboshaftInstructionSelectorTest_ReturnZero_Test>>(
                    TestFactoryImpl::<TurboshaftInstructionSelectorTest_ReturnZero_Test>::internal_new_5dab7(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTest_ReturnZero_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

// -----------------------------------------------------------------------------
// Conversions.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test {
    pub base: TurboshaftInstructionSelectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_vtable {
        destroy: TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest) },
        TearDown: |p0| unsafe {
            TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        TestBody: TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_92d4d(m, this as *mut TurboshaftInstructionSelectorTest, MachineType::Int32(), MachineType::Float64());
        let _m = rt::guard(m);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(&raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_JSTruncateFloat64ToWord32_ConstOrV_Float64_f64_41c4a(&raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 0))).base);
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"s.size()".as_ptr(),
                &3,
                &TurboshaftInstructionSelectorTest_Stream::size(s),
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &kArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchTruncateDoubleToI".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &kArchTruncateDoubleToI,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[1]->InputCount()".as_ptr(),
                &1,
                &Instruction::InputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[1]->OutputCount()".as_ptr(),
                &1,
                &Instruction::OutputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        238,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[2]->arch_opcode()".as_ptr(),
                &kArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 2)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_VTABLE.0.0.slots
                as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Conversions.
    }
}

pub static TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_test_info_() {
    *TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc73);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TruncateFloat64ToWord32WithParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    230,
                );
                t_2.live()
            },
            GetTypeId_034e(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                230,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                230,
            ),
            unique_ptr_dc73::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test>,
                >(TestFactoryImpl::<
                    TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test,
                >::internal_new_08376());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTest_TruncateFloat64ToWord32WithParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

// -----------------------------------------------------------------------------
// Parameters.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_DoubleParameter_Test {
    pub base: TurboshaftInstructionSelectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_DoubleParameter_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest_DoubleParameter_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest_DoubleParameter_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorTest_DoubleParameter_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorTest_DoubleParameter_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorTest_DoubleParameter_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftInstructionSelectorTest_DoubleParameter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorTest_DoubleParameter_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTest_DoubleParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTest_DoubleParameter_Test_vtable {
        destroy: TurboshaftInstructionSelectorTest_DoubleParameter_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest_DoubleParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest) },
        TearDown: |p0| unsafe {
            TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        TestBody: TurboshaftInstructionSelectorTest_DoubleParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftInstructionSelectorTest_DoubleParameter_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_92d4d(m, this as *mut TurboshaftInstructionSelectorTest, MachineType::Float64(), MachineType::Float64());
        let _m = rt::guard(m);
        let param = TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 0);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            param,
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TurboshaftInstructionSelectorTest_Stream::IsDouble_OpIndex(s, param),
                ),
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
                            __data_:
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        250,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"s.IsDouble(param)".as_ptr(),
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
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_DoubleParameter_Test_VTABLE.0.0.slots as *const rt::Table;
        // -----------------------------------------------------------------------------
        // Parameters.
    }
}

pub static TurboshaftInstructionSelectorTest_DoubleParameter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorTest_DoubleParameter_Test_test_info_() {
    *TurboshaftInstructionSelectorTest_DoubleParameter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e0d9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DoubleParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    245,
                );
                t_2.live()
            },
            GetTypeId_034e(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                245,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                245,
            ),
            unique_ptr_e0d9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<TurboshaftInstructionSelectorTest_DoubleParameter_Test>>(
                    TestFactoryImpl::<TurboshaftInstructionSelectorTest_DoubleParameter_Test>::internal_new_1d96a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTest_DoubleParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReferenceParameter_Test {
    pub base: TurboshaftInstructionSelectorTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_ReferenceParameter_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReferenceParameter_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReferenceParameter_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReferenceParameter_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReferenceParameter_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorTest_ReferenceParameter_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftInstructionSelectorTest_ReferenceParameter_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorTest_ReferenceParameter_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorTest_ReferenceParameter_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTest_ReferenceParameter_Test_vtable {
        destroy: TurboshaftInstructionSelectorTest_ReferenceParameter_Test::dtor,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest_ReferenceParameter_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest) },
        TearDown: |p0| unsafe {
            TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
        },
        TestBody: TurboshaftInstructionSelectorTest_ReferenceParameter_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftInstructionSelectorTest_ReferenceParameter_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_92d4d(m, this as *mut TurboshaftInstructionSelectorTest, MachineType::AnyTagged(), MachineType::AnyTagged());
        let _m = rt::guard(m);
        let param = TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 0);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            param,
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    TurboshaftInstructionSelectorTest_Stream::IsReference_OpIndex(s, param),
                ),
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
                            __data_:
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        258,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"s.IsReference(param)".as_ptr(),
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
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTest_ReferenceParameter_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static TurboshaftInstructionSelectorTest_ReferenceParameter_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorTest_ReferenceParameter_Test_test_info_() {
    *TurboshaftInstructionSelectorTest_ReferenceParameter_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8374);
        <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReferenceParameter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                .as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    253,
                );
                t_2.live()
            },
            GetTypeId_034e(),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                253,
            ),
            SuiteApiResolver::<TurboshaftInstructionSelectorTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                253,
            ),
            unique_ptr_8374::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<TurboshaftInstructionSelectorTest_ReferenceParameter_Test>,
                >(TestFactoryImpl::<
                    TurboshaftInstructionSelectorTest_ReferenceParameter_Test,
                >::internal_new_687c7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl TurboshaftInstructionSelectorTest_ReferenceParameter_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTest_Doubleness_Test {
    pub base: TurboshaftInstructionSelectorTestWithParam_MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTest_Doubleness_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test),
    pub Setup:
        unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorPhiTest_Doubleness_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorPhiTest_Doubleness_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTest_Doubleness_Test_vtable {
            destroy: TurboshaftInstructionSelectorPhiTest_Doubleness_Test::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_Doubleness_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: TurboshaftInstructionSelectorPhiTest_Doubleness_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorPhiTest_Doubleness_Test,
            base.base_WithParamInterface_MachineType
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MachineType> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_Doubleness_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_Doubleness_Test,
                    base.base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_Doubleness_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_Doubleness_Test,
                    base.base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorPhiTest_Doubleness_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_Doubleness_Test,
                    base.base_WithParamInterface_MachineType
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorPhiTest_Doubleness_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>::AddTestPattern_TestMetaFactoryBase_MachineType_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_9f82(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorPhiTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 267);
                t_2.live()
            }), c"TurboshaftInstructionSelectorPhiTest".as_ptr(), c"Doubleness".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, MachineType>>()) as *mut TestMetaFactory<Self, MachineType>, TestMetaFactory::<Self, MachineType>::internal_new_17705()) as *mut TestMetaFactoryBase<MachineType>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 267);
                t_5.live()
            });
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let type_ = *WithParamInterface::<MachineType>::testing_GetParam_59c3a();
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_ba54e(m, this as *mut TurboshaftInstructionSelectorTest, type_, type_, type_);
        let _m = rt::guard(m);
        let param0 = TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 0);
        let param1 = TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 1);
        let a = Assembler_bf97::NewBlock(m as *mut Assembler_bf97);
        let b = Assembler_bf97::NewBlock(m as *mut Assembler_bf97);
        let c = Assembler_bf97::NewBlock(m as *mut Assembler_bf97);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f0134(&raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, TurboshaftInstructionSelectorTest_StreamBuilder::Int32Constant(m, 0), a, b, branch_hint::kNone);
        Assembler_bf97::Bind(m as *mut Assembler_bf97, a, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Goto_Block_ptr_9cbc3(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            c,
        );
        Assembler_bf97::Bind(m as *mut Assembler_bf97, b, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Goto_Block_ptr_9cbc3(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            c,
        );
        Assembler_bf97::Bind(m as *mut Assembler_bf97, c, SourceLocation::CurrentIfDebug());
        let phi = TurboshaftInstructionSelectorTest_StreamBuilder::Phi_OpIndex_OpIndex_void(
            m,
            type_.representation(),
            param0,
            param1,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            phi,
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"s.IsDouble(phi)".as_ptr(),
                c"s.IsDouble(param0)".as_ptr(),
                &TurboshaftInstructionSelectorTest_Stream::IsDouble_OpIndex(s, phi),
                &TurboshaftInstructionSelectorTest_Stream::IsDouble_OpIndex(s, param0),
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
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        282,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"s.IsDouble(phi)".as_ptr(),
                c"s.IsDouble(param1)".as_ptr(),
                &TurboshaftInstructionSelectorTest_Stream::IsDouble_OpIndex(s, phi),
                &TurboshaftInstructionSelectorTest_Stream::IsDouble_OpIndex(s, param1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParam_MachineType::ctor(
            this as *mut TurboshaftInstructionSelectorTestWithParam_MachineType,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorPhiTest_Doubleness_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MachineType.vptr =
            &raw const TurboshaftInstructionSelectorPhiTest_Doubleness_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static TurboshaftInstructionSelectorPhiTest_Doubleness_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorPhiTest_Doubleness_Test_gtest_registering_dummy_() {
    *TurboshaftInstructionSelectorPhiTest_Doubleness_Test_gtest_registering_dummy_.p() =
        TurboshaftInstructionSelectorPhiTest_Doubleness_Test::AddToRegistry();
}

impl TurboshaftInstructionSelectorPhiTest_Doubleness_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParam_MachineType::dtor(
            this as *mut TurboshaftInstructionSelectorTestWithParam_MachineType,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTest_Referenceness_Test {
    pub base: TurboshaftInstructionSelectorTestWithParam_MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTest_Referenceness_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorPhiTest_Referenceness_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorPhiTest_Referenceness_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTest_Referenceness_Test_vtable {
            destroy: TurboshaftInstructionSelectorPhiTest_Referenceness_Test::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_Referenceness_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: TurboshaftInstructionSelectorPhiTest_Referenceness_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorPhiTest_Referenceness_Test,
            base.base_WithParamInterface_MachineType
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MachineType> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_Referenceness_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_Referenceness_Test,
                    base.base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_Referenceness_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_Referenceness_Test,
                    base.base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorPhiTest_Referenceness_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_Referenceness_Test,
                    base.base_WithParamInterface_MachineType
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorPhiTest_Referenceness_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>::AddTestPattern_TestMetaFactoryBase_MachineType_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_9f82(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorPhiTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 286);
                t_2.live()
            }), c"TurboshaftInstructionSelectorPhiTest".as_ptr(), c"Referenceness".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, MachineType>>()) as *mut TestMetaFactory<Self, MachineType>, TestMetaFactory::<Self, MachineType>::internal_new_62863()) as *mut TestMetaFactoryBase<MachineType>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 286);
                t_5.live()
            });
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let type_ = *WithParamInterface::<MachineType>::testing_GetParam_59c3a();
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_ba54e(m, this as *mut TurboshaftInstructionSelectorTest, type_, type_, type_);
        let _m = rt::guard(m);
        let param0 = TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 0);
        let param1 = TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 1);
        let a = Assembler_bf97::NewBlock(m as *mut Assembler_bf97);
        let b = Assembler_bf97::NewBlock(m as *mut Assembler_bf97);
        let c = Assembler_bf97::NewBlock(m as *mut Assembler_bf97);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Branch_V_Word32_Block_ptr_Block_ptr_BranchHint_f0134(&raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, TurboshaftInstructionSelectorTest_StreamBuilder::Int32Constant(m, 1), a, b, branch_hint::kNone);
        Assembler_bf97::Bind(m as *mut Assembler_bf97, a, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Goto_Block_ptr_9cbc3(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            c,
        );
        Assembler_bf97::Bind(m as *mut Assembler_bf97, b, SourceLocation::CurrentIfDebug());
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Goto_Block_ptr_9cbc3(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            c,
        );
        Assembler_bf97::Bind(m as *mut Assembler_bf97, c, SourceLocation::CurrentIfDebug());
        let phi = TurboshaftInstructionSelectorTest_StreamBuilder::Phi_OpIndex_OpIndex_void(
            m,
            type_.representation(),
            param0,
            param1,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            phi,
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"s.IsReference(phi)".as_ptr(),
                c"s.IsReference(param0)".as_ptr(),
                &TurboshaftInstructionSelectorTest_Stream::IsReference_OpIndex(s, phi),
                &TurboshaftInstructionSelectorTest_Stream::IsReference_OpIndex(s, param0),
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
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        301,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_bool_bool(
                &raw mut gtest_ar,
                c"s.IsReference(phi)".as_ptr(),
                c"s.IsReference(param1)".as_ptr(),
                &TurboshaftInstructionSelectorTest_Stream::IsReference_OpIndex(s, phi),
                &TurboshaftInstructionSelectorTest_Stream::IsReference_OpIndex(s, param1),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        302,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParam_MachineType::ctor(
            this as *mut TurboshaftInstructionSelectorTestWithParam_MachineType,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorPhiTest_Referenceness_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MachineType.vptr =
            &raw const TurboshaftInstructionSelectorPhiTest_Referenceness_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static TurboshaftInstructionSelectorPhiTest_Referenceness_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorPhiTest_Referenceness_Test_gtest_registering_dummy_() {
    *TurboshaftInstructionSelectorPhiTest_Referenceness_Test_gtest_registering_dummy_.p() =
        TurboshaftInstructionSelectorPhiTest_Referenceness_Test::AddToRegistry();
}

impl TurboshaftInstructionSelectorPhiTest_Referenceness_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParam_MachineType::dtor(
            this as *mut TurboshaftInstructionSelectorTestWithParam_MachineType,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTest_SingleInput_Test {
    pub base: TurboshaftInstructionSelectorTestWithParam_MachineType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorPhiTest_SingleInput_Test_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test),
    pub Setup: unsafe fn(
        *mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorPhiTest_SingleInput_Test_VTABLE: rt::Const<(
    rt::VTable<TurboshaftInstructionSelectorPhiTest_SingleInput_Test_vtable>,
    rt::VTable<WithParamInterface_vtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorPhiTest_SingleInput_Test_vtable {
            destroy: TurboshaftInstructionSelectorPhiTest_SingleInput_Test::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_SingleInput_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: TurboshaftInstructionSelectorPhiTest_SingleInput_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorPhiTest_SingleInput_Test,
            base.base_WithParamInterface_MachineType
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MachineType> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_SingleInput_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_SingleInput_Test,
                    base.base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorPhiTest_SingleInput_Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_SingleInput_Test,
                    base.base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorPhiTest_SingleInput_Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorPhiTest_SingleInput_Test,
                    base.base_WithParamInterface_MachineType
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorPhiTest_SingleInput_Test {
    #[inline]
    pub unsafe fn AddToRegistry() -> i32 {
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_5, CodeLocation);
            ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>::AddTestPattern_TestMetaFactoryBase_MachineType_ptr(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_9f82(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
                <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorPhiTest".as_ptr(), rt::zeroed!(allocator<i8>));
                t_1.live()
            }, {
                CodeLocation::ctor_string(t_2.p(), {
                    <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_3.live()
                }, 305);
                t_2.live()
            }), c"TurboshaftInstructionSelectorPhiTest".as_ptr(), c"SingleInput".as_ptr(), rt::new_at(rt::operator_new(size_of::<TestMetaFactory<Self, MachineType>>()) as *mut TestMetaFactory<Self, MachineType>, TestMetaFactory::<Self, MachineType>::internal_new_ba6cf()) as *mut TestMetaFactoryBase<MachineType>, {
                CodeLocation::ctor_string(t_5.p(), {
                    <basic_string<i8>>::ctor_0(t_6.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_6.live()
                }, 305);
                t_5.live()
            });
        }
        0
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let type_ = *WithParamInterface::<MachineType>::testing_GetParam_59c3a();
        rt::local!(m, TurboshaftInstructionSelectorTest_StreamBuilder);
        TurboshaftInstructionSelectorTest_StreamBuilder::turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_92d4d(m, this as *mut TurboshaftInstructionSelectorTest, type_, type_);
        let _m = rt::guard(m);
        let param0 = TurboshaftInstructionSelectorTest_StreamBuilder::Parameter(m, 0);
        let a = Assembler_bf97::NewBlock(m as *mut Assembler_bf97);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Goto_Block_ptr_9cbc3(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            a,
        );
        Assembler_bf97::Bind(m as *mut Assembler_bf97, a, SourceLocation::CurrentIfDebug());
        let phi = TurboshaftInstructionSelectorTest_StreamBuilder::Phi_OpIndex_void(m, type_.representation(), param0);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Return_OpIndex_22fd2(
            &raw mut (*m).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            phi,
        );
        rt::local!(s, TurboshaftInstructionSelectorTest_Stream);
        TurboshaftInstructionSelectorTest_StreamBuilder::Build_StreamBuilderMode(
            s,
            m,
            TurboshaftInstructionSelectorTest::kAllInstructions,
        );
        let _s = rt::guard(s);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ZoneVector::<*mut PhiInstruction>::empty(
                    InstructionBlock::phis(TurboshaftInstructionSelectorTest_Stream::BlockAt(s, 1)),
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
                            __data_:
                                c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc"
                                    .as_ptr(),
                            __size_: 81,
                            _of: std::marker::PhantomData,
                        },
                        315,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"s.BlockAt(1)->phis().empty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"s.size()".as_ptr(),
                &3,
                &TurboshaftInstructionSelectorTest_Stream::size(s),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        316,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchNop".as_ptr(),
                c"s[0]->arch_opcode()".as_ptr(),
                &kArchNop,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        317,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"s[0]->OutputCount()".as_ptr(),
                &1,
                &Instruction::OutputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0)),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        318,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"s.ToVreg(param0)".as_ptr(),
                c"s.ToVreg(s[0]->OutputAt(0))".as_ptr(),
                &TurboshaftInstructionSelectorTest_Stream::ToVreg(s, param0),
                &TurboshaftInstructionSelectorTest_Stream::ToVreg_InstructionOperand_ptr(
                    s,
                    Instruction::OutputAt_const(TurboshaftInstructionSelectorTest_Stream::op_index(s, 0), 0),
                ),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchJmp".as_ptr(),
                c"s[1]->arch_opcode()".as_ptr(),
                &kArchJmp,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 1)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_ArchOpcode_ArchOpcode(
                &raw mut gtest_ar,
                c"kArchRet".as_ptr(),
                c"s[2]->arch_opcode()".as_ptr(),
                &kArchRet,
                &Instruction::arch_opcode(TurboshaftInstructionSelectorTest_Stream::op_index(s, 2)),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"s[2]->InputCount()".as_ptr(),
                &2,
                &Instruction::InputCount(TurboshaftInstructionSelectorTest_Stream::op_index(s, 2)),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        322,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"s.ToVreg(param0)".as_ptr(),
                c"s.ToVreg(s[2]->InputAt(1))".as_ptr(),
                &TurboshaftInstructionSelectorTest_Stream::ToVreg(s, param0),
                &TurboshaftInstructionSelectorTest_Stream::ToVreg_InstructionOperand_ptr(
                    s,
                    Instruction::InputAt_const(TurboshaftInstructionSelectorTest_Stream::op_index(s, 2), 1),
                ),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(),
                        323,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParam_MachineType::ctor(
            this as *mut TurboshaftInstructionSelectorTestWithParam_MachineType,
        );
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorPhiTest_SingleInput_Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_WithParamInterface_MachineType.vptr =
            &raw const TurboshaftInstructionSelectorPhiTest_SingleInput_Test_VTABLE.0.1.slots as *const rt::Table;
    }
}

pub static TurboshaftInstructionSelectorPhiTest_SingleInput_Test_gtest_registering_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_TurboshaftInstructionSelectorPhiTest_SingleInput_Test_gtest_registering_dummy_() {
    *TurboshaftInstructionSelectorPhiTest_SingleInput_Test_gtest_registering_dummy_.p() =
        TurboshaftInstructionSelectorPhiTest_SingleInput_Test::AddToRegistry();
}

impl TurboshaftInstructionSelectorPhiTest_SingleInput_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TurboshaftInstructionSelectorTestWithParam_MachineType::dtor(
            this as *mut TurboshaftInstructionSelectorTestWithParam_MachineType,
        );
    }
}

pub unsafe fn gtest_TurboshaftInstructionSelectorTestTurboshaftInstructionSelectorPhiTest_EvalGenerateName_(
    ret: *mut basic_string<i8>,
    info: *const TestParamInfo<MachineType>,
) {
    AlwaysFalse();
    internal_DefaultParamName_T_384_a79d7::<MachineType>(ret, *info);
}

pub unsafe fn gtest_TurboshaftInstructionSelectorTestTurboshaftInstructionSelectorPhiTest_EvalGenerator_(
    ret: *mut ParamGenerator<MachineType>,
) {
    <internal_ValueArray_8966d<MachineType, MachineType>>::to_ParamGenerator_MachineType_MachineType(
        ret,
        &Values_MachineType_57f7(
            MachineType::Float64(),
            MachineType::Int8(),
            MachineType::Uint8(),
            MachineType::Int16(),
            MachineType::Uint16(),
            MachineType::Int32(),
            MachineType::Uint32(),
            MachineType::Int64(),
            MachineType::Uint64(),
            MachineType::Pointer(),
            MachineType::AnyTagged(),
        ),
    );
}

pub static gtest_TurboshaftInstructionSelectorTestTurboshaftInstructionSelectorPhiTest_dummy_: rt::Global<i32> =
    rt::Global::zeroed();

pub unsafe fn start_gtest_TurboshaftInstructionSelectorTestTurboshaftInstructionSelectorPhiTest_dummy_() {
    *gtest_TurboshaftInstructionSelectorTestTurboshaftInstructionSelectorPhiTest_dummy_.p() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, basic_string<i8>);
        ParameterizedTestSuiteInfo::<TurboshaftInstructionSelectorTestWithParam_MachineType, MachineType>::AddTestSuiteInstantiation(ParameterizedTestSuiteRegistry::GetTestSuitePatternHolder_9f82(UnitTest::parameterized_test_registry(UnitTest::GetInstance()), {
            <basic_string<i8>>::ctor_0(t_1.p(), c"TurboshaftInstructionSelectorPhiTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_1.live()
        }, {
            CodeLocation::ctor_string(t_2.p(), {
                <basic_string<i8>>::ctor_0(t_3.p(), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>));
                t_3.live()
            }, 333);
            t_2.live()
        }), {
            <basic_string<i8>>::ctor_0(t_4.p(), c"TurboshaftInstructionSelectorTest".as_ptr(), rt::zeroed!(allocator<i8>));
            t_4.live()
        }, Some(gtest_TurboshaftInstructionSelectorTestTurboshaftInstructionSelectorPhiTest_EvalGenerator_), Some(gtest_TurboshaftInstructionSelectorTestTurboshaftInstructionSelectorPhiTest_EvalGenerateName_), c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.cc".as_ptr(), 333)
    };
}

pub type TSBinop = i32;
pub mod ts_binop {
    pub const kI8x16Eq: i32 = 0;
    pub const kI8x16Ne: i32 = 1;
    pub const kI8x16GtS: i32 = 2;
    pub const kI8x16GtU: i32 = 3;
    pub const kI8x16GeS: i32 = 4;
    pub const kI8x16GeU: i32 = 5;
    pub const kI16x8Eq: i32 = 6;
    pub const kI16x8Ne: i32 = 7;
    pub const kI16x8GtS: i32 = 8;
    pub const kI16x8GtU: i32 = 9;
    pub const kI16x8GeS: i32 = 10;
    pub const kI16x8GeU: i32 = 11;
    pub const kI32x4Eq: i32 = 12;
    pub const kI32x4Ne: i32 = 13;
    pub const kI32x4GtS: i32 = 14;
    pub const kI32x4GtU: i32 = 15;
    pub const kI32x4GeS: i32 = 16;
    pub const kI32x4GeU: i32 = 17;
    pub const kF32x4Eq: i32 = 18;
    pub const kF32x4Ne: i32 = 19;
    pub const kF32x4Lt: i32 = 20;
    pub const kF32x4Le: i32 = 21;
    pub const kF64x2Eq: i32 = 22;
    pub const kF64x2Ne: i32 = 23;
    pub const kF64x2Lt: i32 = 24;
    pub const kF64x2Le: i32 = 25;
    pub const kS128And: i32 = 26;
    pub const kS128AndNot: i32 = 27;
    pub const kS128Or: i32 = 28;
    pub const kS128Xor: i32 = 29;
    pub const kI8x16SConvertI16x8: i32 = 30;
    pub const kI8x16UConvertI16x8: i32 = 31;
    pub const kI8x16Add: i32 = 32;
    pub const kI8x16AddSatS: i32 = 33;
    pub const kI8x16AddSatU: i32 = 34;
    pub const kI8x16Sub: i32 = 35;
    pub const kI8x16SubSatS: i32 = 36;
    pub const kI8x16SubSatU: i32 = 37;
    pub const kI8x16MinS: i32 = 38;
    pub const kI8x16MinU: i32 = 39;
    pub const kI8x16MaxS: i32 = 40;
    pub const kI8x16MaxU: i32 = 41;
    pub const kI8x16RoundingAverageU: i32 = 42;
    pub const kI16x8Q15MulRSatS: i32 = 43;
    pub const kI16x8SConvertI32x4: i32 = 44;
    pub const kI16x8UConvertI32x4: i32 = 45;
    pub const kI16x8Add: i32 = 46;
    pub const kI16x8AddSatS: i32 = 47;
    pub const kI16x8AddSatU: i32 = 48;
    pub const kI16x8Sub: i32 = 49;
    pub const kI16x8SubSatS: i32 = 50;
    pub const kI16x8SubSatU: i32 = 51;
    pub const kI16x8Mul: i32 = 52;
    pub const kI16x8MinS: i32 = 53;
    pub const kI16x8MinU: i32 = 54;
    pub const kI16x8MaxS: i32 = 55;
    pub const kI16x8MaxU: i32 = 56;
    pub const kI16x8RoundingAverageU: i32 = 57;
    pub const kI32x4Add: i32 = 58;
    pub const kI32x4Sub: i32 = 59;
    pub const kI32x4Mul: i32 = 60;
    pub const kI32x4MinS: i32 = 61;
    pub const kI32x4MinU: i32 = 62;
    pub const kI32x4MaxS: i32 = 63;
    pub const kI32x4MaxU: i32 = 64;
    pub const kI32x4DotI16x8S: i32 = 65;
    pub const kI64x2Add: i32 = 66;
    pub const kI64x2Sub: i32 = 67;
    pub const kI64x2Mul: i32 = 68;
    pub const kI64x2Eq: i32 = 69;
    pub const kI64x2Ne: i32 = 70;
    pub const kI64x2GtS: i32 = 71;
    pub const kI64x2GeS: i32 = 72;
    pub const kF32x4Add: i32 = 73;
    pub const kF32x4Sub: i32 = 74;
    pub const kF32x4Mul: i32 = 75;
    pub const kF32x4Div: i32 = 76;
    pub const kF32x4Min: i32 = 77;
    pub const kF32x4Max: i32 = 78;
    pub const kF32x4Pmin: i32 = 79;
    pub const kF32x4Pmax: i32 = 80;
    pub const kF64x2Add: i32 = 81;
    pub const kF64x2Sub: i32 = 82;
    pub const kF64x2Mul: i32 = 83;
    pub const kF64x2Div: i32 = 84;
    pub const kF64x2Min: i32 = 85;
    pub const kF64x2Max: i32 = 86;
    pub const kF64x2Pmin: i32 = 87;
    pub const kF64x2Pmax: i32 = 88;
    pub const kF32x4RelaxedMin: i32 = 89;
    pub const kF32x4RelaxedMax: i32 = 90;
    pub const kF64x2RelaxedMin: i32 = 91;
    pub const kF64x2RelaxedMax: i32 = 92;
    pub const kI16x8RelaxedQ15MulRS: i32 = 93;
    pub const kI16x8DotI8x16I7x16S: i32 = 94;
    pub const kI16x8ExtMulLowI8x16S: i32 = 95;
    pub const kI16x8ExtMulHighI8x16S: i32 = 96;
    pub const kI16x8ExtMulLowI8x16U: i32 = 97;
    pub const kI16x8ExtMulHighI8x16U: i32 = 98;
    pub const kI32x4ExtMulLowI16x8S: i32 = 99;
    pub const kI32x4ExtMulHighI16x8S: i32 = 100;
    pub const kI32x4ExtMulLowI16x8U: i32 = 101;
    pub const kI32x4ExtMulHighI16x8U: i32 = 102;
    pub const kI64x2ExtMulLowI32x4S: i32 = 103;
    pub const kI64x2ExtMulHighI32x4S: i32 = 104;
    pub const kI64x2ExtMulLowI32x4U: i32 = 105;
    pub const kI64x2ExtMulHighI32x4U: i32 = 106;
    pub const kI8x16Swizzle: i32 = 107;
    pub const kI8x16RelaxedSwizzle: i32 = 108;
    pub const kF16x8Add: i32 = 109;
    pub const kF16x8Sub: i32 = 110;
    pub const kF16x8Mul: i32 = 111;
    pub const kF16x8Div: i32 = 112;
    pub const kF16x8Min: i32 = 113;
    pub const kF16x8Max: i32 = 114;
    pub const kF16x8Pmin: i32 = 115;
    pub const kF16x8Pmax: i32 = 116;
    pub const kF16x8Eq: i32 = 117;
    pub const kF16x8Ne: i32 = 118;
    pub const kF16x8Lt: i32 = 119;
    pub const kF16x8Le: i32 = 120;
    pub const kI32x4AddPairwise: i32 = 121;
    pub const kI32x4DotI8x16S: i32 = 122;
    pub const kI8x16Shl: i32 = 123;
    pub const kI8x16ShrS: i32 = 124;
    pub const kI8x16ShrU: i32 = 125;
    pub const kI16x8Shl: i32 = 126;
    pub const kI16x8ShrS: i32 = 127;
    pub const kI16x8ShrU: i32 = 128;
    pub const kI32x4Shl: i32 = 129;
    pub const kI32x4ShrS: i32 = 130;
    pub const kI32x4ShrU: i32 = 131;
    pub const kI64x2Shl: i32 = 132;
    pub const kI64x2ShrS: i32 = 133;
    pub const kI64x2ShrU: i32 = 134;
    pub const kWord32BitwiseAnd: i32 = 135;
    pub const kWord64BitwiseAnd: i32 = 136;
    pub const kWord32BitwiseOr: i32 = 137;
    pub const kWord64BitwiseOr: i32 = 138;
    pub const kWord32BitwiseXor: i32 = 139;
    pub const kWord64BitwiseXor: i32 = 140;
    pub const kWord32Add: i32 = 141;
    pub const kWord64Add: i32 = 142;
    pub const kWord32Sub: i32 = 143;
    pub const kWord64Sub: i32 = 144;
    pub const kWord32Mul: i32 = 145;
    pub const kWord64Mul: i32 = 146;
    pub const kInt32MulOverflownBits: i32 = 147;
    pub const kInt64MulOverflownBits: i32 = 148;
    pub const kInt32Div: i32 = 149;
    pub const kInt64Div: i32 = 150;
    pub const kInt32Mod: i32 = 151;
    pub const kInt64Mod: i32 = 152;
    pub const kUint32MulOverflownBits: i32 = 153;
    pub const kUint64MulOverflownBits: i32 = 154;
    pub const kUint32Div: i32 = 155;
    pub const kUint64Div: i32 = 156;
    pub const kUint32Mod: i32 = 157;
    pub const kUint64Mod: i32 = 158;
    pub const kWord32ShiftLeft: i32 = 159;
    pub const kWord64ShiftLeft: i32 = 160;
    pub const kWord32ShiftRightLogical: i32 = 161;
    pub const kWord64ShiftRightLogical: i32 = 162;
    pub const kWord32ShiftRightArithmetic: i32 = 163;
    pub const kWord64ShiftRightArithmetic: i32 = 164;
    pub const kWord32RotateRight: i32 = 165;
    pub const kWord64RotateRight: i32 = 166;
    pub const kInt32AddCheckOverflow: i32 = 167;
    pub const kInt64AddCheckOverflow: i32 = 168;
    pub const kInt32SubCheckOverflow: i32 = 169;
    pub const kInt64SubCheckOverflow: i32 = 170;
    pub const kInt32MulCheckOverflow: i32 = 171;
    pub const kInt64MulCheckOverflow: i32 = 172;
    pub const kWord32Equal: i32 = 173;
    pub const kWord64Equal: i32 = 174;
    pub const kWord32NotEqual: i32 = 175;
    pub const kWord64NotEqual: i32 = 176;
    pub const kInt32LessThan: i32 = 177;
    pub const kInt32LessThanOrEqual: i32 = 178;
    pub const kUint32LessThan: i32 = 179;
    pub const kUint32LessThanOrEqual: i32 = 180;
    pub const kInt32GreaterThanOrEqual: i32 = 181;
    pub const kInt32GreaterThan: i32 = 182;
    pub const kUint32GreaterThanOrEqual: i32 = 183;
    pub const kUint32GreaterThan: i32 = 184;
    pub const kInt64LessThan: i32 = 185;
    pub const kInt64LessThanOrEqual: i32 = 186;
    pub const kUint64LessThan: i32 = 187;
    pub const kUint64LessThanOrEqual: i32 = 188;
    pub const kInt64GreaterThanOrEqual: i32 = 189;
    pub const kInt64GreaterThan: i32 = 190;
    pub const kUint64GreaterThanOrEqual: i32 = 191;
    pub const kUint64GreaterThan: i32 = 192;
    pub const kFloat64Add: i32 = 193;
    pub const kFloat32Add: i32 = 194;
    pub const kFloat64Sub: i32 = 195;
    pub const kFloat32Sub: i32 = 196;
    pub const kFloat64Mul: i32 = 197;
    pub const kFloat32Mul: i32 = 198;
    pub const kFloat64Div: i32 = 199;
    pub const kFloat32Div: i32 = 200;
    pub const kFloat64Equal: i32 = 201;
    pub const kFloat64LessThan: i32 = 202;
    pub const kFloat64LessThanOrEqual: i32 = 203;
    pub const kFloat32Equal: i32 = 204;
    pub const kFloat32LessThan: i32 = 205;
    pub const kFloat32LessThanOrEqual: i32 = 206;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest {
    pub base: TestWithNativeContextAndZone,
    pub zone_stats_: ZoneStats,
    pub rng_: RandomNumberGenerator,
    pub isolate_: *mut Isolate,
    pub pipeline_data_: unique_ptr_PipelineData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_vtable {
    pub destroy: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub delete: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub SetUp: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub TearDown: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub TestBody: unsafe fn(*mut TurboshaftInstructionSelectorTest),
    pub Setup: unsafe fn(*mut TurboshaftInstructionSelectorTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static TurboshaftInstructionSelectorTest_VTABLE: rt::Const<
    (rt::VTable<TurboshaftInstructionSelectorTest_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TurboshaftInstructionSelectorTest_vtable {
        destroy: TurboshaftInstructionSelectorTest::dtor,
        delete: |p0| unsafe {
            TurboshaftInstructionSelectorTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: TurboshaftInstructionSelectorTest::SetUp,
        TearDown: TurboshaftInstructionSelectorTest::TearDown,
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl TurboshaftInstructionSelectorTest {
    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        {
            let mut t_2 = rt::room!(AssemblerOptions);
            let a_1 = AssemblerOptions::Default_((*this).isolate_);
            unique_ptr_PipelineData::op_assign_unique_ptr_PipelineData_ref(
                &raw mut (*this).pipeline_data_,
                &mut rt::scoped(make_unique_PipelineData_0(
                    &raw mut (*this).zone_stats_,
                    turboshaft_pipeline_kind::kJS,
                    (*this).isolate_,
                    std::ptr::null_mut::<OptimizedCompilationInfo>(),
                    {
                        t_2 = { a_1 };
                        &raw const t_2
                    },
                    kNoSourcePosition,
                ))
                .0,
            );
        }
        PipelineData::InitializeGraphComponent(
            (*this).pipeline_data_.op_arrow(),
            std::ptr::null_mut::<SourcePositionTable>(),
            graph_origin::kPureTurboshaft,
        );
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        unique_ptr_PipelineData::reset_PipelineData_ptr(
            &raw mut (*this).pipeline_data_,
            std::ptr::null_mut::<PipelineData>(),
        );
    }

    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut PipelineData { (*this).pipeline_data_.get() }
}

pub type TurboshaftInstructionSelectorTest_StreamBuilderMode = u32;
impl TurboshaftInstructionSelectorTest {
    pub const kAllInstructions: TurboshaftInstructionSelectorTest_StreamBuilderMode = 0;
    pub const kTargetInstructions: TurboshaftInstructionSelectorTest_StreamBuilderMode = 1;
    pub const kAllExceptNopInstructions: TurboshaftInstructionSelectorTest_StreamBuilderMode = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_StreamBuilder {
    pub base: Assembler_bf97,
    pub test_: *mut TurboshaftInstructionSelectorTest,
    pub call_descriptor_: *mut CallDescriptor,
}

impl rt::Destroy for TurboshaftInstructionSelectorTest_StreamBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftInstructionSelectorTest_StreamBuilder) {
        TurboshaftInstructionSelectorTest_StreamBuilder::dtor(this)
    }
}

impl TurboshaftInstructionSelectorTest_StreamBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Assembler_bf97::dtor(this as *mut Assembler_bf97); }

    #[inline]
    pub unsafe fn ctor_CallDescriptor_ptr(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        call_descriptor: *mut CallDescriptor,
    ) {
        Assembler_bf97::ctor(
            this as *mut Assembler_bf97,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
        );
        (*this).test_ = test;
        (*this).call_descriptor_ = call_descriptor;
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, test: *mut TurboshaftInstructionSelectorTest, return_type: MachineType) {
        Assembler_bf97::ctor(
            this as *mut Assembler_bf97,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
        );
        (*this).test_ = test;
        (*this).call_descriptor_ = Self::MakeCallDescriptor(
            this,
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
            return_type,
        );
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_92d4d(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
    ) {
        Assembler_bf97::ctor(
            this as *mut Assembler_bf97,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
        );
        (*this).test_ = test;
        (*this).call_descriptor_ = Self::MakeCallDescriptor_MachineType(
            this,
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
            return_type,
            parameter0_type,
        );
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_ba54e(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
    ) {
        Assembler_bf97::ctor(
            this as *mut Assembler_bf97,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
        );
        (*this).test_ = test;
        (*this).call_descriptor_ = Self::MakeCallDescriptor_MachineType_MachineType(
            this,
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
            return_type,
            parameter0_type,
            parameter1_type,
        );
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_cf582(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
        parameter2_type: MachineType,
    ) {
        Assembler_bf97::ctor(
            this as *mut Assembler_bf97,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
        );
        (*this).test_ = test;
        (*this).call_descriptor_ = Self::MakeCallDescriptor_MachineType_89ee(
            this,
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
            return_type,
            parameter0_type,
            parameter1_type,
            parameter2_type,
        );
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn turboshaft_ctor_TurboshaftInstructionSelectorTest_ptr_MachineTy_19b5e(
        this: *mut Self,
        test: *mut TurboshaftInstructionSelectorTest,
        return_type: MachineType,
        parameter0_type: MachineType,
        parameter1_type: MachineType,
        parameter2_type: MachineType,
        parameter3_type: MachineType,
    ) {
        Assembler_bf97::ctor(
            this as *mut Assembler_bf97,
            TurboshaftInstructionSelectorTest::data(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TurboshaftInstructionSelectorTest::graph(test),
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
        );
        (*this).test_ = test;
        (*this).call_descriptor_ = Self::MakeCallDescriptor_MachineType_570e(
            this,
            TestWithNativeContextAndZone::zone(test as *mut TestWithNativeContextAndZone),
            return_type,
            parameter0_type,
            parameter1_type,
            parameter2_type,
            parameter3_type,
        );
        Self::Init(this);
    }

    #[inline]
    pub unsafe fn Build(ret: *mut TurboshaftInstructionSelectorTest_Stream, this: *mut Self, feature: CpuFeature) {
        Self::Build_CpuFeatureSet(
            ret,
            this,
            <EnumSet<u32>>::new_initializer_list_CpuFeature(initializer_list::<u32> {
                __begin_: &[feature] as *const [CpuFeature; 1] as *const CpuFeature,
                __size_: 1,
            }),
            TurboshaftInstructionSelectorTest::kTargetInstructions,
            InstructionSelector::kAllSourcePositions,
            InstructionSelector::kDisableScheduling,
        );
    }

    #[inline]
    pub unsafe fn Build_StreamBuilderMode(
        ret: *mut TurboshaftInstructionSelectorTest_Stream,
        this: *mut Self,
        mode: TurboshaftInstructionSelectorTest_StreamBuilderMode,
    ) {
        Self::Build_CpuFeatureSet(
            ret,
            this,
            <EnumSet<u32>>::base_new_8ecf6(),
            mode,
            InstructionSelector::kAllSourcePositions,
            InstructionSelector::kDisableScheduling,
        );
    }

    /// Create a simple call descriptor for testing.
    #[inline]
    pub unsafe fn MakeSimpleCallDescriptor(zone: *mut Zone, msig: *mut Signature<MachineType>) -> *mut CallDescriptor {
        let mut locations = SignatureBuilder_8166::new(
            zone,
            Signature::<MachineType>::return_count(msig),
            Signature::<MachineType>::parameter_count(msig),
        );
        // Add return location(s).
        let return_count = Signature::<MachineType>::return_count(msig) as i32;
        for i in 0..return_count {
            SignatureBuilder_8166::AddReturn_LinkageLocation(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(-1 - i, Signature::<MachineType>::GetReturn(msig, i as usize)),
            );
        }
        // Just put all parameters on the stack.
        let parameter_count = Signature::<MachineType>::parameter_count(msig) as i32;
        let mut slot_index: u32 = u32::MAX;
        for i in 0..parameter_count {
            SignatureBuilder_8166::AddParam_LinkageLocation(
                &raw mut locations,
                LinkageLocation::ForCallerFrameSlot(
                    slot_index as i32,
                    Signature::<MachineType>::GetParam(msig, i as usize),
                ),
            );
            // Slots are kSystemPointerSize sized. This reserves enough for space
            // for types that might be bigger, eg. Simd128.
            slot_index = slot_index.wrapping_sub(
                (ElementSizeInBytes(Signature::<MachineType>::GetParam(msig, i as usize).representation())
                    / kSystemPointerSize)
                    .max(1) as u32,
            );
        }
        let kCalleeSaveRegisters = RegListBase::<Register>::new();
        let kCalleeSaveFPRegisters = RegListBase::<XMMRegister>::new();
        let target_type = MachineType::Pointer();
        let target_loc = LinkageLocation::ForAnyRegister(MachineType::None_());
        // --
        // kind
        // tag
        // target MachineType
        // target location
        // location_sig
        // stack_parameter_count
        // callee-saved registers
        // callee-saved fp regs
        Zone::New_CallDescriptor(
            zone,
            CallDescriptor::kCallAddress,
            kCodeEntrypointTagForTesting,
            target_type,
            target_loc,
            SignatureBuilder_8166::Get(&raw const locations),
            0,
            <Flags<u8>>::base_new_T_a7beb(/* properties */ Operator::kNoProperties),
            kCalleeSaveRegisters,
            kCalleeSaveFPRegisters,
            <Flags<u32>>::base_new_T_a7beb(/* flags */ CallDescriptor::kNoFlags),
            c"iselect-test-call".as_ptr(),
            RegListBase::<Register>::new(),
            0,
            kInvalidWasmSignatureHash,
            kDontAdaptArgumentsSentinel,
        )
    }

    #[inline]
    pub unsafe fn call_descriptor(this: *mut Self) -> *mut CallDescriptor { (*this).call_descriptor_ }

    #[inline]
    pub unsafe fn Emit(this: *mut Self, op: TSBinop, left: OpIndex, right: OpIndex) -> OpIndex {
        match op {
            ts_binop::kI8x16Eq => return Self::I8x16Eq(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16Ne => return Self::I8x16Ne(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16GtS => return Self::I8x16GtS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16GtU => return Self::I8x16GtU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16GeS => return Self::I8x16GeS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16GeU => return Self::I8x16GeU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8Eq => return Self::I16x8Eq(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8Ne => return Self::I16x8Ne(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8GtS => return Self::I16x8GtS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8GtU => return Self::I16x8GtU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8GeS => return Self::I16x8GeS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8GeU => return Self::I16x8GeU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4Eq => return Self::I32x4Eq(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4Ne => return Self::I32x4Ne(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4GtS => return Self::I32x4GtS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4GtU => return Self::I32x4GtU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4GeS => return Self::I32x4GeS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4GeU => return Self::I32x4GeU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Eq => return Self::F32x4Eq(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Ne => return Self::F32x4Ne(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Lt => return Self::F32x4Lt(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Le => return Self::F32x4Le(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Eq => return Self::F64x2Eq(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Ne => return Self::F64x2Ne(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Lt => return Self::F64x2Lt(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Le => return Self::F64x2Le(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kS128And => return Self::S128And(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kS128AndNot => return Self::S128AndNot(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kS128Or => return Self::S128Or(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kS128Xor => return Self::S128Xor(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16SConvertI16x8 => return Self::I8x16SConvertI16x8(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16UConvertI16x8 => return Self::I8x16UConvertI16x8(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16Add => return Self::I8x16Add(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16AddSatS => return Self::I8x16AddSatS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16AddSatU => return Self::I8x16AddSatU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16Sub => return Self::I8x16Sub(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16SubSatS => return Self::I8x16SubSatS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16SubSatU => return Self::I8x16SubSatU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16MinS => return Self::I8x16MinS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16MinU => return Self::I8x16MinU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16MaxS => return Self::I8x16MaxS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16MaxU => return Self::I8x16MaxU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16RoundingAverageU => return Self::I8x16RoundingAverageU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8Q15MulRSatS => return Self::I16x8Q15MulRSatS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8SConvertI32x4 => return Self::I16x8SConvertI32x4(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8UConvertI32x4 => return Self::I16x8UConvertI32x4(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8Add => return Self::I16x8Add(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8AddSatS => return Self::I16x8AddSatS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8AddSatU => return Self::I16x8AddSatU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8Sub => return Self::I16x8Sub(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8SubSatS => return Self::I16x8SubSatS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8SubSatU => return Self::I16x8SubSatU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8Mul => return Self::I16x8Mul(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8MinS => return Self::I16x8MinS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8MinU => return Self::I16x8MinU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8MaxS => return Self::I16x8MaxS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8MaxU => return Self::I16x8MaxU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8RoundingAverageU => return Self::I16x8RoundingAverageU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4Add => return Self::I32x4Add(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4Sub => return Self::I32x4Sub(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4Mul => return Self::I32x4Mul(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4MinS => return Self::I32x4MinS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4MinU => return Self::I32x4MinU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4MaxS => return Self::I32x4MaxS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4MaxU => return Self::I32x4MaxU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4DotI16x8S => return Self::I32x4DotI16x8S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2Add => return Self::I64x2Add(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2Sub => return Self::I64x2Sub(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2Mul => return Self::I64x2Mul(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2Eq => return Self::I64x2Eq(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2Ne => return Self::I64x2Ne(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2GtS => return Self::I64x2GtS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2GeS => return Self::I64x2GeS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Add => return Self::F32x4Add(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Sub => return Self::F32x4Sub(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Mul => return Self::F32x4Mul(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Div => return Self::F32x4Div(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Min => return Self::F32x4Min(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Max => return Self::F32x4Max(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Pmin => return Self::F32x4Pmin(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4Pmax => return Self::F32x4Pmax(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Add => return Self::F64x2Add(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Sub => return Self::F64x2Sub(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Mul => return Self::F64x2Mul(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Div => return Self::F64x2Div(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Min => return Self::F64x2Min(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Max => return Self::F64x2Max(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Pmin => return Self::F64x2Pmin(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2Pmax => return Self::F64x2Pmax(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4RelaxedMin => return Self::F32x4RelaxedMin(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF32x4RelaxedMax => return Self::F32x4RelaxedMax(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2RelaxedMin => return Self::F64x2RelaxedMin(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF64x2RelaxedMax => return Self::F64x2RelaxedMax(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8RelaxedQ15MulRS => return Self::I16x8RelaxedQ15MulRS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8DotI8x16I7x16S => return Self::I16x8DotI8x16I7x16S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8ExtMulLowI8x16S => return Self::I16x8ExtMulLowI8x16S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8ExtMulHighI8x16S => return Self::I16x8ExtMulHighI8x16S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8ExtMulLowI8x16U => return Self::I16x8ExtMulLowI8x16U(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI16x8ExtMulHighI8x16U => return Self::I16x8ExtMulHighI8x16U(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4ExtMulLowI16x8S => return Self::I32x4ExtMulLowI16x8S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4ExtMulHighI16x8S => return Self::I32x4ExtMulHighI16x8S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4ExtMulLowI16x8U => return Self::I32x4ExtMulLowI16x8U(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4ExtMulHighI16x8U => return Self::I32x4ExtMulHighI16x8U(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2ExtMulLowI32x4S => return Self::I64x2ExtMulLowI32x4S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2ExtMulHighI32x4S => return Self::I64x2ExtMulHighI32x4S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2ExtMulLowI32x4U => return Self::I64x2ExtMulLowI32x4U(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI64x2ExtMulHighI32x4U => return Self::I64x2ExtMulHighI32x4U(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16Swizzle => return Self::I8x16Swizzle(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16RelaxedSwizzle => return Self::I8x16RelaxedSwizzle(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Add => return Self::F16x8Add(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Sub => return Self::F16x8Sub(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Mul => return Self::F16x8Mul(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Div => return Self::F16x8Div(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Min => return Self::F16x8Min(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Max => return Self::F16x8Max(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Pmin => return Self::F16x8Pmin(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Pmax => return Self::F16x8Pmax(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Eq => return Self::F16x8Eq(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Ne => return Self::F16x8Ne(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Lt => return Self::F16x8Lt(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kF16x8Le => return Self::F16x8Le(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4AddPairwise => return Self::I32x4AddPairwise(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI32x4DotI8x16S => return Self::I32x4DotI8x16S(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<128>>::new_OpIndex(right)).base,
            ts_binop::kI8x16Shl => return Self::I8x16Shl(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI8x16ShrS => return Self::I8x16ShrS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI8x16ShrU => return Self::I8x16ShrU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI16x8Shl => return Self::I16x8Shl(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI16x8ShrS => return Self::I16x8ShrS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI16x8ShrU => return Self::I16x8ShrU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI32x4Shl => return Self::I32x4Shl(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI32x4ShrS => return Self::I32x4ShrS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI32x4ShrU => return Self::I32x4ShrU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI64x2Shl => return Self::I64x2Shl(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI64x2ShrS => return Self::I64x2ShrS(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kI64x2ShrU => return Self::I64x2ShrU(this, V::<WordWithBits<128>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kWord32BitwiseAnd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32BitwiseAnd_ConstOrV_Word32_u32_ConstOrV_Word32_u32_4f4c9(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64BitwiseAnd => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64BitwiseAnd_ConstOrV_Word64_usize_ConstOrV_Word64_usize_27502(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32BitwiseOr => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32BitwiseOr_ConstOrV_Word32_u32_ConstOrV_Word32_u32_50c1b(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64BitwiseOr => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64BitwiseOr_ConstOrV_Word64_usize_ConstOrV_Word64_usize_b2bbc(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32BitwiseXor => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32BitwiseXor_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bbc36(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64BitwiseXor => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64BitwiseXor_ConstOrV_Word64_usize_ConstOrV_Word64_usize_819b3(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32Add => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32Add_ConstOrV_Word32_u32_ConstOrV_Word32_u32_91e03(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64Add => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64Add_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0abbe(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32Sub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32Sub_ConstOrV_Word32_u32_ConstOrV_Word32_u32_8c03f(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64Sub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64Sub_ConstOrV_Word64_usize_ConstOrV_Word64_usize_3ebf3(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32Mul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32Mul_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ea276(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64Mul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64Mul_ConstOrV_Word64_usize_ConstOrV_Word64_usize_507e7(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kInt32MulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32MulOverflownBits_ConstOrV_Word32_u32_ConstOrV_Word32_u32_84d6e(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt64MulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64MulOverflownBits_ConstOrV_Word64_usize_ConstOrV_Word64_usize_00b94(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kInt32Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c0a8e(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt64Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64Div_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f1ff6(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kInt32Mod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32Mod_ConstOrV_Word32_u32_ConstOrV_Word32_u32_d173b(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt64Mod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64Mod_ConstOrV_Word64_usize_ConstOrV_Word64_usize_f9444(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kUint32MulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint32MulOverflownBits_ConstOrV_Word32_u32_ConstOrV_Word32_u32_bddc9(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kUint64MulOverflownBits => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint64MulOverflownBits_ConstOrV_Word64_usize_ConstOrV_Word64_usize_74e1d(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kUint32Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint32Div_ConstOrV_Word32_u32_ConstOrV_Word32_u32_be314(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kUint64Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint64Div_ConstOrV_Word64_usize_ConstOrV_Word64_usize_a55fc(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kUint32Mod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint32Mod_ConstOrV_Word32_u32_ConstOrV_Word32_u32_ead52(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kUint64Mod => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint64Mod_ConstOrV_Word64_usize_ConstOrV_Word64_usize_e7e7b(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32ShiftLeft => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32ShiftLeft_ConstOrV_Word32_u32_ConstOrV_Word32_u32_9b72f(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64ShiftLeft => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64ShiftLeft_ConstOrV_Word64_usize_ConstOrV_Word32_u32_156b0(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord32ShiftRightLogical => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32ShiftRightLogical_ConstOrV_Word32_u32_ConstOrV_Word32_u32_afde1(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64ShiftRightLogical => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64ShiftRightLogical_ConstOrV_Word64_usize_ConstOrV_Word32_u32_c3475(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord32ShiftRightArithmetic => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32ShiftRightArithmetic_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c651d(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64ShiftRightArithmetic => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64ShiftRightArithmetic_ConstOrV_Word64_usize_ConstOrV_Word32_u32_76b27(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord32RotateRight => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32RotateRight_ConstOrV_Word32_u32_ConstOrV_Word32_u32_77ff7(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64RotateRight => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64RotateRight_ConstOrV_Word64_usize_ConstOrV_Word32_u32_7e284(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt32AddCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32AddCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_816c5(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt64AddCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64AddCheckOverflow_ConstOrV_Word64_usize_ConstOrV_Word64_usize_0ec59(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kInt32SubCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32SubCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_2e360(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt64SubCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64SubCheckOverflow_ConstOrV_Word64_usize_ConstOrV_Word64_usize_d9159(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kInt32MulCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32MulCheckOverflow_ConstOrV_Word32_u32_ConstOrV_Word32_u32_60c6d(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt64MulCheckOverflow => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64MulCheckOverflow_ConstOrV_Word64_usize_ConstOrV_Word64_usize_4b067(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b5e92(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kWord64Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_aeb1c(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kWord32NotEqual => return Self::Word32NotEqual(this, V::<WordWithBits<32>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kWord64NotEqual => return Self::Word64NotEqual(this, V::<WordWithBits<64>>::new_OpIndex(left), V::<WordWithBits<64>>::new_OpIndex(right)).base,
            ts_binop::kInt32LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a8b6d(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt32LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_47574(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kUint32LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c1bdd(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kUint32LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_04e57(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(left), ConstOrV_Word32_u32::turboshaft_new_OpIndex_OpIndex_887_38752(right)).base,
            ts_binop::kInt32GreaterThanOrEqual => return Self::Int32GreaterThanOrEqual(this, V::<WordWithBits<32>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kInt32GreaterThan => return Self::Int32GreaterThan(this, V::<WordWithBits<32>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kUint32GreaterThanOrEqual => return Self::Uint32GreaterThanOrEqual(this, V::<WordWithBits<32>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kUint32GreaterThan => return Self::Uint32GreaterThan(this, V::<WordWithBits<32>>::new_OpIndex(left), V::<WordWithBits<32>>::new_OpIndex(right)).base,
            ts_binop::kInt64LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_d6b00(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kInt64LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_05623(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kUint64LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_b9f81(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kUint64LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_31266(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(left), ConstOrV_Word64_usize::turboshaft_new_OpIndex_OpIndex_887_34915(right)).base,
            ts_binop::kInt64GreaterThanOrEqual => return Self::Int64GreaterThanOrEqual(this, V::<WordWithBits<64>>::new_OpIndex(left), V::<WordWithBits<64>>::new_OpIndex(right)).base,
            ts_binop::kInt64GreaterThan => return Self::Int64GreaterThan(this, V::<WordWithBits<64>>::new_OpIndex(left), V::<WordWithBits<64>>::new_OpIndex(right)).base,
            ts_binop::kUint64GreaterThanOrEqual => return Self::Uint64GreaterThanOrEqual(this, V::<WordWithBits<64>>::new_OpIndex(left), V::<WordWithBits<64>>::new_OpIndex(right)).base,
            ts_binop::kUint64GreaterThan => return Self::Uint64GreaterThan(this, V::<WordWithBits<64>>::new_OpIndex(left), V::<WordWithBits<64>>::new_OpIndex(right)).base,
            ts_binop::kFloat64Add => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float64Add_ConstOrV_Float64_f64_ConstOrV_Float64_f64_80cf1(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(left), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(right)).base,
            ts_binop::kFloat32Add => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32Add_ConstOrV_Float32_f32_ConstOrV_Float32_f32_e0a4a(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(left), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(right)).base,
            ts_binop::kFloat64Sub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float64Sub_ConstOrV_Float64_f64_ConstOrV_Float64_f64_45d6a(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(left), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(right)).base,
            ts_binop::kFloat32Sub => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32Sub_ConstOrV_Float32_f32_ConstOrV_Float32_f32_efe73(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(left), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(right)).base,
            ts_binop::kFloat64Mul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float64Mul_ConstOrV_Float64_f64_ConstOrV_Float64_f64_97b74(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(left), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(right)).base,
            ts_binop::kFloat32Mul => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32Mul_ConstOrV_Float32_f32_ConstOrV_Float32_f32_4405b(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(left), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(right)).base,
            ts_binop::kFloat64Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float64Div_ConstOrV_Float64_f64_ConstOrV_Float64_f64_43d34(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(left), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(right)).base,
            ts_binop::kFloat32Div => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32Div_ConstOrV_Float32_f32_ConstOrV_Float32_f32_17deb(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(left), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(right)).base,
            ts_binop::kFloat64Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float64Equal_ConstOrV_Float64_f64_ConstOrV_Float64_f64_bd5a3(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(left), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(right)).base,
            ts_binop::kFloat64LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float64LessThan_ConstOrV_Float64_f64_ConstOrV_Float64_f64_ad4db(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(left), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(right)).base,
            ts_binop::kFloat64LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float64LessThanOrEqual_ConstOrV_Float64_f64_ConstOrV_Float64_f64_55fb0(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(left), ConstOrV_Float64_f64::turboshaft_new_OpIndex_OpIndex_887_97efc(right)).base,
            ts_binop::kFloat32Equal => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32Equal_ConstOrV_Float32_f32_ConstOrV_Float32_f32_d3a6a(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(left), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(right)).base,
            ts_binop::kFloat32LessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32LessThan_ConstOrV_Float32_f32_ConstOrV_Float32_f32_a607c(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(left), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(right)).base,
            ts_binop::kFloat32LessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Float32LessThanOrEqual_ConstOrV_Float32_f32_ConstOrV_Float32_f32_95f89(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(left), ConstOrV_Float32_f32::turboshaft_new_OpIndex_OpIndex_887_25cfa(right)).base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    /// Some helpers to have the same interface as the Turbofan instruction
    /// selector test had.
    #[inline]
    pub unsafe fn Int32Constant(this: *mut Self, c: i32) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32Constant_i32_6daa8(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            c,
        )
    }

    #[inline]
    pub unsafe fn Int64Constant(this: *mut Self, c: isize) -> V<WordWithBits<64>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64Constant_isize_7ea2d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            c,
        )
    }

    #[inline]
    pub unsafe fn Word32BinaryNot(this: *mut Self, a: V<WordWithBits<32>>) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b5e92(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new(0))
    }

    #[inline]
    pub unsafe fn Word32NotEqual(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        Self::Word32BinaryNot(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word32Equal_ConstOrV_Word32_u32_ConstOrV_Word32_u32_b5e92(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::new_Word32(a), ConstOrV_Word32_u32::new_Word32(b)))
    }

    #[inline]
    pub unsafe fn Word64NotEqual(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        Self::Word32BinaryNot(this, AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Word64Equal_ConstOrV_Word64_usize_ConstOrV_Word64_usize_aeb1c(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::new_Word64(a), ConstOrV_Word64_usize::new_Word64(b)))
    }

    #[inline]
    pub unsafe fn Int32GreaterThanOrEqual(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_47574(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Uint32GreaterThanOrEqual(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint32LessThanOrEqual_ConstOrV_Word32_u32_ConstOrV_Word32_u32_04e57(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Int32GreaterThan(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_a8b6d(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Uint32GreaterThan(
        this: *mut Self,
        a: V<WordWithBits<32>>,
        b: V<WordWithBits<32>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint32LessThan_ConstOrV_Word32_u32_ConstOrV_Word32_u32_c1bdd(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word32_u32::new_Word32(b), ConstOrV_Word32_u32::new_Word32(a))
    }

    #[inline]
    pub unsafe fn Int64GreaterThanOrEqual(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_05623(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::new_Word64(b), ConstOrV_Word64_usize::new_Word64(a))
    }

    #[inline]
    pub unsafe fn Uint64GreaterThanOrEqual(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint64LessThanOrEqual_ConstOrV_Word64_usize_ConstOrV_Word64_usize_31266(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::new_Word64(b), ConstOrV_Word64_usize::new_Word64(a))
    }

    #[inline]
    pub unsafe fn Int64GreaterThan(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Int64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_d6b00(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::new_Word64(b), ConstOrV_Word64_usize::new_Word64(a))
    }

    #[inline]
    pub unsafe fn Uint64GreaterThan(
        this: *mut Self,
        a: V<WordWithBits<64>>,
        b: V<WordWithBits<64>>,
    ) -> V<WordWithBits<32>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Uint64LessThan_ConstOrV_Word64_usize_ConstOrV_Word64_usize_b9f81(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, ConstOrV_Word64_usize::new_Word64(b), ConstOrV_Word64_usize::new_Word64(a))
    }

    #[inline]
    pub unsafe fn Parameter(this: *mut Self, index: i32) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_b724e(&raw mut (*(this as *mut Assembler_bf97)).base_LoadStoreSimplificationReducer_e645.base.base.base.base, index, RegisterRepresentation::FromMachineType(CallDescriptor::GetParameterType(Self::call_descriptor(this), index as usize)), std::ptr::null::<i8>())
    }

    #[inline]
    pub unsafe fn Parameter_424<const N: usize>(this: *mut Self, index: i32) -> V<WordWithBits<N>> {
        let rep = RegisterRepresentation::FromMachineType(CallDescriptor::GetParameterType(
            Self::call_descriptor(this),
            index as usize,
        ));
        V::<WordWithBits<N>>::new_OpIndex(AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Parameter_i32_RegisterRepresentation_i8_ptr_b724e(&raw mut (*(this as *mut Assembler_bf97)).base_LoadStoreSimplificationReducer_e645.base.base.base.base, index, rep, std::ptr::null::<i8>()))
    }

    #[inline]
    pub unsafe fn Phi_OpIndex_OpIndex_void(
        this: *mut Self,
        rep: MachineRepresentation,
        inputs: OpIndex,
        inputs_3: OpIndex,
    ) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Phi_initializer_list_OpIndex_RegisterRepresentation_38913(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, initializer_list::<OpIndex> { __begin_: &[inputs, inputs_3] as *const [OpIndex; 2] as *const OpIndex, __size_: 2 }, RegisterRepresentation::FromMachineRepresentation(rep))
    }

    #[inline]
    pub unsafe fn Phi_OpIndex_void(this: *mut Self, rep: MachineRepresentation, inputs: OpIndex) -> OpIndex {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Phi_initializer_list_OpIndex_RegisterRepresentation_38913(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, initializer_list::<OpIndex> { __begin_: &[inputs] as *const [OpIndex; 1] as *const OpIndex, __size_: 1 }, RegisterRepresentation::FromMachineRepresentation(rep))
    }

    #[inline]
    pub unsafe fn Load_OpIndex(this: *mut Self, type_: MachineType, base: OpIndex, index: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::FromMachineType(type_);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_68881(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, base, OptionalOpIndex::new_OpIndex(index), LoadOp_Kind::RawAligned(), mem_rep, mem_rep.ToRegisterRepresentation(), 0, 0)
    }

    #[inline]
    pub unsafe fn Load(this: *mut Self, type_: MachineType, base: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::FromMachineType(type_);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Load_OpIndex_Kind_MemoryRepresentation_i32_5eb79(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, base, LoadOp_Kind::RawAligned(), mem_rep, 0)
    }

    #[inline]
    pub unsafe fn LoadImmutable(this: *mut Self, type_: MachineType, base: OpIndex, index: OpIndex) -> OpIndex {
        let mem_rep = MemoryRepresentation::FromMachineType(type_);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Load_OpIndex_OptionalOpIndex_Kind_MemoryRepresentati_46b41(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, base, OptionalOpIndex::new_OpIndex(index), LoadOp_Kind::RawAligned().Immutable(), mem_rep, 0, 0)
    }

    #[inline]
    pub unsafe fn Store(
        this: *mut Self,
        rep: MachineRepresentation,
        base: OpIndex,
        index: OpIndex,
        value: OpIndex,
        write_barrier: WriteBarrierKind,
    ) {
        let mem_rep = MemoryRepresentation::FromMachineRepresentation(rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Store_OpIndex_OptionalOpIndex_OpIndex_Kind_MemoryRepr_f9576(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, base, OptionalOpIndex::new_OpIndex(index), value, LoadOp_Kind::RawAligned(), mem_rep, write_barrier, 0, 0, false, kTrustedPointerNullTag);
    }

    #[inline]
    pub unsafe fn Projection(this: *mut Self, input: OpIndex, index: i32) -> OpIndex {
        let input_op =
            Graph::Get(Assembler_bf97::output_graph(this as *const Assembler_bf97), input) as *const Operation;
        let tuple = Operation::turboshaft_TryCast_const_1024_c504d::<
            MakeTupleOp,
            { OperationT::<MakeTupleOp>::turboshaft_opcode_59994 },
        >(input_op);
        if !tuple.is_null() {
            return OperationT::<MakeTupleOp>::turboshaft_input_usize_const_9de28(
                tuple as *const OperationT<MakeTupleOp>,
                index as usize,
            )
            .base;
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Projection_V_Any_u16_RegisterRepresentation_db241(&raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base, V::<Any>::new_OpIndex(input), index as u16, *Operation::outputs_rep(input_op).op_index(index as usize)).base
    }

    #[inline]
    pub unsafe fn I16x8Splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Splat_V_Any_Kind_89243(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            V::<Any>::new_OpIndex(input),
            simd128_splat_op_kind::kI16x8,
        )
    }

    #[inline]
    pub unsafe fn I32x4Splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Splat_V_Any_Kind_89243(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            V::<Any>::new_OpIndex(input),
            simd128_splat_op_kind::kI32x4,
        )
    }

    #[inline]
    pub unsafe fn I64x2Splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Splat_V_Any_Kind_89243(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            V::<Any>::new_OpIndex(input),
            simd128_splat_op_kind::kI64x2,
        )
    }

    #[inline]
    pub unsafe fn I8x16Splat(this: *mut Self, input: OpIndex) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Splat_V_Any_Kind_89243(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            V::<Any>::new_OpIndex(input),
            simd128_splat_op_kind::kI8x16,
        )
    }

    #[inline]
    pub unsafe fn F16x8Add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Add,
        )
    }

    #[inline]
    pub unsafe fn F16x8Div(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Div,
        )
    }

    #[inline]
    pub unsafe fn F16x8Eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Eq,
        )
    }

    #[inline]
    pub unsafe fn F16x8Le(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Le,
        )
    }

    #[inline]
    pub unsafe fn F16x8Lt(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Lt,
        )
    }

    #[inline]
    pub unsafe fn F16x8Max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Max,
        )
    }

    #[inline]
    pub unsafe fn F16x8Min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Min,
        )
    }

    #[inline]
    pub unsafe fn F16x8Mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Mul,
        )
    }

    #[inline]
    pub unsafe fn F16x8Ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Ne,
        )
    }

    #[inline]
    pub unsafe fn F16x8Pmax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Pmax,
        )
    }

    #[inline]
    pub unsafe fn F16x8Pmin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Pmin,
        )
    }

    #[inline]
    pub unsafe fn F16x8Sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF16x8Sub,
        )
    }

    #[inline]
    pub unsafe fn F32x4Add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Add,
        )
    }

    #[inline]
    pub unsafe fn F32x4Div(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Div,
        )
    }

    #[inline]
    pub unsafe fn F32x4Eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Eq,
        )
    }

    #[inline]
    pub unsafe fn F32x4Le(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Le,
        )
    }

    #[inline]
    pub unsafe fn F32x4Lt(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Lt,
        )
    }

    #[inline]
    pub unsafe fn F32x4Max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Max,
        )
    }

    #[inline]
    pub unsafe fn F32x4Min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Min,
        )
    }

    #[inline]
    pub unsafe fn F32x4Mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Mul,
        )
    }

    #[inline]
    pub unsafe fn F32x4Ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Ne,
        )
    }

    #[inline]
    pub unsafe fn F32x4Pmax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Pmax,
        )
    }

    #[inline]
    pub unsafe fn F32x4Pmin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Pmin,
        )
    }

    #[inline]
    pub unsafe fn F32x4RelaxedMax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4RelaxedMax,
        )
    }

    #[inline]
    pub unsafe fn F32x4RelaxedMin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4RelaxedMin,
        )
    }

    #[inline]
    pub unsafe fn F32x4Sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF32x4Sub,
        )
    }

    #[inline]
    pub unsafe fn F64x2Add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Add,
        )
    }

    #[inline]
    pub unsafe fn F64x2Div(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Div,
        )
    }

    #[inline]
    pub unsafe fn F64x2Eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Eq,
        )
    }

    #[inline]
    pub unsafe fn F64x2Le(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Le,
        )
    }

    #[inline]
    pub unsafe fn F64x2Lt(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Lt,
        )
    }

    #[inline]
    pub unsafe fn F64x2Max(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Max,
        )
    }

    #[inline]
    pub unsafe fn F64x2Min(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Min,
        )
    }

    #[inline]
    pub unsafe fn F64x2Mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Mul,
        )
    }

    #[inline]
    pub unsafe fn F64x2Ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Ne,
        )
    }

    #[inline]
    pub unsafe fn F64x2Pmax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Pmax,
        )
    }

    #[inline]
    pub unsafe fn F64x2Pmin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Pmin,
        )
    }

    #[inline]
    pub unsafe fn F64x2RelaxedMax(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2RelaxedMax,
        )
    }

    #[inline]
    pub unsafe fn F64x2RelaxedMin(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2RelaxedMin,
        )
    }

    #[inline]
    pub unsafe fn F64x2Sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kF64x2Sub,
        )
    }

    #[inline]
    pub unsafe fn I16x8Add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8Add,
        )
    }

    #[inline]
    pub unsafe fn I16x8AddSatS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8AddSatS,
        )
    }

    #[inline]
    pub unsafe fn I16x8AddSatU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8AddSatU,
        )
    }

    #[inline]
    pub unsafe fn I16x8DotI8x16I7x16S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8DotI8x16I7x16S,
        )
    }

    #[inline]
    pub unsafe fn I16x8Eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8Eq,
        )
    }

    #[inline]
    pub unsafe fn I16x8ExtMulHighI8x16S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8ExtMulHighI8x16S,
        )
    }

    #[inline]
    pub unsafe fn I16x8ExtMulHighI8x16U(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8ExtMulHighI8x16U,
        )
    }

    #[inline]
    pub unsafe fn I16x8ExtMulLowI8x16S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8ExtMulLowI8x16S,
        )
    }

    #[inline]
    pub unsafe fn I16x8ExtMulLowI8x16U(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8ExtMulLowI8x16U,
        )
    }

    #[inline]
    pub unsafe fn I16x8GeS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8GeS,
        )
    }

    #[inline]
    pub unsafe fn I16x8GeU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8GeU,
        )
    }

    #[inline]
    pub unsafe fn I16x8GtS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8GtS,
        )
    }

    #[inline]
    pub unsafe fn I16x8GtU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8GtU,
        )
    }

    #[inline]
    pub unsafe fn I16x8MaxS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8MaxS,
        )
    }

    #[inline]
    pub unsafe fn I16x8MaxU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8MaxU,
        )
    }

    #[inline]
    pub unsafe fn I16x8MinS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8MinS,
        )
    }

    #[inline]
    pub unsafe fn I16x8MinU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8MinU,
        )
    }

    #[inline]
    pub unsafe fn I16x8Mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8Mul,
        )
    }

    #[inline]
    pub unsafe fn I16x8Ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8Ne,
        )
    }

    #[inline]
    pub unsafe fn I16x8Q15MulRSatS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8Q15MulRSatS,
        )
    }

    #[inline]
    pub unsafe fn I16x8RelaxedQ15MulRS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8RelaxedQ15MulRS,
        )
    }

    #[inline]
    pub unsafe fn I16x8RoundingAverageU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8RoundingAverageU,
        )
    }

    #[inline]
    pub unsafe fn I16x8SConvertI32x4(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8SConvertI32x4,
        )
    }

    #[inline]
    pub unsafe fn I16x8Sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8Sub,
        )
    }

    #[inline]
    pub unsafe fn I16x8SubSatS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8SubSatS,
        )
    }

    #[inline]
    pub unsafe fn I16x8SubSatU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8SubSatU,
        )
    }

    #[inline]
    pub unsafe fn I16x8UConvertI32x4(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI16x8UConvertI32x4,
        )
    }

    #[inline]
    pub unsafe fn I32x4Add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4Add,
        )
    }

    #[inline]
    pub unsafe fn I32x4AddPairwise(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4AddPairwise,
        )
    }

    #[inline]
    pub unsafe fn I32x4DotI16x8S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4DotI16x8S,
        )
    }

    #[inline]
    pub unsafe fn I32x4DotI8x16S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4DotI8x16S,
        )
    }

    #[inline]
    pub unsafe fn I32x4Eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4Eq,
        )
    }

    #[inline]
    pub unsafe fn I32x4ExtMulHighI16x8S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4ExtMulHighI16x8S,
        )
    }

    #[inline]
    pub unsafe fn I32x4ExtMulHighI16x8U(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4ExtMulHighI16x8U,
        )
    }

    #[inline]
    pub unsafe fn I32x4ExtMulLowI16x8S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4ExtMulLowI16x8S,
        )
    }

    #[inline]
    pub unsafe fn I32x4ExtMulLowI16x8U(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4ExtMulLowI16x8U,
        )
    }

    #[inline]
    pub unsafe fn I32x4GeS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4GeS,
        )
    }

    #[inline]
    pub unsafe fn I32x4GeU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4GeU,
        )
    }

    #[inline]
    pub unsafe fn I32x4GtS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4GtS,
        )
    }

    #[inline]
    pub unsafe fn I32x4GtU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4GtU,
        )
    }

    #[inline]
    pub unsafe fn I32x4MaxS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4MaxS,
        )
    }

    #[inline]
    pub unsafe fn I32x4MaxU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4MaxU,
        )
    }

    #[inline]
    pub unsafe fn I32x4MinS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4MinS,
        )
    }

    #[inline]
    pub unsafe fn I32x4MinU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4MinU,
        )
    }

    #[inline]
    pub unsafe fn I32x4Mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4Mul,
        )
    }

    #[inline]
    pub unsafe fn I32x4Ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4Ne,
        )
    }

    #[inline]
    pub unsafe fn I32x4Sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI32x4Sub,
        )
    }

    #[inline]
    pub unsafe fn I64x2Add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2Add,
        )
    }

    #[inline]
    pub unsafe fn I64x2Eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2Eq,
        )
    }

    #[inline]
    pub unsafe fn I64x2ExtMulHighI32x4S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2ExtMulHighI32x4S,
        )
    }

    #[inline]
    pub unsafe fn I64x2ExtMulHighI32x4U(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2ExtMulHighI32x4U,
        )
    }

    #[inline]
    pub unsafe fn I64x2ExtMulLowI32x4S(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2ExtMulLowI32x4S,
        )
    }

    #[inline]
    pub unsafe fn I64x2ExtMulLowI32x4U(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2ExtMulLowI32x4U,
        )
    }

    #[inline]
    pub unsafe fn I64x2GeS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2GeS,
        )
    }

    #[inline]
    pub unsafe fn I64x2GtS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2GtS,
        )
    }

    #[inline]
    pub unsafe fn I64x2Mul(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2Mul,
        )
    }

    #[inline]
    pub unsafe fn I64x2Ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2Ne,
        )
    }

    #[inline]
    pub unsafe fn I64x2Sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI64x2Sub,
        )
    }

    #[inline]
    pub unsafe fn I8x16Add(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16Add,
        )
    }

    #[inline]
    pub unsafe fn I8x16AddSatS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16AddSatS,
        )
    }

    #[inline]
    pub unsafe fn I8x16AddSatU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16AddSatU,
        )
    }

    #[inline]
    pub unsafe fn I8x16Eq(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16Eq,
        )
    }

    #[inline]
    pub unsafe fn I8x16GeS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16GeS,
        )
    }

    #[inline]
    pub unsafe fn I8x16GeU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16GeU,
        )
    }

    #[inline]
    pub unsafe fn I8x16GtS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16GtS,
        )
    }

    #[inline]
    pub unsafe fn I8x16GtU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16GtU,
        )
    }

    #[inline]
    pub unsafe fn I8x16MaxS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16MaxS,
        )
    }

    #[inline]
    pub unsafe fn I8x16MaxU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16MaxU,
        )
    }

    #[inline]
    pub unsafe fn I8x16MinS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16MinS,
        )
    }

    #[inline]
    pub unsafe fn I8x16MinU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16MinU,
        )
    }

    #[inline]
    pub unsafe fn I8x16Ne(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16Ne,
        )
    }

    #[inline]
    pub unsafe fn I8x16RelaxedSwizzle(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16RelaxedSwizzle,
        )
    }

    #[inline]
    pub unsafe fn I8x16RoundingAverageU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16RoundingAverageU,
        )
    }

    #[inline]
    pub unsafe fn I8x16SConvertI16x8(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16SConvertI16x8,
        )
    }

    #[inline]
    pub unsafe fn I8x16Sub(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16Sub,
        )
    }

    #[inline]
    pub unsafe fn I8x16SubSatS(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16SubSatS,
        )
    }

    #[inline]
    pub unsafe fn I8x16SubSatU(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16SubSatU,
        )
    }

    #[inline]
    pub unsafe fn I8x16Swizzle(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16Swizzle,
        )
    }

    #[inline]
    pub unsafe fn I8x16UConvertI16x8(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kI8x16UConvertI16x8,
        )
    }

    #[inline]
    pub unsafe fn S128And(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kS128And,
        )
    }

    #[inline]
    pub unsafe fn S128AndNot(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kS128AndNot,
        )
    }

    #[inline]
    pub unsafe fn S128Or(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kS128Or,
        )
    }

    #[inline]
    pub unsafe fn S128Xor(
        this: *mut Self,
        left: V<WordWithBits<128>>,
        right: V<WordWithBits<128>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Binop_V_Simd128_V_Simd128_Kind_50837(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            left,
            right,
            simd128_binop_op_kind::kS128Xor,
        )
    }

    #[inline]
    pub unsafe fn F16x8Ceil(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kF16x8Ceil,
        )
    }

    #[inline]
    pub unsafe fn F16x8Floor(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kF16x8Floor,
        )
    }

    #[inline]
    pub unsafe fn F16x8NearestInt(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kF16x8NearestInt,
        )
    }

    #[inline]
    pub unsafe fn F16x8Sqrt(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kF16x8Sqrt,
        )
    }

    #[inline]
    pub unsafe fn F16x8Trunc(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kF16x8Trunc,
        )
    }

    #[inline]
    pub unsafe fn F32x4UConvertI32x4(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kF32x4UConvertI32x4,
        )
    }

    #[inline]
    pub unsafe fn F64x2PromoteLowF32x4(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kF64x2PromoteLowF32x4,
        )
    }

    #[inline]
    pub unsafe fn I32x4UConvertI16x8Low(this: *mut Self, input: V<WordWithBits<128>>) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Unary_V_Simd128_Kind_0f48d(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            simd128_unary_op_kind::kI32x4UConvertI16x8Low,
        )
    }

    #[inline]
    pub unsafe fn I16x8Shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI16x8Shl,
        )
    }

    #[inline]
    pub unsafe fn I16x8ShrS(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI16x8ShrS,
        )
    }

    #[inline]
    pub unsafe fn I16x8ShrU(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI16x8ShrU,
        )
    }

    #[inline]
    pub unsafe fn I32x4Shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI32x4Shl,
        )
    }

    #[inline]
    pub unsafe fn I32x4ShrS(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI32x4ShrS,
        )
    }

    #[inline]
    pub unsafe fn I32x4ShrU(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI32x4ShrU,
        )
    }

    #[inline]
    pub unsafe fn I64x2Shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI64x2Shl,
        )
    }

    #[inline]
    pub unsafe fn I64x2ShrS(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI64x2ShrS,
        )
    }

    #[inline]
    pub unsafe fn I64x2ShrU(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI64x2ShrU,
        )
    }

    #[inline]
    pub unsafe fn I8x16Shl(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI8x16Shl,
        )
    }

    #[inline]
    pub unsafe fn I8x16ShrS(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI8x16ShrS,
        )
    }

    #[inline]
    pub unsafe fn I8x16ShrU(
        this: *mut Self,
        input: V<WordWithBits<128>>,
        shift: V<WordWithBits<32>>,
    ) -> V<WordWithBits<128>> {
        AssemblerOpInterface::<ReducerBase<GraphEmitter_aafa>>::turboshaft_Simd128Shift_V_Simd128_V_Word32_Kind_6ac47(
            &raw mut (*this).base.base_LoadStoreSimplificationReducer_e645.base.base.base.base,
            input,
            shift,
            simd128_shift_op_kind::kI8x16ShrU,
        )
    }

    #[inline]
    pub unsafe fn MakeCallDescriptor(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 0);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, return_type);
        Self::MakeSimpleCallDescriptor(zone, SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder))
    }

    #[inline]
    pub unsafe fn MakeCallDescriptor_MachineType_570e(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_4: MachineType,
        parameter_type_5: MachineType,
        parameter_type_6: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 4);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, return_type);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type_4);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type_5);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type_6);
        Self::MakeSimpleCallDescriptor(zone, SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder))
    }

    #[inline]
    pub unsafe fn MakeCallDescriptor_MachineType_89ee(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_4: MachineType,
        parameter_type_5: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 3);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, return_type);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type_4);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type_5);
        Self::MakeSimpleCallDescriptor(zone, SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder))
    }

    #[inline]
    pub unsafe fn MakeCallDescriptor_MachineType_MachineType(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
        parameter_type_4: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 2);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, return_type);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type_4);
        Self::MakeSimpleCallDescriptor(zone, SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder))
    }

    #[inline]
    pub unsafe fn MakeCallDescriptor_MachineType(
        this: *mut Self,
        zone: *mut Zone,
        return_type: MachineType,
        parameter_type: MachineType,
    ) -> *mut CallDescriptor {
        let mut builder = SignatureBuilder_MachineSignature_MachineType::new(zone, 1, 1);
        SignatureBuilder_MachineSignature_MachineType::AddReturn(&raw mut builder, return_type);
        SignatureBuilder_MachineSignature_MachineType::AddParam(&raw mut builder, parameter_type);
        Self::MakeSimpleCallDescriptor(zone, SignatureBuilder_MachineSignature_MachineType::Get(&raw const builder))
    }

    #[inline]
    pub unsafe fn Init(this: *mut Self) {
        // We reset the graph since the StreamBuilder is meant to create a new
        // fresh graph.
        Graph::Reset(TurboshaftInstructionSelectorTest::graph((*this).test_));
        // We bind a block right at the start so that test can start emitting
        // operations without always needing to bind a block first.
        let start_block = Assembler_bf97::NewBlock(this as *mut Assembler_bf97);
        Assembler_bf97::Bind(this as *mut Assembler_bf97, start_block, SourceLocation::CurrentIfDebug());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTest_Stream {
    pub constants_: map_i32_Constant,
    pub immediates_: map_i32_Constant,
    pub instructions_: __Cr_deque_04573<*mut Instruction>,
    pub instruction_blocks_: *mut ZoneVector<*mut InstructionBlock>,
    pub doubles_: set_i32,
    pub references_: set_i32,
    pub virtual_registers_: map_u32_i32,
    pub deoptimization_entries_: __Cr_deque_04573<*mut FrameStateDescriptor>,
}

impl rt::Destroy for TurboshaftInstructionSelectorTest_Stream {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboshaftInstructionSelectorTest_Stream) {
        TurboshaftInstructionSelectorTest_Stream::dtor(this)
    }
}

impl TurboshaftInstructionSelectorTest_Stream {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        map_i32_Constant::ctor(&raw mut (*this).constants_);
        map_i32_Constant::ctor(&raw mut (*this).immediates_);
        (*this).instructions_ = __Cr_deque_04573::<*mut Instruction>::new();
        set_i32::ctor(&raw mut (*this).doubles_);
        set_i32::ctor(&raw mut (*this).references_);
        map_u32_i32::ctor(&raw mut (*this).virtual_registers_);
        (*this).deoptimization_entries_ = __Cr_deque_04573::<*mut FrameStateDescriptor>::new();
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_deque_04573::<*mut FrameStateDescriptor>::__Cr_dtor_9932f::<64, 64>(
            &raw mut (*this).deoptimization_entries_,
        );
        map_u32_i32::__Cr_dtor_d26fd(&raw mut (*this).virtual_registers_);
        set_i32::__Cr_dtor_92975(&raw mut (*this).references_);
        set_i32::__Cr_dtor_92975(&raw mut (*this).doubles_);
        __Cr_deque_04573::<*mut Instruction>::__Cr_dtor_9932f::<64, 64>(&raw mut (*this).instructions_);
        map_i32_Constant::__Cr_dtor_d75ed(&raw mut (*this).immediates_);
        map_i32_Constant::__Cr_dtor_d75ed(&raw mut (*this).constants_);
    }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __Cr_deque_04573::<*mut Instruction>::size(&raw const (*this).instructions_)
    }

    #[inline]
    pub unsafe fn op_index(this: *const Self, index: usize) -> *const Instruction {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_usize_usize(
                &raw mut gtest_ar,
                c"index".as_ptr(),
                c"size()".as_ptr(),
                &raw const index,
                &Self::size(this),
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
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h".as_ptr(),
                        597,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        *__Cr_deque_04573::<*mut Instruction>::op_index_const::<64>(&raw const (*this).instructions_, index)
    }

    #[inline]
    pub unsafe fn BlockAt(this: *mut Self, index: usize) -> *const InstructionBlock {
        *ZoneVector::<*mut InstructionBlock>::at((*this).instruction_blocks_, index)
    }

    #[inline]
    pub unsafe fn IsDouble_OpIndex(this: *const Self, index: OpIndex) -> bool {
        Self::IsDouble(this, Self::ToVreg(this, index))
    }

    #[inline]
    pub unsafe fn IsReference_OpIndex(this: *const Self, index: OpIndex) -> bool {
        Self::IsReference(this, Self::ToVreg(this, index))
    }

    #[inline]
    pub unsafe fn ToFloat32(this: *const Self, operand: *const InstructionOperand) -> f32 {
        Self::ToConstant(this, operand).ToFloat32()
    }

    #[inline]
    pub unsafe fn ToInt32(this: *const Self, operand: *const InstructionOperand) -> i32 {
        Self::ToConstant(this, operand).ToInt32()
    }

    #[inline]
    pub unsafe fn ToVreg_InstructionOperand_ptr(this: *const Self, operand: *const InstructionOperand) -> i32 {
        if (*operand).IsConstant() {
            return (*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(operand)).virtual_register();
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                &raw mut gtest_ar,
                c"InstructionOperand::UNALLOCATED".as_ptr(),
                c"operand->kind()".as_ptr(),
                &InstructionOperand::UNALLOCATED,
                &(*operand).kind(),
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
                        c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h".as_ptr(),
                        648,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(operand)).virtual_register()
    }

    #[inline]
    pub unsafe fn IsDouble(this: *const Self, virtual_register: i32) -> bool {
        __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(
            set_i32::find_i32_ref_const(&raw const (*this).doubles_, &raw const virtual_register),
            set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32>>(&raw const (*this).doubles_),
        )
    }

    #[inline]
    pub unsafe fn IsReference(this: *const Self, virtual_register: i32) -> bool {
        __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(
            set_i32::find_i32_ref_const(&raw const (*this).references_, &raw const virtual_register),
            set_i32::__Cr_end_const_3a711::<__Cr___tree_node_51565<i32>>(&raw const (*this).references_),
        )
    }

    #[inline]
    pub unsafe fn ToConstant(this: *const Self, operand: *const InstructionOperand) -> Constant {
        let i: __map_const_iterator<__tree_const_iterator_8b6e>;
        if (*operand).IsConstant() {
            i = map_i32_Constant::__Cr_find_i32_ref_const_6d0b8(
                &raw const (*this).constants_,
                &(*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(operand)).virtual_register(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"ConstantOperand::cast(operand)->virtual_register()".as_ptr(),
                    c"i->first".as_ptr(),
                    &(*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(operand)).virtual_register(),
                    &raw const (*__map_const_iterator::<__tree_const_iterator_8b6e>::__Cr_op_arrow_const_d574b(
                        &raw const i,
                    ))
                    .first,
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
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                .as_ptr(),
                            686,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(__Cr_op_eq_T_T_70eaf::<
                        i32,
                        Constant,
                        __tree_node_caf4,
                    >(
                        map_i32_Constant::end_const::<__tree_node_caf4>(&raw const (*this).constants_),
                        i,
                    )),
                    expected_result: false,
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
                                __data_:
                                    c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                        .as_ptr(),
                                __size_: 80,
                                _of: std::marker::PhantomData,
                            },
                            687,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"constants_.end() == i".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        } else {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_acc55(
                    &raw mut gtest_ar,
                    c"InstructionOperand::IMMEDIATE".as_ptr(),
                    c"operand->kind()".as_ptr(),
                    &InstructionOperand::IMMEDIATE,
                    &(*operand).kind(),
                );
                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_8, Message);
                        rt::temp!(t_10, AssertHelper);
                        Message::ctor(t_8.p());
                        let a_9 = t_8.live() as *const Message;
                        AssertHelper::ctor(
                            t_10.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                .as_ptr(),
                            689,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            let imm = ImmediateOperand::compiler_cast_InstructionOperand_ptr_888c7(operand);
            if (*imm).type_() == ImmediateOperand::INLINE_INT32 {
                return {
                    rt::local!(v_11, Constant);
                    Constant::ctor(v_11, (*imm).inline_int32_value());
                    *v_11
                };
            } else if (*imm).type_() == ImmediateOperand::INLINE_INT64 {
                return Constant::new_isize((*imm).inline_int64_value());
            }
            i = map_i32_Constant::__Cr_find_i32_ref_const_6d0b8(
                &raw const (*this).immediates_,
                &(*imm).indexed_value(),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"imm->indexed_value()".as_ptr(),
                    c"i->first".as_ptr(),
                    &(*imm).indexed_value(),
                    &raw const (*__map_const_iterator::<__tree_const_iterator_8b6e>::__Cr_op_arrow_const_d574b(
                        &raw const i,
                    ))
                    .first,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_12, Message);
                        rt::temp!(t_14, AssertHelper);
                        Message::ctor(t_12.p());
                        let a_13 = t_12.live() as *const Message;
                        AssertHelper::ctor(
                            t_14.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                .as_ptr(),
                            697,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_14.live(), a_13);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(__Cr_op_eq_T_T_70eaf::<
                        i32,
                        Constant,
                        __tree_node_caf4,
                    >(
                        map_i32_Constant::end_const::<__tree_node_caf4>(&raw const (*this).immediates_),
                        i,
                    )),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_18, basic_string<i8>);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_:
                                    c"../../test/unittests/compiler/backend/turboshaft-instruction-selector-unittest.h"
                                        .as_ptr(),
                                __size_: 80,
                                _of: std::marker::PhantomData,
                            },
                            698,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_18.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"immediates_.end() == i".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_18.live()
                            }),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
        }
        (*__map_const_iterator::<__tree_const_iterator_8b6e>::__Cr_op_arrow_const_d574b(&raw const i)).second
    }
}

impl TurboshaftInstructionSelectorTest {
    #[inline]
    pub unsafe fn graph(this: *mut Self) -> *mut Graph { PipelineData::graph((*this).pipeline_data_.op_arrow()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestWithParam_MachineType {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_MachineType: WithParamInterface<MachineType>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorTestWithParam_vtable<T, U> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub SetUp: unsafe fn(*mut U),
    pub TearDown: unsafe fn(*mut U),
    pub TestBody: unsafe fn(*mut U),
    pub Setup: unsafe fn(*mut U) -> *mut Test_Setup_should_be_spelled_SetUp,
    pub _of: std::marker::PhantomData<T>,
}

pub static TurboshaftInstructionSelectorTestWithParam_MachineType_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            MachineType,
            TurboshaftInstructionSelectorTestWithParam_MachineType,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<MachineType>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            MachineType,
            TurboshaftInstructionSelectorTestWithParam_MachineType,
        > {
            destroy: TurboshaftInstructionSelectorTestWithParam_MachineType::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParam_MachineType::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorTestWithParam_MachineType,
            base_WithParamInterface_MachineType
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MachineType> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParam_MachineType::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParam_MachineType,
                    base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorTestWithParam_MachineType)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorTestWithParam_MachineType::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParam_MachineType,
                    base_WithParamInterface_MachineType
                ))
                    as *mut TurboshaftInstructionSelectorTestWithParam_MachineType);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorTestWithParam_MachineType,
                    base_WithParamInterface_MachineType
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorTestWithParam_MachineType {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_MachineType = WithParamInterface::<MachineType>::testing_new_ce5b4();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorTestWithParam_MachineType_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_MachineType.vptr =
            &raw const TurboshaftInstructionSelectorTestWithParam_MachineType_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<MachineType>::testing_dtor_498c5(&raw mut (*this).base_WithParamInterface_MachineType);
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorChangeUint32ToUint64Test {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_BinaryOperation: WithParamInterface<BinaryOperation>,
}

pub static TurboshaftInstructionSelectorChangeUint32ToUint64Test_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            BinaryOperation,
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<BinaryOperation>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            BinaryOperation,
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
        > {
            destroy: TurboshaftInstructionSelectorChangeUint32ToUint64Test::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorChangeUint32ToUint64Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorChangeUint32ToUint64Test,
            base_WithParamInterface_BinaryOperation
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<BinaryOperation> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorChangeUint32ToUint64Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorChangeUint32ToUint64Test,
                    base_WithParamInterface_BinaryOperation
                ))
                    as *mut TurboshaftInstructionSelectorChangeUint32ToUint64Test)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorChangeUint32ToUint64Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorChangeUint32ToUint64Test,
                    base_WithParamInterface_BinaryOperation
                ))
                    as *mut TurboshaftInstructionSelectorChangeUint32ToUint64Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorChangeUint32ToUint64Test,
                    base_WithParamInterface_BinaryOperation
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorChangeUint32ToUint64Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_BinaryOperation = WithParamInterface::<BinaryOperation>::testing_new_2529f();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorChangeUint32ToUint64Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_BinaryOperation.vptr =
            &raw const TurboshaftInstructionSelectorChangeUint32ToUint64Test_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<BinaryOperation>::testing_dtor_2df8d(
            &raw mut (*this).base_WithParamInterface_BinaryOperation,
        );
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorChangeInt32ToInt64Test {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_LoadWithToInt64Extension: WithParamInterface<LoadWithToInt64Extension>,
}

pub static TurboshaftInstructionSelectorChangeInt32ToInt64Test_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            LoadWithToInt64Extension,
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<LoadWithToInt64Extension>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            LoadWithToInt64Extension,
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
        > {
            destroy: TurboshaftInstructionSelectorChangeInt32ToInt64Test::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorChangeInt32ToInt64Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorChangeInt32ToInt64Test,
            base_WithParamInterface_LoadWithToInt64Extension
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<LoadWithToInt64Extension> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorChangeInt32ToInt64Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                    base_WithParamInterface_LoadWithToInt64Extension
                ))
                    as *mut TurboshaftInstructionSelectorChangeInt32ToInt64Test)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorChangeInt32ToInt64Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                    base_WithParamInterface_LoadWithToInt64Extension
                ))
                    as *mut TurboshaftInstructionSelectorChangeInt32ToInt64Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorChangeInt32ToInt64Test,
                    base_WithParamInterface_LoadWithToInt64Extension
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorChangeInt32ToInt64Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_LoadWithToInt64Extension =
            WithParamInterface::<LoadWithToInt64Extension>::testing_new_e0f99();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorChangeInt32ToInt64Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_LoadWithToInt64Extension.vptr =
            &raw const TurboshaftInstructionSelectorChangeInt32ToInt64Test_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<LoadWithToInt64Extension>::testing_dtor_9a816(
            &raw mut (*this).base_WithParamInterface_LoadWithToInt64Extension,
        );
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_MachInst2: WithParamInterface<MachInst2>,
}

pub static TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            MachInst2,
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<MachInst2>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            MachInst2,
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
        > {
            destroy: TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
            base_WithParamInterface_MachInst2
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MachInst2> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                    base_WithParamInterface_MachInst2
                ))
                    as *mut TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                    base_WithParamInterface_MachInst2
                ))
                    as *mut TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test,
                    base_WithParamInterface_MachInst2
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_MachInst2 = WithParamInterface::<MachInst2>::testing_new_94f4d();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_MachInst2.vptr =
            &raw const TurboshaftInstructionSelectorElidedChangeUint32ToUint64Test_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<MachInst2>::testing_dtor_95ad1(&raw mut (*this).base_WithParamInterface_MachInst2);
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorMemoryAccessTest {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_MemoryAccess: WithParamInterface<MemoryAccess>,
}

pub static TurboshaftInstructionSelectorMemoryAccessTest_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<MemoryAccess, TurboshaftInstructionSelectorMemoryAccessTest>,
    >,
    rt::VTable<WithParamInterface_vtable<MemoryAccess>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            MemoryAccess,
            TurboshaftInstructionSelectorMemoryAccessTest,
        > {
            destroy: TurboshaftInstructionSelectorMemoryAccessTest::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorMemoryAccessTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(TurboshaftInstructionSelectorMemoryAccessTest, base_WithParamInterface_MemoryAccess)
            as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<MemoryAccess> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorMemoryAccessTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorMemoryAccessTest,
                    base_WithParamInterface_MemoryAccess
                ))
                    as *mut TurboshaftInstructionSelectorMemoryAccessTest)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorMemoryAccessTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorMemoryAccessTest,
                    base_WithParamInterface_MemoryAccess
                ))
                    as *mut TurboshaftInstructionSelectorMemoryAccessTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorMemoryAccessTest,
                    base_WithParamInterface_MemoryAccess
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorMemoryAccessTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_MemoryAccess = WithParamInterface::<MemoryAccess>::testing_new_39a72();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorMemoryAccessTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_MemoryAccess.vptr =
            &raw const TurboshaftInstructionSelectorMemoryAccessTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<MemoryAccess>::testing_dtor_1ea98(&raw mut (*this).base_WithParamInterface_MemoryAccess);
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorAddSub128Test {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_AddOrSub128: WithParamInterface<AddOrSub128>,
}

pub static TurboshaftInstructionSelectorAddSub128Test_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<AddOrSub128, TurboshaftInstructionSelectorAddSub128Test>,
    >,
    rt::VTable<WithParamInterface_vtable<AddOrSub128>>,
)> =
    rt::Const::new((
        rt::VTable {
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
                AddOrSub128,
                TurboshaftInstructionSelectorAddSub128Test,
            > {
                destroy: TurboshaftInstructionSelectorAddSub128Test::dtor,
                delete: |p0| unsafe {
                    TurboshaftInstructionSelectorAddSub128Test::dtor(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                SetUp: |p0| unsafe {
                    TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
                },
                TearDown: |p0| unsafe {
                    TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
                },
                TestBody: |p0| rt::pure_virtual(),
                Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
                _of: std::marker::PhantomData,
            },
        },
        rt::VTable {
            offset_to_top: -(offset_of!(TurboshaftInstructionSelectorAddSub128Test, base_WithParamInterface_AddOrSub128)
                as isize),
            type_info: std::ptr::null(),
            slots: WithParamInterface_vtable::<AddOrSub128> {
                destroy: |p0| unsafe {
                    TurboshaftInstructionSelectorAddSub128Test::dtor((p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorAddSub128Test,
                        base_WithParamInterface_AddOrSub128
                    ))
                        as *mut TurboshaftInstructionSelectorAddSub128Test)
                },
                delete: |p0| unsafe {
                    TurboshaftInstructionSelectorAddSub128Test::dtor((p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorAddSub128Test,
                        base_WithParamInterface_AddOrSub128
                    ))
                        as *mut TurboshaftInstructionSelectorAddSub128Test);
                    rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                        TurboshaftInstructionSelectorAddSub128Test,
                        base_WithParamInterface_AddOrSub128
                    )) as *mut rt::c_void);
                },
                _of: std::marker::PhantomData,
            },
        },
    ));

impl TurboshaftInstructionSelectorAddSub128Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_AddOrSub128 = WithParamInterface::<AddOrSub128>::testing_new_866f4();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorAddSub128Test_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_AddOrSub128.vptr =
            &raw const TurboshaftInstructionSelectorAddSub128Test_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<AddOrSub128>::testing_dtor_6304a(&raw mut (*this).base_WithParamInterface_AddOrSub128);
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorSIMDArchShuffleTest {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_ArchShuffle: WithParamInterface<ArchShuffle>,
}

pub static TurboshaftInstructionSelectorSIMDArchShuffleTest_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            ArchShuffle,
            TurboshaftInstructionSelectorSIMDArchShuffleTest,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<ArchShuffle>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            ArchShuffle,
            TurboshaftInstructionSelectorSIMDArchShuffleTest,
        > {
            destroy: TurboshaftInstructionSelectorSIMDArchShuffleTest::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDArchShuffleTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorSIMDArchShuffleTest,
            base_WithParamInterface_ArchShuffle
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<ArchShuffle> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDArchShuffleTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDArchShuffleTest,
                    base_WithParamInterface_ArchShuffle
                ))
                    as *mut TurboshaftInstructionSelectorSIMDArchShuffleTest)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDArchShuffleTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDArchShuffleTest,
                    base_WithParamInterface_ArchShuffle
                ))
                    as *mut TurboshaftInstructionSelectorSIMDArchShuffleTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDArchShuffleTest,
                    base_WithParamInterface_ArchShuffle
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorSIMDArchShuffleTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_ArchShuffle = WithParamInterface::<ArchShuffle>::testing_new_0f4cd();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorSIMDArchShuffleTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_ArchShuffle.vptr =
            &raw const TurboshaftInstructionSelectorSIMDArchShuffleTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<ArchShuffle>::testing_dtor_435cd(&raw mut (*this).base_WithParamInterface_ArchShuffle);
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorBranchIfOverflowTest {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_OverflowBinopOp: WithParamInterface<OverflowBinopOp>,
}

pub static TurboshaftInstructionSelectorBranchIfOverflowTest_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            OverflowBinopOp,
            TurboshaftInstructionSelectorBranchIfOverflowTest,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<OverflowBinopOp>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            OverflowBinopOp,
            TurboshaftInstructionSelectorBranchIfOverflowTest,
        > {
            destroy: TurboshaftInstructionSelectorBranchIfOverflowTest::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorBranchIfOverflowTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorBranchIfOverflowTest,
            base_WithParamInterface_OverflowBinopOp
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<OverflowBinopOp> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorBranchIfOverflowTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorBranchIfOverflowTest,
                    base_WithParamInterface_OverflowBinopOp
                ))
                    as *mut TurboshaftInstructionSelectorBranchIfOverflowTest)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorBranchIfOverflowTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorBranchIfOverflowTest,
                    base_WithParamInterface_OverflowBinopOp
                ))
                    as *mut TurboshaftInstructionSelectorBranchIfOverflowTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorBranchIfOverflowTest,
                    base_WithParamInterface_OverflowBinopOp
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorBranchIfOverflowTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_OverflowBinopOp = WithParamInterface::<OverflowBinopOp>::testing_new_fbe36();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorBranchIfOverflowTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_OverflowBinopOp.vptr =
            &raw const TurboshaftInstructionSelectorBranchIfOverflowTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<OverflowBinopOp>::testing_dtor_008b4(
            &raw mut (*this).base_WithParamInterface_OverflowBinopOp,
        );
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_ShuffleWithZeroInput: WithParamInterface<ShuffleWithZeroInput>,
}

pub static TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            ShuffleWithZeroInput,
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<ShuffleWithZeroInput>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            ShuffleWithZeroInput,
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
        > {
            destroy: TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
            base_WithParamInterface_ShuffleWithZeroInput
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<ShuffleWithZeroInput> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                    base_WithParamInterface_ShuffleWithZeroInput
                ))
                    as *mut TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                    base_WithParamInterface_ShuffleWithZeroInput
                ))
                    as *mut TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest,
                    base_WithParamInterface_ShuffleWithZeroInput
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_ShuffleWithZeroInput =
            WithParamInterface::<ShuffleWithZeroInput>::testing_new_4ce6e();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_ShuffleWithZeroInput.vptr =
            &raw const TurboshaftInstructionSelectorSIMDShuffleWithZeroInputTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<ShuffleWithZeroInput>::testing_dtor_ae585(
            &raw mut (*this).base_WithParamInterface_ShuffleWithZeroInput,
        );
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboshaftInstructionSelectorSIMDSwizzleConstantTest {
    pub base_TurboshaftInstructionSelectorTest: TurboshaftInstructionSelectorTest,
    pub base_WithParamInterface_SwizzleConstants: WithParamInterface<SwizzleConstants>,
}

pub static TurboshaftInstructionSelectorSIMDSwizzleConstantTest_VTABLE: rt::Const<(
    rt::VTable<
        TurboshaftInstructionSelectorTestWithParam_vtable<
            SwizzleConstants,
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        >,
    >,
    rt::VTable<WithParamInterface_vtable<SwizzleConstants>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TurboshaftInstructionSelectorTestWithParam_vtable::<
            SwizzleConstants,
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
        > {
            destroy: TurboshaftInstructionSelectorSIMDSwizzleConstantTest::dtor,
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDSwizzleConstantTest::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe {
                TurboshaftInstructionSelectorTest::SetUp(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TearDown: |p0| unsafe {
                TurboshaftInstructionSelectorTest::TearDown(p0 as *mut TurboshaftInstructionSelectorTest)
            },
            TestBody: |p0| rt::pure_virtual(),
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
            _of: std::marker::PhantomData,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(
            TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
            base_WithParamInterface_SwizzleConstants
        ) as isize),
        type_info: std::ptr::null(),
        slots: WithParamInterface_vtable::<SwizzleConstants> {
            destroy: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDSwizzleConstantTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
                    base_WithParamInterface_SwizzleConstants
                ))
                    as *mut TurboshaftInstructionSelectorSIMDSwizzleConstantTest)
            },
            delete: |p0| unsafe {
                TurboshaftInstructionSelectorSIMDSwizzleConstantTest::dtor((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
                    base_WithParamInterface_SwizzleConstants
                ))
                    as *mut TurboshaftInstructionSelectorSIMDSwizzleConstantTest);
                rt::operator_delete((p0 as *mut u8).sub(offset_of!(
                    TurboshaftInstructionSelectorSIMDSwizzleConstantTest,
                    base_WithParamInterface_SwizzleConstants
                )) as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },
));

impl TurboshaftInstructionSelectorSIMDSwizzleConstantTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        TurboshaftInstructionSelectorTest::ctor(this as *mut TurboshaftInstructionSelectorTest);
        (*this).base_WithParamInterface_SwizzleConstants = WithParamInterface::<SwizzleConstants>::testing_new_3bb0c();
        *(this as *mut *const rt::Table) =
            &raw const TurboshaftInstructionSelectorSIMDSwizzleConstantTest_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_WithParamInterface_SwizzleConstants.vptr =
            &raw const TurboshaftInstructionSelectorSIMDSwizzleConstantTest_VTABLE.0.1.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithParamInterface::<SwizzleConstants>::testing_dtor_65b7d(
            &raw mut (*this).base_WithParamInterface_SwizzleConstants,
        );
        TurboshaftInstructionSelectorTest::dtor(this as *mut TurboshaftInstructionSelectorTest);
    }
}
