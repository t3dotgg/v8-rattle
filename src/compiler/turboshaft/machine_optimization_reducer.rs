// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-optimization-reducer.h

use std::ptr;
use crate::instance_types;
use crate::lib::array::array;
use crate::lib::math::{
    abs, abs_f64, ceil_2, floor, isfinite, isfinite_f64, isnan, isnan_f64, isnormal, isnormal_f64, nearbyint, sqrt,
    trunc,
};
use crate::lib::optional::{NULLOPT, OptionalBitfieldCheck_2, optional};
use crate::lib::tuple::{tuple, tuple_2_2};
use crate::lib::utility::swap_mut;
use crate::src::base::bits::{
    count_trailing_zeros, count_trailing_zeros64, is_power_of_two_usize, rotate_left32, rotate_left64, rotate_right32,
    rotate_right64, signed_add_overflow32, signed_add_overflow64, signed_div32, signed_div64, signed_mod32,
    signed_mod64, signed_mul_high32, signed_mul_high64, signed_mul_overflow32, signed_mul_overflow64,
    signed_sub_overflow32, signed_sub_overflow64, unsigned_div32, unsigned_div64, unsigned_mod32, unsigned_mod64,
    unsigned_mul_high32, unsigned_mul_high64, which_power_of_two,
};
use crate::src::base::container_utils::all_of_container_op_index;
use crate::src::base::division_by_constant::{unsigned_division_by_constant_u32, unsigned_division_by_constant_usize};
use crate::src::base::flags::Flags;
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::{cmp_eq_impl_i32_lhs, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::template_meta_programming::list::{
    List1, List1GraphVisitor, List1MachineLoweringReducer, List1ReducerBase, List1RequiredOptimizationReducer,
    List1ValueNumberingReducer, List1_2,
};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::common::globals::{BranchHint, SIMD256_SIZE, has_smi_tag};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId, negate_branch_hint};
use crate::src::compiler::compilation_dependencies::CompilationDependencies;
use crate::src::compiler::globals::MAX_DOUBLE_REPRESENTABLE_INT64;
use crate::src::compiler::heap_refs::{ArrowOperatorHelper, MapRef, ObjectRef, OptionalMapRef, StringRef};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, UnparkedScopeIfNeeded, try_make_ref, try_make_ref_handle_heap_object,
};
use crate::src::compiler::turboshaft::{assembler, copying_phase, index, utils};
use crate::src::compiler::turboshaft::assembler::{
    AddPredecessor, AssemblerData, AssemblerIfElseCascadeToSwitchReducer,
    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerLoopPeelingReducerMachineOptimizationReducer,
    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerMachineOptimizationReducerBranchEliminationReducer,
    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerMachineOptimizationReducerValueNumberingReducer, AssemblerOpInterface,
    AssemblerOpInterfaceIfElseCascadeToSwitchReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
    AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer, AssemblerTurbolevEarlyLoweringReducer,
    AssemblerWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
    ChangeUint32ToUint64, ConditionWithHint, ControlFlowHelperIfStateIfElseCascadeToSwitchReducer,
    ControlFlowHelperIfStateLateEscapeAnalysisReducerMemoryOptimizationReducer,
    ControlFlowHelperIfStateLateEscapeAnalysisReducerValueNumberingReducer,
    ControlFlowHelperIfStateLateLoadEliminationReducer, ControlFlowHelperIfStateLoopPeelingReducer,
    ControlFlowHelperIfStateLoopStackCheckElisionReducerLateLoadEliminationReducer,
    ControlFlowHelperIfStateLoopStackCheckElisionReducerLoopUnrollingReducer,
    ControlFlowHelperIfStateMachineOptimizationReducerBranchEliminationReducer,
    ControlFlowHelperIfStateMachineOptimizationReducerMemoryOptimizationReducer,
    ControlFlowHelperIfStateMachineOptimizationReducerValueNumberingReducer,
    ControlFlowHelperIfStateTurbolevEarlyLoweringReducer,
    ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer,
    ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer, CurrentBlock, CurrentOperationOrigin, Data,
    EmitProjectionReducer, FinalizeBlock, Float64Constant, GeneratingUnreachableOperations, GetSourcePositionFor, Goto,
    GraphEmitter, HasRep_2, HeapConstant, InputGraph, OutputGraph, Reduce, ReduceBranchWithCondition, ReduceChange,
    ReduceComparison, ReduceFloatBinop, ReduceFloatUnary, ReduceIfReachableComparison, ReduceIfReachableShift,
    ReduceIfReachableWordBinop, ReduceLoad, ReduceOverflowCheckedBinop, ReduceShift, ReduceStore, ReduceWith11Args,
    ReduceWith2Args, ReduceWith3Args, ReduceWith4Args, ReduceWith5Args, ReduceWith6Args, ReduceWith7Args,
    ReduceWithArgs, ReduceWordBinop, ReducerBase, SmiConstant, StackBottom, TruncateWord64ToWord32, Word32Constant,
    Word32ConstantI32, Word32Equal, WordConstant, WrapInTupleIfNeeded,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::{
    BranchEliminationReducer, Construct, Destroy, PhaseZone,
};
use crate::src::compiler::turboshaft::duplication_optimization_reducer::Get;
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::{
    FastApiCallLoweringReducer, IntPtrConstant, Word32BitwiseAnd,
};
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrV, EagerFrameState, Float, None_, OpIndex, OptionalOpIndex, OptionalV, Simd128, Simd256, Tuple,
    Untagged, V, Word, Word32, Word64, Word64Pair, WordWithBits,
};
use crate::src::compiler::turboshaft::late_escape_analysis_reducer::LateEscapeAnalysisReducerValueNumberingReducer;
use crate::src::compiler::turboshaft::late_load_elimination_reducer::{
    LateLoadEliminationReducer, LateLoadEliminationReducerMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::loop_peeling_reducer::LoopPeelingReducerStackBottom;
use crate::src::compiler::turboshaft::loop_unrolling_reducer::{
    LoopStackCheckElisionReducer, LoopStackCheckElisionReducerReducerBase, LoopUnrollingReducer,
};
use crate::src::compiler::turboshaft::machine_lowering_reducer::MachineLoweringReducer;
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::{
    Matches, OperationMatcher, OptionMatch, ValueMatch, ValueMatchWord,
};
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, BitcastWord32PairToFloat64Op, BranchOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ComparisonOp,
    ComparisonOpKind, ConstantOp, ConstantOpKind, DeoptimizeIfOp, DeoptimizeOp, FloatBinopOp, FloatBinopOpKind,
    FloatUnaryOp, FloatUnaryOpKind, LoadOp, LoadOpKind, MakeTupleOp, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    OP_MASK_T_MASK_18446744069414584575, OP_MASK_T_MASK_281470681743615, OP_MASK_T_VALUE_75, OpMaskT, Operation,
    OperationT, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, PhiOp, ProjectionOp, SelectOp,
    SelectOpImplementation, ShiftOp, ShiftOpKind, Simd128ConstantOp, Simd256ConstantOp, Simd256Extract128LaneOp,
    StaticAssertOp, StoreOp, SupportedOperations, SwitchOp, SwitchOpCase, TaggedBitcastOp, TaggedBitcastOpKind,
    TrapIfOp, UnreachableOp, WasmTrapOp, Word64Add3Op, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind, WordBinopOp,
    WordBinopOpKind, WordUnaryOp, WordUnaryOpKind, create_operation_comparison_op_word_representation,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MultiSwitch, RegisterRepresentation, RegisterRepresentationEnum,
    WordRepresentation, WordRepresentationEnum, eq, eq_memory_representation, ne,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::RequiredOptimizationReducer;
use crate::src::compiler::turboshaft::string_escape_analysis_reducer::StringEscapeAnalysisReducer;
use crate::src::compiler::turboshaft::turbolev_graph_builder::BlockOriginTrackingReducer;
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceBitcastWord32PairToFloat64Continuation, ReduceChangeContinuation, ReduceComparisonContinuation,
    ReduceConstantContinuation, ReduceDeoptimizeContinuation, ReduceDeoptimizeIfContinuation,
    ReduceFloatUnaryContinuation, ReduceGoto, ReduceLoadContinuation, ReduceMakeTupleContinuation,
    ReduceOverflowCheckedBinopContinuation, ReduceSelectContinuation, ReduceShiftContinuation,
    ReduceSimd128ConstantContinuation, ReduceSimd256Extract128LaneContinuation, ReduceStaticAssertContinuation,
    ReduceStoreContinuation, ReduceTaggedBitcastContinuation, ReduceTrapIfContinuation, ReduceUnreachableContinuation,
    ReduceWasmTrapContinuation, ReduceWord64Add3Continuation, ReduceWord64AddSub128BinopContinuation,
    ReduceWordBinopContinuation, ReduceWordUnaryContinuation, UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::utils::{
    AnyOfComparisonOpKind, AnyOfWordBinopOpKind, MultiSwitchIntegral, all_of, any_of, eq_3, eq_4,
    eq_register_representation, multi_2, should_skip_optimization_step,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{Asm, ValueNumberingReducer};
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducerBranchEliminationReducer,
    VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer,
    VariableReducerMachineOptimizationReducerSelectLoweringReducer, VariableReducerMemoryOptimizationReducer,
};
use crate::src::compiler::turboshaft::wasm_code_coverage_reducer::WasmCodeCoverageReducer;
use crate::src::compiler::turboshaft::wasm_lowering_reducer::WasmLoweringReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::{
    count_leading_sign_bits, count_leading_zeros_u32, count_leading_zeros_usize, count_population_u32,
    count_population_usize, count_trailing_zeros_isize, count_trailing_zeros_u32, is_power_of_two_isize,
    is_power_of_two_u32, reverse_bytes_u32, reverse_bytes_usize, unsigned, which_power_of_two_isize,
};
use crate::src::copies::base::division_by_constant::{signed_division_by_constant_i32, signed_division_by_constant_isize};
use crate::src::copies::base::small_vector::{INLINE_SIZE_32, INLINE_SIZE_8};
use crate::src::copies::lib::optional::{eq_bool, ne_value_bool};
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::{double_to_float32, double_to_float32_no_inline, double_to_int32_no_inline};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::heap_object::{HeapObject, is_string_heap_object};
use crate::src::objects::instance_type::InstanceType;
use crate::src::objects::map::Map;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{abs_isize, js_max_f32, js_max_f64, js_min_f32, js_min_f64, modulo};
#[cfg(feature = "unittests")]
use crate::src::compiler::turboshaft::assembler::{
    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
};
use rt::offset_of;

/// Represents an operation of the form `(source & mask) == masked_value`.
/// where each bit set in masked_value also has to be set in mask.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BitfieldCheck {
    pub source: V<Word>,
    pub mask: u32,
    pub masked_value: u32,
    pub truncate_from_64_bit: bool,
}

impl BitfieldCheck {
    #[inline]
    pub unsafe fn new(source: V<Word>, mask: u32, masked_value: u32, truncate_from_64_bit: bool) -> Self {
        let this = Self { source, mask, masked_value, truncate_from_64_bit };
        let _cmp = cmp_eq_impl_i32_lhs(masked_value & !mask, 0);
        rt::check!(_cmp, v8_fatal, c"masked_value & ~mask == 0");
        this
    }

    #[inline]
    pub unsafe fn detect(
        matcher: *const OperationMatcher,
        graph: *const Graph,
        index: V<Word>,
    ) -> OptionalBitfieldCheck_2 {
        // There are two patterns to check for here:
        // 1. Single-bit checks: `(val >> shift) & 1`, where:
        //    - the shift may be omitted, and/or
        //    - the result may be truncated from 64 to 32
        // 2. Equality checks: `(val & mask) == expected`, where:
        //    - val may be truncated from 64 to 32 before masking (see
        //      ReduceWordEqualForConstantRhs)
        let op = Graph::get(graph, index.base);
        let equal =
            Operation::try_cast_op_mask_t::<ComparisonOp, { OP_MASK_T_MASK_281470681743615 }, { OP_MASK_T_VALUE_75 }>(
                op,
            );
        if !equal.is_null() {
            let left_and = Operation::try_cast_op_mask_t::<
                WordBinopOp,
                { OP_MASK_T_MASK_281470681743615 },
                { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869248>::VALUE },
            >(Graph::get(graph, ComparisonOp::left::<Word32>(equal).base));
            if !left_and.is_null() {
                let mut mask: u32 = 0;
                let mut masked_value: u32 = 0;
                if (*matcher).match_integral_word32_constant(V::from_v(WordBinopOp::right(left_and)), &raw mut mask)
                    && (*matcher).match_integral_word32_constant(
                        V::from_v(ComparisonOp::right::<Word32>(equal)),
                        &raw mut masked_value,
                    )
                {
                    if (masked_value & !mask) != 0 {
                        return OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT);
                    }
                    let truncate = Operation::try_cast_op_mask_t::<
                        ChangeOp,
                        { OP_MASK_T_MASK_18446744069414584575 },
                        { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318284>::VALUE },
                    >(Graph::get(graph, WordBinopOp::left(left_and).base));
                    if !truncate.is_null() {
                        return OptionalBitfieldCheck_2::from_value(Self::new(
                            V::from_v(ChangeOp::input::<Word64>(truncate)),
                            mask,
                            masked_value,
                            true,
                        ));
                    } else {
                        return OptionalBitfieldCheck_2::from_value(Self::new(
                            WordBinopOp::left(left_and),
                            mask,
                            masked_value,
                            false,
                        ));
                    }
                }
            }
        } else {
            let truncate = Operation::try_cast_op_mask_t::<
                ChangeOp,
                { OP_MASK_T_MASK_18446744069414584575 },
                { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318284>::VALUE },
            >(op);
            if !truncate.is_null() {
                return Self::try_detect_shift_and_mask_one_bit::<64, usize>(
                    matcher,
                    V::from_v(ChangeOp::input::<Word64>(truncate)),
                );
            } else {
                return Self::try_detect_shift_and_mask_one_bit::<32, u32>(matcher, index);
            }
        }
        OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn try_combine(this: *mut Self, other: Self) -> OptionalBitfieldCheck_2 {
        if (*this).source.base.ne(other.source.base) || (*this).truncate_from_64_bit != other.truncate_from_64_bit {
            return OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT);
        }
        let overlapping_bits = (*this).mask & other.mask;
        // It would be kind of strange to have any overlapping bits, but they can be
        // allowed as long as they don't require opposite values in the same
        // positions.
        if ((*this).masked_value & overlapping_bits) != (other.masked_value & overlapping_bits) {
            return OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT);
        }
        OptionalBitfieldCheck_2::from_value(Self::new(
            (*this).source,
            (*this).mask | other.mask,
            (*this).masked_value | other.masked_value,
            (*this).truncate_from_64_bit,
        ))
    }

    #[inline]
    pub unsafe fn try_detect_shift_and_mask_one_bit<const N: usize, T: Copy>(
        matcher: *const OperationMatcher,
        index: V<Word>,
    ) -> OptionalBitfieldCheck_2
    where
        V<WordWithBits<N>>: HasRep_2,
        ValueMatch<WordWithBits<N>, T>: Matches,
    {
        let rep = <V<WordWithBits<N>> as HasRep_2>::value();
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        let mut value = V::<WordWithBits<N>>::new();
        let mut constant: usize = 0;
        if OperationMatcher::match_bitwise_and_with_constant::<_, T>(
            matcher,
            V::from_v(index),
            &raw mut value,
            &raw mut constant,
            rep,
        ) && constant == 1
        {
            let mut input = V::<WordWithBits<N>>::new();
            let mut shift_amount: i32 = 0;
            if (*matcher).match_constant_right_shift(V::from_v(value), &raw mut input, rep, &raw mut shift_amount)
                && shift_amount >= 0
                && shift_amount < 32
            {
                let mask = 1i32.wrapping_shl(shift_amount as u32) as u32;
                return OptionalBitfieldCheck_2::from_value(Self::new(
                    V::from_v(input),
                    mask,
                    mask,
                    eq(rep.base.base, WordRepresentation::word64().base.base),
                ));
            }
            return OptionalBitfieldCheck_2::from_value(Self::new(
                V::from_v(value),
                1,
                1,
                eq(rep.base.base, WordRepresentation::word64().base.base),
            ));
        }
        OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MachineOptimizationReducer<Next> {
    pub base: Next,
    pub broker: *mut JSHeapBroker,
    pub matcher: *const OperationMatcher,
    /// Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
}

impl<Next: Copy> MachineOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn construct<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(this: *mut Self)
    where
        Next: Construct<W, X, (), Y, (), (), Z, (), (), ()>,
        T: Data,
    {
        <Next as Construct<W, X, (), Y, (), (), Z, (), (), ()>>::construct(this as *mut Next);
        (*this).broker = PipelineData::broker(<T as Data>::data(Self::asm::<T>(this)));
        (*this).matcher =
            AssemblerOpInterface::matcher((Self::asm::<T>(this) as *const u8).add(size_of::<AssemblerData>())
                as *const AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>);
        (*this).ensure_deterministic_nan = PipelineData::is_wasm(<T as Data>::data(Self::asm::<T>(this)));
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Next: Destroy,
    {
        <Next as Destroy>::destroy(this as *mut Next);
    }

    #[inline]
    pub unsafe fn asm<T: Copy>(this: *mut Self) -> *mut T {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut T
    }

    // TODO(mslekova): Implement ReduceSelect and ReducePhi,
    // by reducing `(f > 0) ? f : -f` to `fabs(f)`.

    #[inline]
    pub unsafe fn reduce_change<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        mut input: index::V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> index::V<Untagged>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            Float64Constant<T2, T2_2, T2_3, T2_4, T2_5> + Word32Constant + Word32ConstantI32,
        ReduceChangeContinuation<T>: ReduceWith5Args<
                index::V<Untagged>,
                ChangeOpKind,
                ChangeOpAssumption,
                RegisterRepresentation,
                RegisterRepresentation,
                OpIndex,
                W,
                X,
                Y,
                Z,
                (),
                (),
            >,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<ChangeOp> + WrapInTupleIfNeeded<ConstantOp>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, Z, (), (), (), (), ()>
            + ReduceWith2Args<ConstantOpKind, Float32, OpIndex, Z, (), (), (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_change::<
                _,
                _,
                _,
                EmitProjectionReducer<T>,
                U,
                ChangeOp,
                W,
                X,
                Y,
                X,
                Z,
                (),
            >(
                this as *mut UniformReducerAdapter<T>, input, kind, assumption, from, to
            ));
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input = index::V::<Untagged>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                index::V::from_v(index::V::<Word64>::cast(input)),
            ));
        }
        let mut value: usize = 0;
        if from.base.is_word()
            && (*(*this).matcher).match_integral_word_constant_usize(
                index::V::from_v(input),
                WordRepresentation::with_rep(from),
                &raw mut value,
                ptr::null_mut(),
            )
        {
            match multi_2::<_, _, _, MultiSwitch<RegisterRepresentation>, { MultiSwitchIntegral::<ChangeOpKind, 16>::MAX_VALUE }, MultiSwitchIntegral<ChangeOpKind, 16>>(kind, from, to) {
                139 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_isize_isize::<T, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value as i32 as isize)),
                138 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value as u32 as usize)),
                269 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float32_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), Float32::from_bits(value as u32))),
                413 => return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Float64Constant<T2, T2_2, T2_3, T2_4, T2_5>>::float64_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), Float64::from_bits(value))),
                390 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<T2, T2_2, T2_3, T2_4, T2_5>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value as i32 as f64)),
                406 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<T2, T2_2, T2_3, T2_4, T2_5>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value as isize as f64)),
                391 => return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<T2, T2_2, T2_3, T2_4, T2_5>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value as u32 as f64)),
                28 => return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value as u32)),
                _ => {}
            }
        }
        let mut value = Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant_float32(index::V::from_v(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<
                        T2,
                        T2_2,
                        T2_3,
                        T2_4,
                        T2_5,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        Float32::get_scalar(&raw const value) as f64,
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value.get_bits()));
            }
        }
        let mut value = Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && (*(*this).matcher).match_float64_constant_float64(index::V::from_v(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float32_constant_f32::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        Z,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        double_to_float32_no_inline(Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        Z,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        bit_cast::<usize, _>(&raw const value),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::SignedFloatTruncateOverflowToMin) {
                let truncated: f64 = rt::math::trunc(Float64::get_scalar(&raw const value));
                if eq(to.base, WordRepresentation::word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= MAX_DOUBLE_REPRESENTABLE_INT64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_isize_isize::<T, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result));
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result));
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), double_to_int32_no_inline(Float64::get_scalar(&raw const value))));
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), (value.get_bits() >> 32) as u32));
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value.get_bits() as u32));
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant(index::V::from_v(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<
                        T2,
                        T2_2,
                        T2_3,
                        T2_4,
                        T2_5,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), value as f64),
                );
            }
        }
        let input_op = (*(*this).matcher).get(index::V::from_v(input));
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(input_op);
        if !change_op.is_null() {
            if eq((*change_op).from.base, to.base)
                && eq((*change_op).to.base, from.base)
                && ChangeOp::is_reversible_by(change_op, kind, SIGNALLING_NAN_POSSIBLE)
            {
                return ChangeOp::input::<Untagged>(change_op);
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_change::<
            _,
            _,
            _,
            EmitProjectionReducer<T>,
            U,
            ChangeOp,
            W,
            X,
            Y,
            X,
            Z,
            (),
        >(this as *mut UniformReducerAdapter<T>, input, kind, assumption, from, to))
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
    >(
        this: *mut Self,
        hi_word32: index::V<Word32>,
        lo_word32: index::V<Word32>,
    ) -> index::V<index::Float64>
    where
        ReduceBitcastWord32PairToFloat64Continuation<T>:
            ReduceWith2Args<index::V<Word32>, index::V<Word32>, OpIndex, W, X, (), Y, (), ()>,
        U: OutputGraph,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<BitcastWord32PairToFloat64Op>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Float64Constant<Z, T2, T2_2, T2_3, T2_4>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_bitcast_word32_pair_to_float64::<
                _,
                EmitProjectionReducer<T>,
                U,
                BitcastWord32PairToFloat64Op,
                W,
                X,
                (),
                Y,
                (),
                (),
            >(this as *mut UniformReducerAdapter<T>, hi_word32, lo_word32));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher).match_integral_word32_constant(index::V::from_v(hi_word32), &raw mut hi)
            && (*(*this).matcher).match_integral_word32_constant(index::V::from_v(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<
                Z,
                T2,
                T2_2,
                T2_3,
                T2_4,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                bit_cast::<f64, _>(&(((hi as usize) << 32) | lo as usize)),
            );
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_bitcast_word32_pair_to_float64::<
            _,
            EmitProjectionReducer<T>,
            U,
            BitcastWord32PairToFloat64Op,
            W,
            X,
            (),
            Y,
            (),
            (),
        >(this as *mut UniformReducerAdapter<T>, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        input: index::V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> index::V<Any>
    where
        ReduceTaggedBitcastContinuation<T>: ReduceWith4Args<
                index::V<Any>,
                RegisterRepresentation,
                RegisterRepresentation,
                TaggedBitcastOpKind,
                OpIndex,
                W,
                X,
                Y,
                (),
                Z,
                0,
                (),
            >,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<TaggedBitcastOp> + WrapInTupleIfNeeded<ConstantOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            ChangeUint32ToUint64 + TruncateWord64ToWord32 + Word32Constant + SmiConstant,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, Y, (), (), (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_tagged_bitcast::<
                _,
                EmitProjectionReducer<T>,
                U,
                TaggedBitcastOp,
                TaggedBitcastOp,
                W,
                X,
                Y,
                (),
                Z,
            >(this as *mut UniformReducerAdapter<T>, input, from, to, kind));
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = (*(*this).matcher)
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(index::V::from_v(input));
        if !input_bitcast.is_null() {
            if eq_register_representation(
                all_of::new(&raw const (*input_bitcast).to, &raw const from),
                RegisterRepresentation::word_ptr(),
            ) && eq_register_representation(
                all_of::new(&raw const (*input_bitcast).from, &raw const to),
                RegisterRepresentation::tagged(),
            ) {
                return index::V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast = (*(*this).matcher)
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(index::V::from_v(input));
        if !input_bitcast.is_null()
            && to.base.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!((*input_bitcast).kind, TaggedBitcastOpKind::Smi))
        {
            if eq((*input_bitcast).from.base, to.base) {
                return index::V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
            if eq((*input_bitcast).from.base, RegisterRepresentation::word32().base) {
                // DCHECK_EQ(to, RegisterRepresentation::word64());
                return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ChangeUint32ToUint64>::change_uint32_to_uint64(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstOrV::<Word32, u32>::from_op_index(TaggedBitcastOp::input(input_bitcast))));
            }
            // DCHECK(input_bitcast->from == RegisterRepresentation::word64() && to == RegisterRepresentation::word32());
            return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as TruncateWord64ToWord32>::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstOrV::<Word64, usize>::from_op_index(TaggedBitcastOp::input(input_bitcast))));
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.base.is_word() {
            let cst = (*(*this).matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(index::V::from_v(input));
            if !cst.is_null() {
                if matches!((*cst).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                Y,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstantOp::integral(cst)
                            ),
                        );
                    } else {
                        // DCHECK_EQ(to, RegisterRepresentation::word32());
                        return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstantOp::integral(cst) as u32));
                    }
                }
            }
        }
        let cst = (*(*this).matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(index::V::from_v(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::is_integral(cst) && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(ConstantOp::integral(cst) as u32) {
                    return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as SmiConstant>::smi_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), TaggedSmi::with_ptr(ConstantOp::integral(cst))));
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!((*cst).kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstantOp::smi(cst).base.ptr() as u32));
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return index::V::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            Y,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstantOp::smi(cst).base.ptr()
                        ),
                    );
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_tagged_bitcast::<
            _,
            EmitProjectionReducer<T>,
            U,
            TaggedBitcastOp,
            TaggedBitcastOp,
            W,
            X,
            Y,
            (),
            Z,
        >(this as *mut UniformReducerAdapter<T>, input, from, to, kind))
    }

    #[inline]
    pub unsafe fn reduce_float_unary<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
        T2_3: Copy,
        T2_4: Copy,
        T2_5: Copy,
    >(
        this: *mut Self,
        input: index::V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float>
    where
        ReduceFloatUnaryContinuation<T>:
            ReduceWith3Args<index::V<Float>, FloatUnaryOpKind, FloatRepresentation, OpIndex, W, X, Y, Z, (), ()>,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<FloatUnaryOp> + WrapInTupleIfNeeded<ConstantOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Float64Constant<T2, T2_2, T2_3, T2_4, T2_5>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, Float32, OpIndex, Y, (), (), (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_float_unary::<
                _,
                EmitProjectionReducer<T>,
                U,
                FloatUnaryOp,
                W,
                X,
                Y,
                Z,
                (),
            >(this as *mut UniformReducerAdapter<T>, input, kind, rep));
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(index::V::from_v(input), &raw mut f32_k)
        {
            let result: f32 = match kind {
                FloatUnaryOpKind::Abs => abs(f32_k),
                FloatUnaryOpKind::Negate => -f32_k,
                FloatUnaryOpKind::SilenceNaN => f32_k,
                FloatUnaryOpKind::RoundDown => floor(f32_k),
                FloatUnaryOpKind::RoundUp => ceil_2(f32_k),
                FloatUnaryOpKind::RoundToZero => trunc(f32_k),
                FloatUnaryOpKind::RoundTiesEven => nearbyint(f32_k),
                FloatUnaryOpKind::Log => log(f32_k as f64) as f32,
                FloatUnaryOpKind::Sqrt => sqrt(f32_k),
                FloatUnaryOpKind::Exp => exp(f32_k as f64) as f32,
                FloatUnaryOpKind::Expm1 => expm1(f32_k as f64) as f32,
                FloatUnaryOpKind::Sin => sin(f32_k as f64) as f32,
                FloatUnaryOpKind::Cos => cos(f32_k as f64) as f32,
                FloatUnaryOpKind::Sinh => sinh(f32_k as f64) as f32,
                FloatUnaryOpKind::Cosh => cosh(f32_k as f64) as f32,
                FloatUnaryOpKind::Acos => acos(f32_k as f64) as f32,
                FloatUnaryOpKind::Asin => asin(f32_k as f64) as f32,
                FloatUnaryOpKind::Asinh => asinh(f32_k as f64) as f32,
                FloatUnaryOpKind::Acosh => acosh(f32_k as f64) as f32,
                FloatUnaryOpKind::Tan => tan(f32_k as f64) as f32,
                FloatUnaryOpKind::Tanh => tanh(f32_k as f64) as f32,
                FloatUnaryOpKind::Log2 => log2(f32_k as f64) as f32,
                FloatUnaryOpKind::Log10 => log10(f32_k as f64) as f32,
                FloatUnaryOpKind::Log1p => log1p(f32_k as f64) as f32,
                FloatUnaryOpKind::Cbrt => cbrt(f32_k as f64) as f32,
                FloatUnaryOpKind::Atan => atan(f32_k as f64) as f32,
                FloatUnaryOpKind::Atanh => atanh(f32_k as f64) as f32,
            };
            // DCHECK_IMPLIES(std::isnan(f32_k), std::isnan(result));
            if !isnan(result) {
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float32_constant_f32::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        Y,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return index::V::from_v(
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float32_constant_f32::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        Y,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), f32::NAN),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && (*(*this).matcher).match_float64_constant(index::V::from_v(input), &raw mut f64_k)
            {
                let result: f64 = match kind {
                    FloatUnaryOpKind::Abs => abs_f64(f64_k),
                    FloatUnaryOpKind::Negate => -f64_k,
                    FloatUnaryOpKind::SilenceNaN => f64_k,
                    FloatUnaryOpKind::RoundDown => rt::math::floor(f64_k),
                    FloatUnaryOpKind::RoundUp => rt::math::ceil(f64_k),
                    FloatUnaryOpKind::RoundToZero => rt::math::trunc(f64_k),
                    FloatUnaryOpKind::RoundTiesEven => rt::math::nearbyint(f64_k),
                    FloatUnaryOpKind::Log => log(f64_k),
                    FloatUnaryOpKind::Sqrt => rt::math::sqrt(f64_k),
                    FloatUnaryOpKind::Exp => exp(f64_k),
                    FloatUnaryOpKind::Expm1 => expm1(f64_k),
                    FloatUnaryOpKind::Sin => sin(f64_k),
                    FloatUnaryOpKind::Cos => cos(f64_k),
                    FloatUnaryOpKind::Sinh => sinh(f64_k),
                    FloatUnaryOpKind::Cosh => cosh(f64_k),
                    FloatUnaryOpKind::Acos => acos(f64_k),
                    FloatUnaryOpKind::Asin => asin(f64_k),
                    FloatUnaryOpKind::Asinh => asinh(f64_k),
                    FloatUnaryOpKind::Acosh => acosh(f64_k),
                    FloatUnaryOpKind::Tan => tan(f64_k),
                    FloatUnaryOpKind::Tanh => tanh(f64_k),
                    FloatUnaryOpKind::Log2 => log2(f64_k),
                    FloatUnaryOpKind::Log10 => log10(f64_k),
                    FloatUnaryOpKind::Log1p => log1p(f64_k),
                    FloatUnaryOpKind::Cbrt => cbrt(f64_k),
                    FloatUnaryOpKind::Atan => atan(f64_k),
                    FloatUnaryOpKind::Atanh => atanh(f64_k),
                };
                // DCHECK_IMPLIES(std::isnan(f64_k), std::isnan(result));
                if !isnan_f64(result) {
                    return index::V::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<
                            T2,
                            T2_2,
                            T2_3,
                            T2_4,
                            T2_5,
                        >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result),
                    );
                }
                if !(*this).ensure_deterministic_nan {
                    return index::V::from_v(
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::float64_constant_f64::<
                            T2,
                            T2_2,
                            T2_3,
                            T2_4,
                            T2_5,
                        >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), f64::NAN),
                    );
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_float_unary::<
            _,
            EmitProjectionReducer<T>,
            U,
            FloatUnaryOp,
            W,
            X,
            Y,
            Z,
            (),
        >(this as *mut UniformReducerAdapter<T>, input, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word_unary<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        mut input: index::V<Word>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        ReduceWordUnaryContinuation<T>:
            ReduceWith3Args<index::V<Word>, WordUnaryOpKind, WordRepresentation, OpIndex, W, X, Y, Z, (), ()>,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<WordUnaryOp> + WrapInTupleIfNeeded<ConstantOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Word32Constant + Word32ConstantI32,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, Y, (), (), (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_word_unary::<
                _,
                EmitProjectionReducer<T>,
                U,
                WordUnaryOp,
                W,
                X,
                Y,
                Z,
                (),
            >(this as *mut UniformReducerAdapter<T>, input, kind, rep));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = Self::try_remove_word32_to_word64_conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && (*(*this).matcher).match_integral_word32_constant(index::V::from_v(input), &raw mut w32_k)
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => return index::V::from_v(<AssemblerOpInterface<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                > as Word32Constant>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    reverse_bytes_u32(w32_k),
                )),
                WordUnaryOpKind::CountLeadingZeros => return index::V::from_v(<AssemblerOpInterface<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                > as Word32Constant>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    count_leading_zeros_u32(w32_k),
                )),
                WordUnaryOpKind::CountTrailingZeros => return index::V::from_v(<AssemblerOpInterface<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                > as Word32Constant>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    count_trailing_zeros_u32(w32_k),
                )),
                WordUnaryOpKind::PopCount => return index::V::from_v(<AssemblerOpInterface<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                > as Word32Constant>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    count_population_u32(w32_k),
                )),
                WordUnaryOpKind::SignExtend8 => return index::V::from_v(<AssemblerOpInterface<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                > as Word32ConstantI32>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    w32_k as i8 as i32,
                )),
                WordUnaryOpKind::SignExtend16 => return index::V::from_v(<AssemblerOpInterface<
                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                > as Word32ConstantI32>::word32_constant(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    w32_k as i16 as i32,
                )),
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && (*(*this).matcher).match_integral_word64_constant(index::V::from_v(input), &raw mut w64_k)
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                Y,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), reverse_bytes_usize(w64_k)
                            ),
                        );
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                Y,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                count_leading_zeros_usize(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                Y,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                count_trailing_zeros(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::PopCount => {
                        return index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                Y,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                count_population_usize(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::SignExtend8 => return index::V::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                    >::word64_constant_isize_isize::<T, Y>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        w64_k as i8 as isize,
                    )),
                    WordUnaryOpKind::SignExtend16 => return index::V::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                    >::word64_constant_isize_isize::<T, Y>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        w64_k as i16 as isize,
                    )),
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_word_unary::<
            _,
            EmitProjectionReducer<T>,
            U,
            WordUnaryOp,
            W,
            X,
            Y,
            Z,
            (),
        >(this as *mut UniformReducerAdapter<T>, input, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word_binop<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        Z: Copy,
        T2: Copy,
        T2_2: Copy,
    >(
        this: *mut Self,
        mut left: index::V<Word>,
        mut right: index::V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        ReduceWordBinopContinuation<T>: ReduceWith4Args<
                index::V<Word>,
                index::V<Word>,
                WordBinopOpKind,
                WordRepresentation,
                OpIndex,
                W,
                (),
                (),
                (),
                (),
                0,
                (),
            >,
        U: OutputGraph + Get + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<WordBinopOp> + WrapInTupleIfNeeded<ConstantOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Word32Constant
            + TruncateWord64ToWord32
            + Word32Equal
            + Word32BitwiseAnd
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + WordConstant<X, Y, Z, T2, T2_2>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ChangeUint32ToUint64
            + ReduceIfReachableShift<Word, index::V<Word>>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, W, (), (), (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_word_binop::<
                _,
                EmitProjectionReducer<T>,
                U,
                WordBinopOp,
                W,
            >(
                this as *mut UniformReducerAdapter<T>, left, right, kind, rep
            ));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(right))
        {
            return Self::reduce_word_binop::<T, U, V, W, X, Y, Z, T2, T2_2>(this, right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(left),
            rep,
            &raw mut _1,
            ptr::null_mut(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(right),
            rep,
            &raw mut _2,
            ptr::null_mut(),
        ) {
            match kind {
                WordBinopOpKind::Add => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), _1.wrapping_add(_2), rep
                    );
                }
                WordBinopOpKind::Mul => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), _1.wrapping_mul(_2), rep
                    );
                }
                WordBinopOpKind::BitwiseAnd => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), _1 & _2, rep
                    );
                }
                WordBinopOpKind::BitwiseOr => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), _1 | _2, rep
                    );
                }
                WordBinopOpKind::BitwiseXor => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), _1 ^ _2, rep
                    );
                }
                WordBinopOpKind::Sub => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), _1.wrapping_sub(_2), rep
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut right_bitfield =
                BitfieldCheck::detect((*this).matcher, <U as OutputGraph>::output_graph(Self::asm::<U>(this)), right);
            if OptionalBitfieldCheck_2::to_bool(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::detect(
                    (*this).matcher,
                    <U as OutputGraph>::output_graph(Self::asm::<U>(this)),
                    left,
                );
                if OptionalBitfieldCheck_2::to_bool(&raw const left_bitfield) {
                    let mut combined_bitfield = BitfieldCheck::try_combine(
                        OptionalBitfieldCheck_2::arrow_mut(&raw mut left_bitfield),
                        *OptionalBitfieldCheck_2::deref_mut_2(&raw mut right_bitfield),
                    );
                    if OptionalBitfieldCheck_2::to_bool(&raw const combined_bitfield) {
                        let mut source = (*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).source;
                        if (*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).truncate_from_64_bit {
                            source = index::V::<Word>::from_v(<AssemblerOpInterface<
                                ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                            > as TruncateWord64ToWord32>::truncate_word64_to_word32(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                ConstOrV::<Word64, usize>::from_v(index::V::cast(source)),
                            ));
                        }
                        return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Equal>::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstOrV::<Word32, u32>::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32BitwiseAnd>::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstOrV::<Word32, u32>::from_v(index::V::cast(source)), ConstOrV::<Word32, u32>::new((*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).mask))), ConstOrV::<Word32, u32>::new((*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).masked_value)));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(right),
            rep,
            &raw mut right_value,
            ptr::null_mut(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = index::V::<Word>::new();
            let mut _1 = index::V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && OperationMatcher::match_word_binop(
                    (*this).matcher,
                    index::V::from_v(left),
                    ValueMatchWord::new(&raw mut a),
                    ValueMatchWord::new(&raw mut _1),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher).get(index::V::from_v(left))).saturated_use_count.is(0) {
                    return Self::reduce_word_binop::<T, U, V, W, X, Y, Z, T2, T2_2>(
                        this,
                        a,
                        Self::reduce_word_binop::<T, U, V, W, X, Y, Z, T2, T2_2>(this, _1, _2, kind, rep),
                        kind,
                        rep,
                    );
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return Self::reduce_word_binop::<T, U, V, W, X, Y, Z, T2, T2_2>(
                        this,
                        left,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            W,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), right_value.wrapping_neg(), rep
                        ),
                        WordBinopOpKind::Add,
                        rep,
                    );
                }
                WordBinopOpKind::Add => {
                    // left + 0  =>  left
                    if right_value == 0 {
                        return left;
                    }
                }
                WordBinopOpKind::BitwiseXor => {
                    // left ^ 0  =>  left
                    if right_value == 0 {
                        return left;
                    }
                    // left ^ 1  =>  left == 0  if left is 0 or 1
                    if right_value == 1 && Self::is_bit(this, left) {
                        return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Equal>::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstOrV::<Word32, u32>::from_v(index::V::cast(left)), ConstOrV::<Word32, u32>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = index::V::<Word>::new();
                    let mut y = index::V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::match_bitwise_xor(
                            (*this).matcher,
                            index::V::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher).match_integral_word_constant(index::V::from_v(y), rep, &raw mut k)
                        && k == -1
                    {
                        return x;
                    }
                }
                WordBinopOpKind::BitwiseOr => {
                    // left | 0  =>  left
                    if right_value == 0 {
                        return left;
                    }
                    // left | -1  =>  -1
                    if right_value_signed == -1 {
                        return right;
                    }
                    // (x & K1) | K2 => x | K2 if K2 has ones for every zero bit in K1.
                    // This case can be constructed by UpdateWord and UpdateWord32 in CSA.
                    let mut x = index::V::<Word>::new();
                    let mut y = index::V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if OperationMatcher::match_bitwise_and::<_, ValueMatchWord>(
                        (*this).matcher,
                        index::V::from_v(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher).match_integral_word_constant_usize(
                        index::V::from_v(y),
                        rep,
                        &raw mut _1,
                        ptr::null_mut(),
                    ) && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            x,
                            right,
                            rep,
                        );
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            W,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep
                        );
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                W,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep
                            ),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            left,
                            ConstOrV::new(which_power_of_two(right_value) as u32),
                            rep,
                        );
                    }
                }
                WordBinopOpKind::BitwiseAnd => {
                    // left & -1 => left
                    if right_value_signed == -1 {
                        return left;
                    }
                    // x & 0  =>  0
                    if right_value == 0 {
                        return right;
                    }
                    if right_value == 1 {
                        // (x + x) & 1  =>  0
                        let left_ignore_extensions: index::V<Word> =
                            if Self::is_word32_converted_to_word64(this, index::V::from_v(left), ptr::null_mut()) {
                                index::V::<Word>::from_v(Self::undo_word32_to_word64_conversion::<U, V>(this, left))
                            } else {
                                left
                            };
                        let mut a = index::V::<Word>::new();
                        let mut b = index::V::<Word>::new();
                        if OperationMatcher::match_word_add::<_, ValueMatchWord>(
                            (*this).matcher,
                            index::V::from_v(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::word32(),
                        ) && a.base.eq(b.base)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, W>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if Self::is_bit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::try_match_heap_object(this, index::V::from_v(left), 0) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, W>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 1, rep);
                        } else if Operation::is_op_mask_t::<
                            { OP_MASK_T_MASK_1095216660735 },
                            { OpMaskT::<ConstantOp, 0xff000000ff, 17179869266>::VALUE },
                        >(<U as Get>::get(Self::asm::<U>(this), left.base))
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, W>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep);
                        }
                    }
                    // asm.js often benefits from these transformations, to optimize out
                    // unnecessary memory access alignment masks. Conventions used in
                    // the comments below:
                    // x, y: arbitrary values
                    // K, L, M: arbitrary constants
                    // (-1 << K) == mask: the right-hand side of the bitwise AND.
                    if Self::is_negative_power_of_two(right_value_signed) {
                        let mask = right_value;
                        let k_2 = count_trailing_zeros64(mask) as i32;
                        let mut x = index::V::<Word>::new();
                        let mut y = index::V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher).match_constant_left_shift(
                            index::V::from_v(left),
                            &raw mut x,
                            rep,
                            &raw mut l,
                        ) && l >= k_2
                        {
                            return left;
                        }
                        if OperationMatcher::match_word_add::<_, ValueMatchWord>(
                            (*this).matcher,
                            index::V::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                index::V::from_v(y),
                                rep,
                                &raw mut l,
                                ptr::null_mut(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), x, right, rep), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, W>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = index::V::<Word>::new();
                            let mut x2 = index::V::<Word>::new();
                            let mut y1 = index::V::<Word>::new();
                            let mut y2 = index::V::<Word>::new();
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                index::V::from_v(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                index::V::from_v(x2),
                                rep,
                                &raw mut l,
                                ptr::null_mut(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), x, AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                index::V::from_v(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                index::V::from_v(y2),
                                rep,
                                &raw mut l,
                                ptr::null_mut(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if (*(*this).matcher).match_constant_left_shift(
                                index::V::from_v(x),
                                &raw mut x1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), x, AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if (*(*this).matcher).match_constant_left_shift(
                                index::V::from_v(y),
                                &raw mut y1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), x, right, rep), y, rep);
                            }
                        } else if OperationMatcher::match_word_mul(
                            (*this).matcher,
                            index::V::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                index::V::from_v(y),
                                rep,
                                &raw mut l,
                                ptr::null_mut(),
                            ) && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => {
                    return Self::reduce_signed_div::<U, V, X, Y, Z, T2, T2_2>(this, left, right_value_signed, rep);
                }
                WordBinopOpKind::UnsignedDiv => {
                    return Self::reduce_unsigned_div::<U, V, X, Y, Z, T2, T2_2>(this, left, right_value, rep);
                }
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<*const i32, *const i32, *const i32>>::new(&0, &1, &-1)) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            W,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep
                        );
                    }
                    if right_value_signed != rep.min_signed_value() {
                        right_value_signed = abs_isize(right_value_signed) as isize;
                    }
                    // left % 2^n  =>  ((left + m) & (2^n - 1)) - m
                    // where m = (left >> bits-1) >>> bits-n
                    // This is a branch-free version of the following:
                    // left >= 0 ? left & (2^n - 1)
                    //           : ((left + (2^n - 1)) & (2^n - 1)) - (2^n - 1)
                    // Adding and subtracting (2^n - 1) before and after the bitwise-and
                    // keeps the result congruent modulo 2^n, but shifts the resulting
                    // value range to become -(2^n - 1) ... 0.
                    if is_power_of_two_isize(right_value_signed) {
                        let bits = rep.base.base.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift_right_logical(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift_right_arithmetic(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), left, ConstOrV::new(bits.wrapping_sub(1)), rep), ConstOrV::new(bits.wrapping_sub(n)), rep);
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    left,
                                    m,
                                    rep,
                                ),
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                                    T,
                                    EmitProjectionReducer<T>,
                                    U,
                                    ConstantOp,
                                    W,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    right_value_signed.wrapping_sub(1) as usize,
                                    rep,
                                ),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        left,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::int_div(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                left,
                                right,
                                rep,
                            ),
                            right,
                            rep,
                        ),
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            W,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep
                        );
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            left,
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                W,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                right_value.wrapping_sub(1),
                                rep,
                            ),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        left,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            right,
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::uint_div(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                left,
                                right,
                                rep,
                            ),
                            rep,
                        ),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = index::V::<Word>::new();
            let mut y = index::V::<Word>::new();
            let mut zero = index::V::<Word>::new();
            // (0 - x) + y => y - x
            if OperationMatcher::match_word_sub::<_, ValueMatchWord>(
                (*this).matcher,
                index::V::from_v(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher).match_zero(index::V::from_v(zero))
            {
                y = right;
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    y,
                    x,
                    rep,
                );
            }
            // x + (0 - y) => x - y
            if OperationMatcher::match_word_sub::<_, ValueMatchWord>(
                (*this).matcher,
                index::V::from_v(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher).match_zero(index::V::from_v(zero))
            {
                x = left;
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    x,
                    y,
                    rep,
                );
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher).match_zero(index::V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    &WordBinopOpKind::SignedDiv,
                    &WordBinopOpKind::UnsignedDiv,
                    &WordBinopOpKind::UnsignedMod,
                    &WordBinopOpKind::SignedMod,
                ),
            )
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                T,
                EmitProjectionReducer<T>,
                U,
                ConstantOp,
                W,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep);
        }
        if left.base.eq(right.base) {
            let mut x = left;
            match kind {
                // x & x  =>  x
                // x | x  =>  x
                WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr => return x,
                // x ^ x  =>  0
                // x - x  =>  0
                // x % x  =>  0
                WordBinopOpKind::BitwiseXor
                | WordBinopOpKind::Sub
                | WordBinopOpKind::SignedMod
                | WordBinopOpKind::UnsignedMod => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                        T,
                        EmitProjectionReducer<T>,
                        U,
                        ConstantOp,
                        W,
                    >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero =
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            W,
                        >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep);
                    let result = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32Equal>::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::from_v(left), index::V::from_v(zero), rep.base)), ConstOrV::<Word32, u32>::new(0));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::zero_extend_word32_to_rep(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let mut ror = Self::try_reduce_to_ror::<U, V, X, Y, Z, T2, T2_2>(this, left, right, kind, rep);
        if ror.to_bool() {
            return *optional::deref_mut(&raw mut ror);
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_word_binop::<
            _,
            EmitProjectionReducer<T>,
            U,
            WordBinopOp,
            W,
        >(this as *mut UniformReducerAdapter<T>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn try_match_heap_object(this: *mut Self, idx: V<Any>, depth: i32) -> bool {
        let max_depth: i32 = 2;
        if depth == max_depth {
            return false;
        }
        if (*(*this).matcher).match_heap_constant(idx, ptr::null_mut()) {
            return true;
        }
        if (*(*this).matcher).is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>(V::from_v(idx)) {
            return true;
        }
        if (*(*this).matcher).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<TaggedBitcastOp, 0xff000000ff, 4294967375>::VALUE }>(V::from_v(idx)) {
            return true;
        }
        // A Phi whose inputs are all HeapObject is itself a HeapObject.
        let phi = (*(*this).matcher).try_cast_op_mask_t::<PhiOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<PhiOp, 0xff000000ff, 17179869284>::VALUE }>(V::from_v(idx));
        if !phi.is_null() {
            return all_of_container_op_index(
                OperationT::inputs(phi as *const OperationT<PhiOp>),
                move |input: V<Any>| Self::try_match_heap_object(this, input, depth.wrapping_add(1)),
            );
        }
        // For anything else, assume that it's not a heap object.
        false
    }

    #[inline]
    pub unsafe fn try_reduce_ror_in_tree<T: Copy, U: Copy>(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional<V<Word>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableShift<Word, V<Word>> + Word32Constant + ReduceIfReachableWordBinop<Word, V<Word>>,
    {
        // Traces tree of XOR or OR operations to find pairs of shifts that form
        // a rotation, and reduces them.
        //
        // Examples for 32-bit with another operand 'z':
        //   ((x << y) ^ z) ^ (x >>> (32 - y))  =>  (x ror (32 - y)) ^ z
        //   ((x << y) | z) | (x >>> (32 - y))  =>  (x ror (32 - y)) | z

        // DCHECK(kind == WordBinopOp::Kind::BitwiseXor || kind == WordBinopOp::Kind::BitwiseOr);
        let max_operands: usize = 8;
        rt::object!(SmallVector<OpIndex, 8>, operands = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        rt::object!(SmallVector<OpIndex, 8>, worklist = <SmallVector<OpIndex, 8>>::construct::<{ INLINE_SIZE_8 }>());
        SmallVector::push_back(worklist, left.base);
        SmallVector::push_back(worklist, right.base);
        let mut has_shl = false;
        let mut has_shr = false;
        // Searching for a tree of XORs (or ORs).
        while !SmallVector::empty(worklist) && SmallVector::size(operands) < max_operands {
            let current_op = *SmallVector::back_mut(worklist);
            SmallVector::pop_back(worklist, 1);
            let binop = (*(*this).matcher)
                .try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(V::from_op_index(current_op));
            if !binop.is_null() && (*binop).kind == kind {
                SmallVector::push_back(worklist, WordBinopOp::right(binop).base);
                SmallVector::push_back(worklist, WordBinopOp::left(binop).base);
            } else {
                SmallVector::push_back(operands, current_op);
                let shift = (*(*this).matcher)
                    .try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_op_index(current_op));
                if !shift.is_null() {
                    if matches!((*shift).kind, ShiftOpKind::ShiftLeft) {
                        has_shl = true;
                    }
                    if matches!((*shift).kind, ShiftOpKind::ShiftRightLogical) {
                        has_shr = true;
                    }
                }
            }
        }
        if !has_shl || !has_shr {
            return optional::new();
        }
        if SmallVector::size(operands) <= 2 {
            return optional::new();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < SmallVector::size(operands) {
            'next: {
                let op1 = *SmallVector::index_mut(operands, i);
                let s1 = (*(*this).matcher)
                    .try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_op_index(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j = i + 1;
                while j < SmallVector::size(operands) {
                    'next2: {
                        let op2 = *SmallVector::index_mut(operands, j);
                        let s2 = (*(*this).matcher)
                            .try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_op_index(op2));
                        if s2.is_null() {
                            break 'next2;
                        }
                        let shl_node: *const ShiftOp;
                        let shr_node: *const ShiftOp;
                        if matches!((*s1).kind, ShiftOpKind::ShiftLeft)
                            && matches!((*s2).kind, ShiftOpKind::ShiftRightLogical)
                        {
                            shl_node = s1;
                            shr_node = s2;
                        } else if matches!((*s1).kind, ShiftOpKind::ShiftRightLogical)
                            && matches!((*s2).kind, ShiftOpKind::ShiftLeft)
                        {
                            shl_node = s2;
                            shr_node = s1;
                        } else {
                            break 'next2;
                        }
                        if ShiftOp::left::<Word>(shl_node).base.ne(ShiftOp::left::<Word>(shr_node).base) {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if (*(*this).matcher)
                            .match_integral_word32_constant(V::from_v(ShiftOp::right(shl_node)), &raw mut l)
                            && (*(*this).matcher)
                                .match_integral_word32_constant(V::from_v(ShiftOp::right(shr_node)), &raw mut r)
                        {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.base.base.bit_width() as u32).wrapping_sub(1);
                            if (l & mask).wrapping_add(r & mask) == rep.base.base.bit_width() as u32 {
                                let ror =
                                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::rotate_right(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                        ShiftOp::left::<Word>(shl_node),
                                        ConstOrV::<Word32, u32>::from_v(ShiftOp::right(shr_node)),
                                        rep,
                                    );
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < SmallVector::size(operands) {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_binop(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), result, V::from_op_index(*SmallVector::index_mut(operands, k)), kind, rep);
                                    }
                                    k += 1;
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !SmallVector::empty(worklist) {
                                    result = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_binop(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), result, V::from_op_index(*SmallVector::back_mut(worklist)), kind, rep);
                                    SmallVector::pop_back(worklist, 1);
                                }
                                return optional::from_value(result);
                            }
                        }
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn try_reduce_to_ror<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional<index::V<Word>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + WordConstant<V, W, X, Y, Z>,
    {
        // Recognize rotation, we are matcher.Matching and transforming as follows
        // (assuming kWord32, kWord64 is handled correspondingly):
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if 1 <= y < 32
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if 1 <= y < 32
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // an effective rotation amount of 0.

        if !utils::eq(
            kind,
            any_of::<tuple_2_2<*const WordBinopOpKind, *const WordBinopOpKind>>::new(
                &WordBinopOpKind::BitwiseOr,
                &WordBinopOpKind::BitwiseXor,
            ),
        ) {
            return optional::new();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = Self::try_reduce_ror_in_tree::<T, U>(this, left, right, kind, rep);
        if ror.to_bool() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high =
            (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(index::V::from_v(left));
        if high.is_null() {
            return optional::new();
        }
        let mut low =
            (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(index::V::from_v(right));
        if low.is_null() {
            return optional::new();
        }
        if matches!((*low).kind, ShiftOpKind::ShiftLeft) {
            swap_mut(&raw mut low, &raw mut high);
        }
        if !matches!((*high).kind, ShiftOpKind::ShiftLeft) || !matches!((*low).kind, ShiftOpKind::ShiftRightLogical) {
            return optional::new();
        }
        let x = ShiftOp::left::<Word>(high);
        if ShiftOp::left::<Word>(low).base.ne(x.base) {
            return optional::new();
        }
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(ShiftOp::right(high)),
            rep,
            &raw mut _1,
            ptr::null_mut(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(ShiftOp::right(low)),
            rep,
            &raw mut _2,
            ptr::null_mut(),
        ) && _1.wrapping_add(_2) == rep.base.base.bit_width() as usize
            && _1 >= 0
            && _2 >= 0
        {
            if _1 == 0 || _2 == 0 {
                if matches!(kind, WordBinopOpKind::BitwiseXor) {
                    return optional::from_value(
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<
                            V,
                            W,
                            X,
                            Y,
                            Z,
                        >>::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0, rep
                        ),
                    );
                } else {
                    // DCHECK_EQ(kind, WordBinopOp::Kind::BitwiseOr);
                    return optional::from_value(x);
                }
            }
            return optional::from_value(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::rotate_right(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    x,
                    ConstOrV::<Word32, u32>::from_v(ShiftOp::right(low)),
                    rep,
                ),
            );
        }
        if matches!(kind, WordBinopOpKind::BitwiseXor) {
            // Can't guarantee that rotation amount is not 0.
            return optional::new();
        }
        // DCHECK_EQ(kind, WordBinopOp::Kind::BitwiseOr);
        let mut a = index::V::<Word>::new();
        let mut b = index::V::<Word>::new();
        let mut k: usize = 0;
        if OperationMatcher::match_word_sub::<_, ValueMatchWord>(
            (*this).matcher,
            index::V::from_v(ShiftOp::right(high)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(a),
            rep,
            &raw mut k,
            ptr::null_mut(),
        ) && b.base.eq(ShiftOp::right(low).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional::from_value(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::rotate_right(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    x,
                    ConstOrV::<Word32, u32>::from_v(index::V::cast(b)),
                    rep,
                ),
            );
        } else if OperationMatcher::match_word_sub::<_, ValueMatchWord>(
            (*this).matcher,
            index::V::from_v(ShiftOp::right(low)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(a),
            rep,
            &raw mut k,
            ptr::null_mut(),
        ) && b.base.eq(ShiftOp::right(high).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional::from_value(
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::rotate_right(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    x,
                    ConstOrV::<Word32, u32>::from_v(ShiftOp::right(low)),
                    rep,
                ),
            );
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        mut left: index::V<Word>,
        mut right: index::V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Tuple<Word, Word32>>
    where
        ReduceOverflowCheckedBinopContinuation<T>: ReduceWith4Args<
                index::V<Word>,
                index::V<Word>,
                OverflowCheckedBinopOpKind,
                WordRepresentation,
                OpIndex,
                W,
                (),
                (),
                (),
                (),
                0,
                (),
            >,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<MakeTupleOp>
            + WrapInTupleIfNeeded<ConstantOp>,
        ReduceMakeTupleContinuation<T>: ReduceWithArgs<ConstVector<index::V<Any>>, OpIndex, X, Y, W, (), Z, ()>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            Word32ConstantI32 + Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, W, (), (), (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_overflow_checked_binop::<
                _,
                EmitProjectionReducer<T>,
                U,
                OverflowCheckedBinopOp,
                W,
            >(
                this as *mut UniformReducerAdapter<T>, left, right, kind, rep
            ));
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(right))
        {
            return Self::reduce_overflow_checked_binop::<T, U, V, W, X, Y, Z>(this, right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(index::V::from_v(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word32_constant_i32(index::V::from_v(right), &raw mut _2)
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, &raw mut res),
                };
                return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::make_tuple_indices_2::<Word32, T, X, Y, W, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), res), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), overflow as i32)));
            }
        } else {
            // DCHECK_EQ(rep, WordRepresentation::word64());
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_integral_word64_constant_isize(index::V::from_v(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word64_constant_isize(index::V::from_v(right), &raw mut _2)
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, &raw mut res),
                };
                return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::make_tuple_indices_2::<Word64, T, X, Y, W, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_isize_isize::<T, W>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), res), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), overflow as i32)));
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if utils::eq(
            kind,
            any_of::<tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>>::new(
                &OverflowCheckedBinopOpKind::SignedAdd,
                &OverflowCheckedBinopOpKind::SignedSub,
            ),
        ) && (*(*this).matcher).match_zero(index::V::from_v(right))
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::make_tuple_indices_2::<Word, T, X, Y, W, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), left, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0));
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if (*(*this).matcher).match_integral_word_constant(index::V::from_v(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::make_tuple_indices_2::<Word, T, X, Y, W, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, W>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), false as i32));
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::make_tuple_indices_2::<Word, T, X, Y, W, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), left, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), false as i32));
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::int_sub_check_overflow::<Next, T, W, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<T, EmitProjectionReducer<T>, U, ConstantOp, W>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep), left, rep);
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::int_add_check_overflow::<Next, T, W, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), left, left, rep);
                }
            }
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedAdd) && left.base.eq(right.base) {
            let mut amount: u16 = 0;
            // untag_smi(x) + untag_smi(x)  =>  (x, false)
            // (where untag_smi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = index::V::<Word32>::new();
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                index::V::from_v(left),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return index::V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::make_tuple_indices_2::<Word32, T, X, Y, W, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), x, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0)));
            }
            // t1 = untag_smi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where untag_smi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind = WordBinopOpKind::Add;
            let mut t1 = index::V::<Word32>::new();
            let mut tk = index::V::<Word32>::new();
            if OperationMatcher::match_word_binop(
                (*this).matcher,
                index::V::from_v(left),
                ValueMatch::<Word32, u32>::new(&raw mut t1),
                ValueMatch::<Word32, u32>::new(&raw mut tk),
                OptionMatch::from_ptr(&raw mut bitwise_op_kind),
                OptionMatch::from_value(WordRepresentation::word32()),
            ) {
                let mut x = index::V::<Word32>::new();
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                    index::V::from_v(t1),
                    &raw mut x,
                    WordRepresentation::word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(index::V::from_v(tk), &raw mut k) {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::make_tuple_indices_2::<Word, T, X, Y, W, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_binop(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), index::V::from_v(x), index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), k << 1)), bitwise_op_kind, WordRepresentation::word32()), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_overflow_checked_binop::<
            _,
            EmitProjectionReducer<T>,
            U,
            OverflowCheckedBinopOp,
            W,
        >(this as *mut UniformReducerAdapter<T>, left, right, kind, rep))
    }

    /// Checks if {al, ah} is the result of an add128(x, 0, y, 0) and {bh} is
    /// another constant 0 high half, and returns the nested add128 if so.
    /// Returns nullptr if it fails to match the pattern.
    #[inline]
    pub unsafe fn try_match_add3(
        this: *mut Self,
        al: V<Word64>,
        ah: V<Word64>,
        bh: V<Word64>,
    ) -> *const Word64AddSub128BinopOp {
        let p0 =
            (*(*this).matcher).try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(V::from_v(al));
        if p0.is_null() || (*p0).index != 0 {
            return ptr::null();
        }
        let p1 =
            (*(*this).matcher).try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(V::from_v(ah));
        if p1.is_null() || (*p1).index != 1 {
            return ptr::null();
        }
        if ProjectionOp::input(p0).base.ne(ProjectionOp::input(p1).base) {
            return ptr::null();
        }
        if !(*(*(*this).matcher).get(V::from_v(al))).saturated_use_count.is(0)
            || !(*(*(*this).matcher).get(V::from_v(ah))).saturated_use_count.is(0)
        {
            return ptr::null();
        }
        let nested = (*(*this).matcher)
            .try_cast::<Word64AddSub128BinopOp, { OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 }>(V::from_v(
                ProjectionOp::input(p0),
            ));
        if nested.is_null() {
            return ptr::null();
        }
        if !matches!((*nested).kind, Word64AddSub128BinopOpKind::Add) {
            return ptr::null();
        }
        if !(*(*this).matcher).match_zero(V::from_v(Word64AddSub128BinopOp::left_high(nested)))
            || !(*(*this).matcher).match_zero(V::from_v(Word64AddSub128BinopOp::right_high(nested)))
            || !(*(*this).matcher).match_zero(V::from_v(bh))
        {
            return ptr::null();
        }
        nested
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        al: index::V<Word64>,
        ah: index::V<Word64>,
        bl: index::V<Word64>,
        bh: index::V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> index::V<Word64Pair>
    where
        ReduceWord64AddSub128BinopContinuation<T>: ReduceWith5Args<
                index::V<Word64>,
                index::V<Word64>,
                index::V<Word64>,
                index::V<Word64>,
                Word64AddSub128BinopOpKind,
                OpIndex,
                W,
                X,
                (),
                Y,
                (),
                (),
            >,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<Word64AddSub128BinopOp> + WrapInTupleIfNeeded<Word64Add3Op>,
        ReduceWord64Add3Continuation<T>:
            ReduceWith3Args<index::V<Word64>, index::V<Word64>, index::V<Word64>, OpIndex, W, X, (), Y, (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_word64_add_sub128_binop::<
                _,
                EmitProjectionReducer<T>,
                U,
                Word64AddSub128BinopOp,
                W,
                X,
                (),
                Y,
                (),
                (),
            >(this as *mut UniformReducerAdapter<T>, al, ah, bl, bh, kind));
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, al, ah, bh);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_add3_2::<T, W, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                    bl,
                );
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_add3_2::<T, W, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    al,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                );
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        index::V::from_op_index(UniformReducerAdapter::reduce_word64_add_sub128_binop::<
            _,
            EmitProjectionReducer<T>,
            U,
            Word64AddSub128BinopOp,
            W,
            X,
            (),
            Y,
            (),
            (),
        >(this as *mut UniformReducerAdapter<T>, al, ah, bl, bh, kind))
    }

    #[inline]
    pub unsafe fn reduce_comparison<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        mut left: index::V<Any>,
        mut right: index::V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> index::V<Word32>
    where
        T: OutputGraph
            + CurrentBlock
            + CurrentOperationOrigin
            + InputGraph
            + FinalizeBlock
            + PhaseZone
            + GeneratingUnreachableOperations,
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: WrapInTupleIfNeeded<ComparisonOp> + WrapInTupleIfNeeded<ConstantOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ConstantI32
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + Word32Constant
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
        V: GetSourcePositionFor,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_comparison::<
                _,
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
                T,
                ComparisonOp,
                V,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
                left,
                right,
                kind,
                rep,
            ));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return Self::reduce_compare_equal::<
                T,
                U,
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                V,
            >(this, left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = index::V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, index::V::cast(left)));
            right = index::V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, index::V::cast(right)));
        }
        if left.base.eq(right.base)
            && !utils::eq(
                rep,
                any_of::<tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>>::new(
                    &RegisterRepresentation::float32(),
                    &RegisterRepresentation::float64(),
                ),
            )
            && eq_3(
                kind,
                AnyOfComparisonOpKind::new(
                    &ComparisonOpKind::UnsignedLessThanOrEqual,
                    &ComparisonOpKind::SignedLessThanOrEqual,
                    &ComparisonOpKind::UnsignedLessThan,
                    &ComparisonOpKind::SignedLessThan,
                ),
            )
        {
            match kind {
                ComparisonOpKind::Equal => {
                    unreachable!();
                }
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 1),
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0),
            }
        }
        // constant folding
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(right))
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq(
                        kind,
                        any_of::<tuple_2_2<*const ComparisonOpKind, *const ComparisonOpKind>>::new(
                            &ComparisonOpKind::SignedLessThan,
                            &ComparisonOpKind::SignedLessThanOrEqual,
                        ),
                    ) {
                        let mut _1: isize = 0;
                        let mut _2: isize = 0;
                        if (*(*this).matcher).match_integral_word_constant(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                        ) && (*(*this).matcher).match_integral_word_constant(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                        ) {
                            match kind {
                                ComparisonOpKind::SignedLessThan => return <AssemblerOpInterface<
                                    ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                                > as Word32ConstantI32>::word32_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                    (_1 < _2) as i32,
                                ),
                                ComparisonOpKind::SignedLessThanOrEqual => return <AssemblerOpInterface<
                                    ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                                > as Word32ConstantI32>::word32_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                    (_1 <= _2) as i32,
                                ),
                                ComparisonOpKind::Equal
                                | ComparisonOpKind::UnsignedLessThan
                                | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    unreachable!();
                                }
                            }
                        }
                    } else {
                        let mut _1: usize = 0;
                        let mut _2: usize = 0;
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            ptr::null_mut(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            ptr::null_mut(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => return <AssemblerOpInterface<
                                    ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                                > as Word32ConstantI32>::word32_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                    (_1 < _2) as i32,
                                ),
                                ComparisonOpKind::UnsignedLessThanOrEqual => return <AssemblerOpInterface<
                                    ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                                > as Word32ConstantI32>::word32_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                    (_1 <= _2) as i32,
                                ),
                                ComparisonOpKind::Equal
                                | ComparisonOpKind::SignedLessThan
                                | ComparisonOpKind::SignedLessThanOrEqual => {
                                    unreachable!();
                                }
                            }
                        }
                    }
                }
                RegisterRepresentationEnum::Float32 => {
                    let mut _1 = 0.0f32;
                    let mut _2 = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => return <AssemblerOpInterface<
                                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                            > as Word32ConstantI32>::word32_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                (_1 < _2) as i32,
                            ),
                            ComparisonOpKind::SignedLessThanOrEqual => return <AssemblerOpInterface<
                                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                            > as Word32ConstantI32>::word32_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                (_1 <= _2) as i32,
                            ),
                            ComparisonOpKind::Equal
                            | ComparisonOpKind::UnsignedLessThan
                            | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                unreachable!();
                            }
                        }
                    }
                }
                RegisterRepresentationEnum::Float64 => {
                    let mut _1 = 0.0f64;
                    let mut _2 = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => return <AssemblerOpInterface<
                                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                            > as Word32ConstantI32>::word32_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                (_1 < _2) as i32,
                            ),
                            ComparisonOpKind::SignedLessThanOrEqual => return <AssemblerOpInterface<
                                ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                            > as Word32ConstantI32>::word32_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                (_1 <= _2) as i32,
                            ),
                            ComparisonOpKind::Equal
                            | ComparisonOpKind::UnsignedLessThan
                            | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                unreachable!();
                            }
                        }
                    }
                }
                _ => {
                    unreachable!();
                }
            }
        }
        if eq(rep.base, RegisterRepresentation::float64().base)
            && Self::is_float32_converted_to_float64(this, left)
            && Self::is_float32_converted_to_float64(this, right)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                Self::undo_float32_to_float64_conversion::<
                    T,
                    U,
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                    V,
                >(this, index::V::cast(left))
                .base,
                Self::undo_float32_to_float64_conversion::<
                    T,
                    U,
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                    V,
                >(this, index::V::cast(right))
                .base,
                kind,
                RegisterRepresentation::float32(),
            );
        }
        if rep.base.is_word() {
            let rep_w = WordRepresentation::with_rep(rep);
            if matches!(kind, ComparisonOpKind::UnsignedLessThanOrEqual) {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(left, rep_w, &raw mut k, ptr::null_mut())
                    && k == 0
                {
                    return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 1);
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && k == rep.base.max_unsigned_value()
                {
                    return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 1);
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        left,
                        index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                                ValueNumberingReducer<
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                                >,
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                                    >,
                                >,
                                T,
                                ConstantOp,
                                V,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0, rep_w
                            ),
                        ),
                        rep_w.base,
                    );
                }
            }
            if matches!(kind, ComparisonOpKind::UnsignedLessThan) {
                // x < 0  =>  false
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && k == 0
                {
                    return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0);
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(left, rep_w, &raw mut k, ptr::null_mut())
                    && k == rep.base.max_unsigned_value()
                {
                    return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0);
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = index::V::<Word>::new();
            let mut y = index::V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                right,
                &raw mut y,
                rep_w,
                &raw mut _2,
            ) && _1 == _2
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    x.base,
                    y.base,
                    kind,
                    rep_w.base,
                );
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = index::V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(index::V::from_v(left))).saturated_use_count.is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        x.base,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                                >,
                            >,
                            T,
                            ConstantOp,
                            V,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            unsigned(_2).wrapping_shl(_1 as u32),
                            rep_w,
                        )
                        .base,
                        kind,
                        rep_w.base,
                    );
                } else {
                    {
                        // If the shift has uses, we only apply the transformation if the
                        // result would be GVNed away.
                        let rhs = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                                >,
                            >,
                            T,
                            ConstantOp,
                            V,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            unsigned(_2).wrapping_shl(_1 as u32),
                            rep_w,
                        );
                        rt::object!(SmallVector<usize, 32>, storage = <SmallVector<usize, 32>>::construct::<{ INLINE_SIZE_32 }>());
                        let cmp = create_operation_comparison_op_word_representation(storage, x, rhs, kind, rep_w);
                        if ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::will_gvn_op(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), cmp) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), x.base, rhs.base, kind, rep_w.base);
                        }
                    }
                }
            }
            // k2 </<= (x >> k1)  =>  (k2 << k1) </<= x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                right,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(left, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(index::V::from_v(right))).saturated_use_count.is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                                >,
                            >,
                            T,
                            ConstantOp,
                            V,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            unsigned(_2).wrapping_shl(_1 as u32),
                            rep_w,
                        )
                        .base,
                        x.base,
                        kind,
                        rep_w.base,
                    );
                } else {
                    {
                        // If the shift has uses, we only apply the transformation if the
                        // result would be GVNed away.
                        let lhs = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>,
                                >,
                            >,
                            T,
                            ConstantOp,
                            V,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            unsigned(_2).wrapping_shl(_1 as u32),
                            rep_w,
                        );
                        rt::object!(SmallVector<usize, 32>, storage = <SmallVector<usize, 32>>::construct::<{ INLINE_SIZE_32 }>());
                        let cmp = create_operation_comparison_op_word_representation(storage, lhs, x, kind, rep_w);
                        if ValueNumberingReducer::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::will_gvn_op(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), cmp) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), lhs.base, x.base, kind, rep_w.base);
                        }
                    }
                }
            }
            // Map 64bit to 32bit comparisons.
            if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                let mut left_sign_extended = optional::<bool>::new_bool();
                let mut right_sign_extended = optional::<bool>::new_bool();
                if Self::is_word32_converted_to_word64(this, left, &raw mut left_sign_extended)
                    && Self::is_word32_converted_to_word64(this, right, &raw mut right_sign_extended)
                {
                    if ne_value_bool(&raw const left_sign_extended, &true)
                        && ne_value_bool(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let set_signed = |kind: ComparisonOpKind, is_signed: bool| match kind {
                            ComparisonOpKind::SignedLessThan | ComparisonOpKind::UnsignedLessThan => {
                                if is_signed {
                                    ComparisonOpKind::SignedLessThan
                                } else {
                                    ComparisonOpKind::UnsignedLessThan
                                }
                            }
                            ComparisonOpKind::SignedLessThanOrEqual | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                if is_signed {
                                    ComparisonOpKind::SignedLessThanOrEqual
                                } else {
                                    ComparisonOpKind::UnsignedLessThanOrEqual
                                }
                            }
                            ComparisonOpKind::Equal => unreachable!(),
                        };
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            Self::undo_word32_to_word64_conversion::<T, U>(
                                this,
                                index::V::from_v(index::V::<Word64>::cast(left)),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion::<T, U>(
                                this,
                                index::V::from_v(index::V::<Word64>::cast(right)),
                            )
                            .base,
                            set_signed(kind, false),
                            WordRepresentation::word32().base,
                        );
                    } else if ne_value_bool(&raw const left_sign_extended, &false)
                        && ne_value_bool(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            Self::undo_word32_to_word64_conversion::<T, U>(
                                this,
                                index::V::from_v(index::V::<Word64>::cast(left)),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion::<T, U>(
                                this,
                                index::V::from_v(index::V::<Word64>::cast(right)),
                            )
                            .base,
                            kind,
                            WordRepresentation::word32().base,
                        );
                    }
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_comparison::<
            _,
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
            T,
            ComparisonOp,
            V,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_shift<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        mut left: index::V<Word>,
        right: index::V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        ReduceShiftContinuation<T>: ReduceWith4Args<
                index::V<Word>,
                index::V<Word32>,
                ShiftOpKind,
                WordRepresentation,
                OpIndex,
                W,
                X,
                Y,
                (),
                Z,
                0,
                (),
            >,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>:
            WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Word32ConstantI32
            + Word32Constant
            + ReduceIfReachableShift<Word, index::V<Word>>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>,
        ReduceUnreachableContinuation<T>: Reduce<OpIndex, W, X, Y, (), ()>,
        ReduceConstantContinuation<T>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, Y, (), (), (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_shift::<
                _,
                _,
                EmitProjectionReducer<T>,
                U,
                ShiftOp,
                ShiftOp,
                W,
                X,
                Y,
                (),
                Z,
            >(
                this as *mut UniformReducerAdapter<T>, left, right, kind, rep
            ));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            index::V::from_v(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher).match_integral_word32_constant(index::V::from_v(right), &raw mut amount) {
                amount = amount & (rep.base.base.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::unreachable::<
                                    T,
                                    EmitProjectionReducer<T>,
                                    U,
                                    UnreachableOp,
                                    W,
                                    X,
                                    Y,
                                >(rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<U>(this),
                                ));
                                return index::V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => {
                                return index::V::from_v(<AssemblerOpInterface<
                                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                                > as Word32ConstantI32>::word32_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    (c_signed as i32).wrapping_shr(amount),
                                ));
                            }
                            WordRepresentationEnum::Word64 => {
                                return index::V::from_v(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                                >::word64_constant_isize_isize::<T, Y>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    c_signed.wrapping_shr(amount),
                                ));
                            }
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => return index::V::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                        > as Word32Constant>::word32_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            (c_unsigned as u32).wrapping_shr(amount),
                        )),
                        WordRepresentationEnum::Word64 => {
                            return index::V::from_v(
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                    T,
                                    EmitProjectionReducer<T>,
                                    U,
                                    ConstantOp,
                                    Y,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    c_unsigned.wrapping_shr(amount),
                                ),
                            );
                        }
                    },
                    ShiftOpKind::ShiftLeft => {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            Y,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            c_unsigned.wrapping_shl(amount),
                            rep,
                        );
                    }
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => return index::V::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                        > as Word32Constant>::word32_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            rotate_right32(c_unsigned as u32, amount),
                        )),
                        WordRepresentationEnum::Word64 => {
                            return index::V::from_v(
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                    T,
                                    EmitProjectionReducer<T>,
                                    U,
                                    ConstantOp,
                                    Y,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    rotate_right64(c_unsigned, amount as usize),
                                ),
                            );
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => return index::V::from_v(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
                        > as Word32Constant>::word32_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            rotate_left32(c_unsigned as u32, amount),
                        )),
                        WordRepresentationEnum::Word64 => {
                            return index::V::from_v(
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word64_constant_2::<
                                    T,
                                    EmitProjectionReducer<T>,
                                    U,
                                    ConstantOp,
                                    Y,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                                    rotate_left64(c_unsigned, amount as usize),
                                ),
                            );
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if (*(*this).matcher).match_integral_word32_constant_i32(index::V::from_v(right), &raw mut amount)
            && 0 <= amount
            && amount < rep.base.base.bit_width() as i32
        {
            if amount == 0 {
                return left;
            }
            if matches!(kind, ShiftOpKind::ShiftLeft) {
                // If x >> K only shifted out zeros:
                // (x >> K) << L => x           if K == L
                // (x >> K) << L => x >> (K-L) if K > L
                // (x >> K) << L => x << (L-K)  if K < L
                // Since this is used for Smi untagging, we currently only need it for
                // signed shifts.
                let mut k: i32 = 0;
                let mut x = index::V::<Word>::new();
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    index::V::from_v(left),
                    &raw mut x,
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift_right_arithmetic_shift_out_zeros(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), x, ConstOrV::new(k.wrapping_sub(l) as u32), rep);
                    } else if k < l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            x,
                            ConstOrV::new(l.wrapping_sub(k) as u32),
                            rep,
                        );
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher).match_constant_right_shift(index::V::from_v(left), &raw mut x, rep, &raw mut k)
                    && k == amount
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                        x,
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                            T,
                            EmitProjectionReducer<T>,
                            U,
                            ConstantOp,
                            Y,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            rep.max_unsigned_value().wrapping_shl(k as u32),
                            rep,
                        ),
                        rep,
                    );
                }
            }
            if utils::eq(
                kind,
                any_of::<tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = index::V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    index::V::from_v(left),
                    &raw mut x,
                    ShiftOpKind::ShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.base.base.bit_width() as i32 - 1 && Self::is_bit(this, x) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::word_constant_2::<
                                T,
                                EmitProjectionReducer<T>,
                                U,
                                ConstantOp,
                                Y,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), 0, rep
                            ),
                            x,
                            rep,
                        );
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.base.base.bit_width() as i32 - 8 && Self::is_int8(this, x) {
                        return x;
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.base.base.bit_width() as i32 - 16 && Self::is_int16(this, x) {
                        return x;
                    }
                }
            }
            // Fold consecutive right shifts of the same kind:
            //   (x >> a) >> b  =>  x >> (a + b)  if a + b < rep.bit_width()
            // For arithmetic shifts we also handle the
            // `ShiftRightArithmeticShiftOutZeros` variant: this kind requires that
            // the shifted-out bits are zero, which we cannot in general prove for a
            // composed shift. So if either input is plain `ShiftRightArithmetic`
            // we demote the result to plain `ShiftRightArithmetic`; only when both
            // inputs are `ShiftRightArithmeticShiftOutZeros` do we keep that kind.
            // Mixing logical and arithmetic shifts is unsafe (different sign
            // behaviour for the bits between `a` and `a+b`), so we only fold
            // logical+logical and arithmetic+arithmetic.
            if eq_4(
                kind,
                any_of::<tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    &ShiftOpKind::ShiftRightLogical,
                ),
            ) {
                let mut x = index::V::<Word>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher).match_constant_shift(
                    index::V::from_v(left),
                    &raw mut x,
                    &raw mut inner_kind,
                    &raw mut inner_rep,
                    &raw mut inner_amount,
                ) && eq(inner_rep.base.base, rep.base.base)
                    && inner_amount.wrapping_add(amount) < rep.base.base.bit_width() as i32
                {
                    let inner_is_arith = matches!(
                        inner_kind,
                        ShiftOpKind::ShiftRightArithmetic | ShiftOpKind::ShiftRightArithmeticShiftOutZeros
                    );
                    let outer_is_arith = matches!(
                        kind,
                        ShiftOpKind::ShiftRightArithmetic | ShiftOpKind::ShiftRightArithmeticShiftOutZeros
                    );
                    if inner_is_arith && outer_is_arith {
                        let combined_kind: ShiftOpKind =
                            if matches!(inner_kind, ShiftOpKind::ShiftRightArithmeticShiftOutZeros)
                                && matches!(kind, ShiftOpKind::ShiftRightArithmeticShiftOutZeros)
                            {
                                ShiftOpKind::ShiftRightArithmeticShiftOutZeros
                            } else {
                                ShiftOpKind::ShiftRightArithmetic
                            };
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            x,
                            ConstOrV::new(inner_amount.wrapping_add(amount) as u32),
                            combined_kind,
                            rep,
                        );
                    }
                    if matches!(inner_kind, ShiftOpKind::ShiftRightLogical)
                        && matches!(kind, ShiftOpKind::ShiftRightLogical)
                    {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                            x,
                            ConstOrV::new(inner_amount.wrapping_add(amount) as u32),
                            ShiftOpKind::ShiftRightLogical,
                            rep,
                        );
                    }
                    // Mixed logical/arithmetic: skip for safety.
                }
            }
        }
        // Drop an explicit mask of the shift amount when the machine instruction
        // masks it the same way anyway:  x << (y & 31)  =>  x << y.  Any mask that
        // keeps the low five bits works, not just 0x1f exactly: the extra bits it
        // leaves set are discarded by the machine's own masking.
        if eq(rep.base.base, WordRepresentation::word32().base.base) && SupportedOperations::word32_shift_is_safe() {
            let shift_mask: usize = 31;
            let mut amount = index::V::<Word32>::new();
            let mut mask: usize = 0;
            if OperationMatcher::match_bitwise_and_with_constant::<_, u32>(
                (*this).matcher,
                index::V::from_v(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::shift(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                    left,
                    ConstOrV::<Word32, u32>::from_v(amount),
                    kind,
                    rep,
                );
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_shift::<
            _,
            _,
            EmitProjectionReducer<T>,
            U,
            ShiftOp,
            ShiftOp,
            W,
            X,
            Y,
            (),
            Z,
        >(this as *mut UniformReducerAdapter<T>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_branch_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> index::V<None_>
    where
        T: GeneratingUnreachableOperations + Get + OutputGraph,
        BranchEliminationReducer<W>: ReduceGoto<(), (), (), ()> + ReduceBranch,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::match_bool_constant(this, index::V::from_op_index(condition));
            if decision.to_bool() {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::goto_3::<
                    V,
                    BranchEliminationReducer<W>,
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    if *optional::deref_mut(&raw mut decision) { if_true } else { if_false },
                );
                return index::V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let mut new_condition = optional::<OpIndex>::from_optional(&mut Self::reduce_branch_condition::<T, U>(
                this,
                index::V::from_op_index(condition),
                &raw mut negated,
            ));
            if new_condition.to_bool() {
                if negated {
                    swap_mut(&raw mut if_true, &raw mut if_false);
                    hint = negate_branch_hint(hint);
                }
                return Self::reduce_branch_2::<T, U, V, W>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    *optional::value_mut(&raw mut new_condition),
                    if_true,
                    if_false,
                    hint,
                );
            }
        }
        <BranchEliminationReducer<W> as ReduceBranch>::reduce_branch(
            this as *mut BranchEliminationReducer<W>,
            index::V::<Word32>::from_op_index(condition),
            if_true,
            if_false,
            hint,
        )
    }

    #[inline]
    pub unsafe fn reduce_branch<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Goto + Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
        UniformReducerAdapter<V>: assembler::ReduceBranch<OpIndex, W, X>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::match_bool_constant(this, index::V::from_op_index(condition));
            if decision.to_bool() {
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Goto>::goto(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    if *optional::deref_mut(&raw mut decision) { if_true } else { if_false },
                );
                return index::V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let mut new_condition = optional::<OpIndex>::from_optional(&mut Self::reduce_branch_condition::<T, U>(
                this,
                index::V::from_op_index(condition),
                &raw mut negated,
            ));
            if new_condition.to_bool() {
                if negated {
                    swap_mut(&raw mut if_true, &raw mut if_false);
                    hint = negate_branch_hint(hint);
                }
                return Self::reduce_branch::<T, U, V, W, X>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    *optional::value_mut(&raw mut new_condition),
                    if_true,
                    if_false,
                    hint,
                );
            }
        }
        index::V::from_op_index(<UniformReducerAdapter<V> as assembler::ReduceBranch<OpIndex, W, X>>::reduce_branch(
            this as *mut UniformReducerAdapter<V>,
            condition,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_word32<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        condition: index::V<Word32>,
        frame_state: index::V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> index::V<None_>
    where
        BranchEliminationReducer<T>: ReduceDeoptimizeIf,
        U: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >: WrapInTupleIfNeeded<DeoptimizeOp>,
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    {
        if should_skip_optimization_step() {
            return <BranchEliminationReducer<T> as ReduceDeoptimizeIf>::reduce_deoptimize_if(
                this as *mut BranchEliminationReducer<T>,
                condition,
                frame_state,
                negated,
                parameters,
            );
        }
        let mut decision = Self::match_bool_constant(this, index::V::from_v(condition));
        if decision.to_bool() {
            if *optional::deref_mut(&raw mut decision) != negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::deoptimize::<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                    >,
                    U,
                    DeoptimizeOp,
                    U,
                    GraphEmitter<StackBottom<U, V>>,
                    GraphEmitter<StackBottom<U, V>>,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), frame_state, parameters);
            }
            // `deoptimize_if` doesn't produce a value.
            return index::V::invalid();
        }
        let mut new_condition = Self::reduce_branch_condition::<U, V>(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            Self::reduce_deoptimize_if_word32::<T, U, V>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                *optional::value_mut(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            <BranchEliminationReducer<T> as ReduceDeoptimizeIf>::reduce_deoptimize_if(
                this as *mut BranchEliminationReducer<T>,
                condition,
                frame_state,
                negated,
                parameters,
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        condition: index::V<Word32>,
        frame_state: index::V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> index::V<None_>
    where
        ReduceDeoptimizeIfContinuation<T>: ReduceWith4Args<
                index::V<Word32>,
                index::V<EagerFrameState>,
                bool,
                *const DeoptimizeParameters,
                OpIndex,
                W,
                X,
                Y,
                (),
                Z,
                0,
                (),
            >,
        U: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<DeoptimizeIfOp> + WrapInTupleIfNeeded<DeoptimizeOp>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
        ReduceDeoptimizeContinuation<T>:
            ReduceWith2Args<index::V<EagerFrameState>, *const DeoptimizeParameters, OpIndex, W, X, Y, (), (), ()>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(UniformReducerAdapter::reduce_deoptimize_if::<
                _,
                _,
                EmitProjectionReducer<T>,
                U,
                DeoptimizeIfOp,
                DeoptimizeIfOp,
                W,
                X,
                Y,
                (),
                Z,
            >(
                this as *mut UniformReducerAdapter<T>,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::match_bool_constant(this, index::V::from_v(condition));
        if decision.to_bool() {
            if *optional::deref_mut(&raw mut decision) != negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<U, V>>>>::deoptimize::<
                    T,
                    EmitProjectionReducer<T>,
                    U,
                    DeoptimizeOp,
                    W,
                    X,
                    Y,
                >(rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)), frame_state, parameters);
            }
            // `deoptimize_if` doesn't produce a value.
            return index::V::invalid();
        }
        let mut new_condition = Self::reduce_branch_condition::<U, V>(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            Self::reduce_deoptimize_if::<T, U, V, W, X, Y, Z>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<U>(this)),
                *optional::value_mut(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            index::V::<None_>::from_op_index(UniformReducerAdapter::reduce_deoptimize_if::<
                _,
                _,
                EmitProjectionReducer<T>,
                U,
                DeoptimizeIfOp,
                DeoptimizeIfOp,
                W,
                X,
                Y,
                (),
                Z,
            >(
                this as *mut UniformReducerAdapter<T>,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if_2<T: Copy, U: Copy, V: Copy>(
        this: *mut Self,
        condition: index::V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> index::V<None_>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
        BranchEliminationReducer<V>: ReduceTrapIf,
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: WrapInTupleIfNeeded<WasmTrapOp>,
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut decision = Self::match_bool_constant(this, index::V::from_v(condition));
            if decision.to_bool() {
                if *optional::deref_mut(&raw mut decision) != negated {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::wasm_trap_eager_frame_state::<
                        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                        T,
                        GraphEmitter<StackBottom<T, U>>,
                        GraphEmitter<StackBottom<T, U>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), frame_state, trap_id
                    );
                }
                // `trap_if` doesn't produce a value.
                return index::V::invalid();
            }
            let mut new_condition = Self::reduce_branch_condition::<T, U>(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return Self::reduce_trap_if_2::<T, U, V>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    *optional::value_mut(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        <BranchEliminationReducer<V> as ReduceTrapIf>::reduce_trap_if(
            this as *mut BranchEliminationReducer<V>,
            condition,
            frame_state,
            negated,
            trap_id,
        )
    }

    #[inline]
    pub unsafe fn reduce_trap_if<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        condition: index::V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> index::V<None_>
    where
        T: GeneratingUnreachableOperations + OutputGraph,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
        ReduceTrapIfContinuation<V>:
            ReduceWith4Args<index::V<Word32>, OptionalV<EagerFrameState>, bool, TrapId, OpIndex, W, X, X, (), Y, 0, ()>,
        EmitProjectionReducer<V>: WrapInTupleIfNeeded<TrapIfOp> + WrapInTupleIfNeeded<WasmTrapOp>,
        ReduceWasmTrapContinuation<V>:
            ReduceWith2Args<OptionalV<EagerFrameState>, TrapId, OpIndex, W, X, X, (), (), ()>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut decision = Self::match_bool_constant(this, index::V::from_v(condition));
            if decision.to_bool() {
                if *optional::deref_mut(&raw mut decision) != negated {
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::wasm_trap_eager_frame_state::<
                        V,
                        W,
                        X,
                        X,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), frame_state, trap_id
                    );
                }
                // `trap_if` doesn't produce a value.
                return index::V::invalid();
            }
            let mut new_condition = Self::reduce_branch_condition::<T, U>(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return Self::reduce_trap_if::<T, U, V, W, X, Y>(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    *optional::value_mut(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_trap_if::<
            _,
            _,
            EmitProjectionReducer<V>,
            T,
            TrapIfOp,
            TrapIfOp,
            W,
            X,
            X,
            (),
            Y,
        >(
            this as *mut UniformReducerAdapter<V>, condition, frame_state, negated, trap_id
        ))
    }

    #[inline]
    pub unsafe fn reduce_select_2<T: Copy>(
        this: *mut Self,
        cond: V<Word32>,
        mut vtrue: V<Any>,
        mut vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any>
    where
        BranchEliminationReducer<T>: ReduceSelect,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::match_bool_constant(this, V::from_v(cond));
            if decision.to_bool() {
                return *if *optional::deref_mut(&raw mut decision) { &raw mut vtrue } else { &raw mut vfalse };
            }
        }
        <BranchEliminationReducer<T> as ReduceSelect>::reduce_select(
            this as *mut BranchEliminationReducer<T>,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        )
    }

    #[inline]
    pub unsafe fn reduce_select<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        cond: index::V<Word32>,
        mut vtrue: index::V<Any>,
        mut vfalse: index::V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> index::V<Any>
    where
        ReduceSelectContinuation<T>: ReduceWith6Args<
                index::V<Word32>,
                index::V<Any>,
                index::V<Any>,
                RegisterRepresentation,
                BranchHint,
                SelectOpImplementation,
                OpIndex,
                V,
                W,
                X,
                (),
                Y,
                (),
            >,
        U: OutputGraph,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<SelectOp>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::match_bool_constant(this, index::V::from_v(cond));
            if decision.to_bool() {
                return *if *optional::deref_mut(&raw mut decision) { &raw mut vtrue } else { &raw mut vfalse };
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_select::<
            _,
            _,
            _,
            EmitProjectionReducer<T>,
            U,
            SelectOp,
            SelectOp,
            V,
            W,
            X,
            (),
            Y,
        >(this as *mut UniformReducerAdapter<T>, cond, vtrue, vfalse, rep, hint, implem))
    }

    #[inline]
    pub unsafe fn reduce_static_assert<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        condition: index::V<Word32>,
        source: *const i8,
    ) -> index::V<None_>
    where
        ReduceStaticAssertContinuation<T>: ReduceWith2Args<index::V<Word32>, *const i8, OpIndex, U, V, W, X, (), ()>,
        Y: OutputGraph,
        EmitProjectionReducer<T>: WrapInTupleIfNeeded<StaticAssertOp>,
    {
        'no_change: {
            let mut decision = Self::match_bool_constant(this, index::V::from_v(condition));
            if decision.to_bool() {
                if *optional::deref_mut(&raw mut decision) {
                    // Drop the assert, the condition holds true.
                    return index::V::invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_static_assert::<
            _,
            EmitProjectionReducer<T>,
            Y,
            StaticAssertOp,
            U,
            V,
            W,
            X,
            (),
        >(this as *mut UniformReducerAdapter<T>, condition, source))
    }

    #[inline]
    pub unsafe fn reduce_switch_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        input: index::V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> index::V<None_>
    where
        T: GeneratingUnreachableOperations + Get + OutputGraph,
        BranchEliminationReducer<W>: ReduceGoto<(), (), (), ()> + ReduceSwitch,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(index::V::from_v(input), &raw mut value) {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::goto_3::<
                            V,
                            BranchEliminationReducer<W>,
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (*if_value).destination
                        );
                        return index::V::new();
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::goto_3::<
                    V,
                    BranchEliminationReducer<W>,
                    (),
                    (),
                    (),
                >(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), default_case);
                return index::V::new();
            }
        }
        <BranchEliminationReducer<W> as ReduceSwitch>::reduce_switch(
            this as *mut BranchEliminationReducer<W>,
            input,
            cases,
            default_case,
            default_hint,
        )
    }

    #[inline]
    pub unsafe fn reduce_switch<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        input: index::V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Goto,
        UniformReducerAdapter<V>: assembler::ReduceSwitch<index::V<Word32>, W, X>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(index::V::from_v(input), &raw mut value) {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Goto>::goto(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            (*if_value).destination,
                        );
                        return index::V::new();
                    }
                }
                <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Goto>::goto(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    default_case,
                );
                return index::V::new();
            }
        }
        index::V::from_op_index(
            <UniformReducerAdapter<V> as assembler::ReduceSwitch<index::V<Word32>, W, X>>::reduce_switch(
                this as *mut UniformReducerAdapter<V>,
                input,
                cases,
                default_case,
                default_hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_store<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        mut value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        mut offset: i32,
        mut element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            IntPtrConstant + Word32ConstantI32 + ReduceIfReachableShift<Word, index::V<Word>> + Word32Constant,
        T: GeneratingUnreachableOperations + OutputGraph,
        ReduceStoreContinuation<V>: ReduceWith11Args<W, X, Y, (), (), Z>,
        EmitProjectionReducer<V>: WrapInTupleIfNeeded<StoreOp>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if stored_rep.size_in_bytes() <= 4 {
                value = Self::try_remove_word32_to_word64_conversion(this, index::V::from_op_index(value)).base;
            }
            index = OptionalOpIndex::from_op_index(Self::reduce_memory_index::<T, U>(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = Self::reduce_with_truncation::<T, U>(
                        this,
                        index::V::from_op_index(value),
                        u8::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::reduce_with_truncation::<T, U>(
                        this,
                        index::V::from_op_index(value),
                        u16::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::reduce_with_truncation::<T, U>(
                        this,
                        index::V::from_op_index(value),
                        u32::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627840>::VALUE }>(index::V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*(*this).matcher).cast::<WordBinopOp>(index::V::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::store_optional_op_index_atomic_memory_order::<Next, V, W, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return index::V::invalid();
            }
            return index::V::from_op_index(UniformReducerAdapter::reduce_store::<
                EmitProjectionReducer<V>,
                T,
                (),
                (),
                (),
                W,
                X,
                Y,
                (),
                (),
                Z,
            >(
                this as *mut UniformReducerAdapter<V>,
                base_idx,
                index,
                value,
                kind,
                stored_rep,
                write_barrier,
                memory_order,
                offset,
                element_scale,
                maybe_initializing_or_transitioning,
                maybe_trusted_pointer_tag,
            ));
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_store::<
            EmitProjectionReducer<V>,
            T,
            (),
            (),
            (),
            W,
            X,
            Y,
            (),
            (),
            Z,
        >(
            this as *mut UniformReducerAdapter<V>,
            base_idx,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_scale,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        ))
    }

    #[inline]
    pub unsafe fn reduce_load<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_scale: u8,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            IntPtrConstant + HeapConstant<Map> + Word32Constant,
        ReduceLoadContinuation<V>: ReduceWith7Args<
                OpIndex,
                OptionalOpIndex,
                LoadOpKind,
                MemoryRepresentation,
                RegisterRepresentation,
                i32,
                u8,
                OpIndex,
                W,
                X,
                Y,
                Z,
                (),
            >,
        T: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<V>: WrapInTupleIfNeeded<LoadOp>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            loop {
                index = OptionalOpIndex::from_op_index(Self::reduce_memory_index::<T, U>(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base_bit() && !index.base.valid() {
                    let mut left = index::V::<Word64>::new();
                    let mut right = index::V::<Word64>::new();
                    if OperationMatcher::match_word_add::<_, ValueMatch<Word64, usize>>(
                        (*this).matcher,
                        index::V::from_op_index(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::word_ptr(),
                    ) && Self::try_adjust_offset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher).get(index::V::from_v(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base_bit() && !kind.is_atomic() && !index.base.valid() {
                let base = (*(*this).matcher)
                    .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(index::V::from_op_index(base_idx));
                if !base.is_null()
                    && utils::eq(
                        (*base).kind,
                        any_of::<tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>>::new(
                            &ConstantOpKind::HeapObject,
                            &ConstantOpKind::CompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map)
                        && utils::eq(
                            loaded_rep,
                            any_of::<tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>>::new(
                                &MemoryRepresentation::tagged_pointer(),
                                &MemoryRepresentation::any_tagged(),
                            ),
                        )
                    {
                        // DCHECK_EQ(result_rep, RegisterRepresentation::Tagged());
                        // Only few loads should be loading the map from a ConstantOp
                        // HeapObject, so unparking the JSHeapBroker here rather than before
                        // the optimization pass itself it probably more efficient.

                        // DCHECK_IMPLIES(pkind != TurboshaftPipelineKind::CSA && pkind != TurboshaftPipelineKind::TSABuiltin, broker
                        //     != nullptr);
                        if !(*this).broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            let map = try_make_ref::<_, MapRef>(
                                (*this).broker,
                                HeapObject::map(ConstantOp::handle(base).arrow_heap_object().arrow()),
                                Flags::<u32, u32, u32>::new(),
                            );
                            if Self::map_load_can_be_constant_folded(this, map) {
                                return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as HeapConstant<Map>>::heap_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), MapRef::object(ArrowOperatorHelper::arrow(&mut map.arrow()))).base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String, length)
                        && eq_memory_representation(loaded_rep, MemoryRepresentation::uint32())
                    {
                        // DCHECK_EQ(result_rep, RegisterRepresentation::word32());
                        // DCHECK_IMPLIES(pkind != TurboshaftPipelineKind::CSA && pkind != TurboshaftPipelineKind::TSABuiltin, broker
                        //     != nullptr);
                        if !(*this).broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            let ref_ = try_make_ref_handle_heap_object(
                                (*this).broker,
                                ConstantOp::handle(base),
                                Flags::<u32, u32, u32>::new(),
                            );
                            if ref_.has_value()
                                && ObjectRef::is_string(
                                    ArrowOperatorHelper::arrow(&mut ref_.arrow()) as *const ObjectRef
                                )
                            {
                                return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), StringRef::length(&ObjectRef::as_string(ArrowOperatorHelper::arrow(&mut ref_.arrow()) as *const ObjectRef))).base;
                            }
                        }
                    }
                    // TODO(dmercadier): consider constant-folding other accesses, in
                    // particular for constant objects (ie, if
                    // base->handle()->in_read_only_space() is true). We have to be a bit
                    // careful though, because loading could be invalid (since we could
                    // be in unreachable code). (all objects have a map, so loading the map
                    // should always be safe, regardless of whether we are generating
                    // unreachable code or not)
                }
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627840>::VALUE }>(index::V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*(*this).matcher).cast::<WordBinopOp>(index::V::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::load_optional_op_index_register_representation_op_index::<Next, V, W, X, Y, Z>(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapter::reduce_load::<EmitProjectionReducer<V>, W, X, Y, Z, T, LoadOp, ()>(
                this as *mut UniformReducerAdapter<V>,
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        UniformReducerAdapter::reduce_load::<EmitProjectionReducer<V>, W, X, Y, Z, T, LoadOp, ()>(
            this as *mut UniformReducerAdapter<V>,
            base_idx,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_scale,
        )
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        this: *mut Self,
        input: index::V<Simd256>,
        lane: u8,
    ) -> index::V<Simd128>
    where
        T: Get + GeneratingUnreachableOperations + OutputGraph,
        ReduceSimd128ConstantContinuation<V>: ReduceWithArgs<*const u8, OpIndex, W, X, X, (), Y, ()>,
        EmitProjectionReducer<V>: WrapInTupleIfNeeded<Simd128ConstantOp> + WrapInTupleIfNeeded<Simd256Extract128LaneOp>,
        ReduceSimd256Extract128LaneContinuation<V>:
            ReduceWith2Args<index::V<Simd256>, u8, OpIndex, W, X, (), Y, (), ()>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = Operation::try_cast::<
                Simd256ConstantOp,
                { OperationT::<Simd256ConstantOp>::OPCODE as u8 },
            >(<T as Get>::get(Self::asm::<T>(this), input.base));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::simd128_constant_2::<
                        V,
                        W,
                        X,
                        X,
                        Y,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        array::data(&raw const (*constant_input).value),
                    );
                }
                1 => {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::simd128_constant_2::<
                        V,
                        W,
                        X,
                        X,
                        Y,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        array::index(&raw const (*constant_input).value, (SIMD256_SIZE / 2) as usize),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_simd256_extract128_lane::<
            _,
            EmitProjectionReducer<V>,
            T,
            Simd256Extract128LaneOp,
            W,
            X,
            (),
            Y,
            (),
            (),
        >(this as *mut UniformReducerAdapter<V>, input, lane))
    }

    #[inline]
    pub unsafe fn reduce_compare_equal<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        mut left: index::V<Any>,
        mut right: index::V<Any>,
        rep: RegisterRepresentation,
    ) -> index::V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ConstantI32
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + Word32Constant
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
        ReduceComparisonContinuation<V>: ReduceWith4Args<
                index::V<Any>,
                index::V<Any>,
                ComparisonOpKind,
                RegisterRepresentation,
                OpIndex,
                W,
                (),
                (),
                (),
                (),
                0,
                (),
            >,
        T: OutputGraph + GeneratingUnreachableOperations,
        EmitProjectionReducer<V>: WrapInTupleIfNeeded<ComparisonOp> + WrapInTupleIfNeeded<ConstantOp>,
        ReduceConstantContinuation<V>: ReduceWith2Args<ConstantOpKind, usize, OpIndex, W, (), (), (), (), ()>,
    {
        if left.base.eq(right.base) && !rep.base.is_float() {
            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 1);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = index::V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, index::V::cast(left)));
            right = index::V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, index::V::cast(right)));
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(right))
        {
            return Self::reduce_compare_equal::<T, U, V, W>(this, right, left, rep);
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(right)) {
            if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(left)) {
                // k1 == k2  =>  k
                match rep.value() {
                    RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                        let mut _1: usize = 0;
                        let mut _2: usize = 0;
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            ptr::null_mut(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            ptr::null_mut(),
                        ) {
                            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (_1 == _2) as i32);
                        }
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o1));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o2));
                            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (o1.base.address() == o2.base.address()) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Float32 => {
                        let mut _1 = 0.0f32;
                        let mut _2 = 0.0f32;
                        if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                        {
                            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (_1 == _2) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Float64 => {
                        let mut _1 = 0.0f64;
                        let mut _2 = 0.0f64;
                        if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                        {
                            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (_1 == _2) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Tagged => 'switch: {
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o1));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o2));
                            if is_string_heap_object(o1.deref_heap_object())
                                && is_string_heap_object(o2.deref_heap_object())
                            {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 1);
                                }
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (o1.base.address() == o2.base.address()) as i32);
                        }
                        if (Self::try_match_heap_object(this, left, 0) && (*(*this).matcher).is_op_mask_t::<{
                            OP_MASK_T_MASK_1095216660735
                        }, {
                            OpMaskT::<ConstantOp, 0xff000000ff, 17179869266>::VALUE
                        }>(
                            index::V::from_v(right)
                        )) || (Self::try_match_heap_object(this, right, 0) && (*(*this).matcher).is_op_mask_t::<{
                            OP_MASK_T_MASK_1095216660735
                        }, {
                            OpMaskT::<ConstantOp, 0xff000000ff, 17179869266>::VALUE
                        }>(
                            index::V::from_v(left),
                        )) {
                            // Comparing a HeapObject with a Smi always returns false.
                            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0);
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            if rep.base.is_word() {
                let rep_w = WordRepresentation::with_rep(rep);
                // x - y == 0  =>  x == y
                let mut x = index::V::<Word>::new();
                let mut y = index::V::<Word>::new();
                if OperationMatcher::match_word_sub::<_, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut x,
                    &raw mut y,
                    rep_w,
                ) && (*(*this).matcher).match_zero(right)
                {
                    return Self::reduce_compare_equal::<T, U, V, W>(
                        this,
                        index::V::from_v(x),
                        index::V::from_v(y),
                        rep,
                    );
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = index::V::<Word>::new();
                let mut x = index::V::<Word>::new();
                let mut mask_op = index::V::<Word>::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::match_bitwise_and::<_, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher).match_constant_right_shift(
                    index::V::from_v(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher).match_integral_word_constant_usize(
                    index::V::from_v(mask_op),
                    rep_w,
                    &raw mut mask,
                    ptr::null_mut(),
                ) && (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && mask <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                    && k <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                {
                    return Self::reduce_compare_equal::<T, U, V, W>(
                        this,
                        index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                x,
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                                    V,
                                    EmitProjectionReducer<V>,
                                    T,
                                    ConstantOp,
                                    W,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                    mask.wrapping_shl(shift_amount as u32),
                                    rep_w,
                                ),
                                rep_w,
                            ),
                        ),
                        index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                                V,
                                EmitProjectionReducer<V>,
                                T,
                                ConstantOp,
                                W,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                k.wrapping_shl(shift_amount as u32),
                                rep_w,
                            ),
                        ),
                        rep_w.base,
                    );
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = index::V::<Word>::new();
                let mut _1: u16 = 0;
                let mut _2: isize = 0;
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut _1,
                ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                    && Self::count_leading_sign_bits(_2, rep_w) > _1
                    && (*(*(*this).matcher).get(index::V::from_v(left))).saturated_use_count.is(0)
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        index::V::from_v(x),
                        index::V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant_2::<
                                V,
                                EmitProjectionReducer<V>,
                                T,
                                ConstantOp,
                                W,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                unsigned(_2).wrapping_shl(_1 as u32),
                                rep_w,
                            ),
                        ),
                        rep_w.base,
                    );
                }
                // Map 64bit to 32bit equals.
                if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                    let mut left_sign_extended = optional::<bool>::new_bool();
                    let mut right_sign_extended = optional::<bool>::new_bool();
                    if Self::is_word32_converted_to_word64(this, left, &raw mut left_sign_extended)
                        && Self::is_word32_converted_to_word64(this, right, &raw mut right_sign_extended)
                    {
                        if eq_bool(&raw const left_sign_extended, &raw const right_sign_extended) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                index::V::from_v(Self::undo_word32_to_word64_conversion::<T, U>(
                                    this,
                                    index::V::from_v(index::V::<Word64>::cast(left)),
                                )),
                                index::V::from_v(Self::undo_word32_to_word64_conversion::<T, U>(
                                    this,
                                    index::V::from_v(index::V::<Word64>::cast(right)),
                                )),
                                WordRepresentation::word32().base,
                            );
                        }
                    }
                }
            }
        }
        index::V::from_op_index(UniformReducerAdapter::reduce_comparison::<
            _,
            _,
            EmitProjectionReducer<V>,
            T,
            ComparisonOp,
            W,
        >(
            this as *mut UniformReducerAdapter<V>, left, right, ComparisonOpKind::Equal, rep
        ))
    }

    /// Try to match a constant and add it to `offset`. Return `true` if
    /// successful.
    #[inline]
    pub unsafe fn try_adjust_offset(
        this: *mut Self,
        offset: *mut i32,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::is::<{ OPERATION_T_OPCODE as u8 }>(maybe_constant) {
            return false;
        }
        let constant = Operation::cast::<ConstantOp>(maybe_constant);
        if ne((*constant).rep.base, WordRepresentation::word_ptr().base.base) || !ConstantOp::is_integral(constant) {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = ConstantOp::signed_integral(constant);
        let mut new_offset: i32 = 0;
        if element_scale > 31 {
            return false;
        }
        if diff <= (i32::MAX >> element_scale) as isize
            && diff >= (i32::MIN >> element_scale) as isize
            && !signed_add_overflow32(*offset, (unsigned(diff) << element_scale) as i32, &raw mut new_offset)
        {
            *offset = new_offset;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn try_adjust_index<T: Copy, U: Copy>(
        this: *mut Self,
        offset: i32,
        index: *mut OpIndex,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: IntPtrConstant,
    {
        if !Operation::is::<{ OPERATION_T_OPCODE as u8 }>(maybe_constant) {
            return false;
        }
        let constant = Operation::cast::<ConstantOp>(maybe_constant);
        if ne((*constant).rep.base, WordRepresentation::word_ptr().base.base) || !ConstantOp::is_integral(constant) {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = ConstantOp::signed_integral(constant);
        let mut new_index: isize = 0;
        if !signed_add_overflow64(offset as isize, diff.wrapping_shl(element_scale as u32), &raw mut new_index) {
            *index = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as IntPtrConstant>::int_ptr_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), new_index).base;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn try_adjust_element_scale(this: *mut Self, element_scale: *mut u8, maybe_constant: OpIndex) -> bool {
        let mut diff: usize = 0;
        if !(*(*this).matcher).match_integral_word_constant_usize(
            V::from_op_index(maybe_constant),
            WordRepresentation::word_ptr(),
            &raw mut diff,
            ptr::null_mut(),
        ) {
            return false;
        }
        // DCHECK_LT(*element_scale, WordRepresentation::word_ptr().bit_width());
        if diff < (WordRepresentation::word_ptr().base.base.bit_width() as usize).wrapping_sub(*element_scale as usize)
        {
            *element_scale = (*element_scale).wrapping_add(diff as u8);
            return true;
        }
        false
    }

    /// Fold away operations in the computation of `index` while preserving the
    /// value of `(index << element_scale) + offset)` by updating `offset`,
    /// `element_scale` and returning the updated `index`.
    /// Return `OpIndex::invalid()` if the resulting index is zero.
    #[inline]
    pub unsafe fn reduce_memory_index<T: Copy, U: Copy>(
        this: *mut Self,
        mut index: OpIndex,
        offset: *mut i32,
        element_scale: *mut u8,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: IntPtrConstant,
    {
        while index.valid() {
            let index_op = (*(*this).matcher).get(V::from_op_index(index));
            if Self::try_adjust_offset(this, offset, index_op, *element_scale) {
                index = OpIndex::invalid();
                *element_scale = 0;
            } else if Self::try_adjust_index::<T, U>(this, *offset, &raw mut index, index_op, *element_scale) {
                *element_scale = 0;
                *offset = 0;
                // This function cannot optimize the index further since at this point
                // it's just a word_ptr_constant.
                return index;
            } else {
                let shift_op = Operation::try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(index_op);
                if !shift_op.is_null() {
                    if matches!((*shift_op).kind, ShiftOpKind::ShiftLeft)
                        && Self::try_adjust_element_scale(this, element_scale, ShiftOp::right(shift_op).base)
                    {
                        index = ShiftOp::left::<Word>(shift_op).base;
                        continue;
                    }
                } else {
                    let binary_op =
                        Operation::try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(index_op);
                    if !binary_op.is_null() {
                        // TODO(jkummerow): This doesn't trigger for wasm32 memory operations
                        // on 64-bit platforms, because `index_op` is a `change` (from uint32
                        // to uint64) in that case, and that Change's input is the addition
                        // we're looking for.
                        if matches!((*binary_op).kind, WordBinopOpKind::Add)
                            && Self::try_adjust_offset(
                                this,
                                offset,
                                (*(*this).matcher).get(V::from_v(WordBinopOp::right(binary_op))),
                                *element_scale,
                            )
                        {
                            index = WordBinopOp::left(binary_op).base;
                            continue;
                        }
                    }
                }
            }
            break;
        }
        index
    }

    #[inline]
    pub unsafe fn is_float32_converted_to_float64(this: *mut Self, value: V<Any>) -> bool {
        let mut input = V::<index::Float32>::new();
        if OperationMatcher::match_change(
            (*this).matcher,
            value,
            <ValueMatch<index::Float32>>::new(&raw mut input),
            OptionMatch::from_value(ChangeOpKind::FloatConversion),
            OptionMatch::new(),
            OptionMatch::from_value(RegisterRepresentation::float32()),
            OptionMatch::from_value(RegisterRepresentation::float64()),
        ) {
            return true;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher).match_float64_constant(value, &raw mut c) && double_to_float32(c) as f64 == c {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn undo_float32_to_float64_conversion<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *mut Self,
        value: index::V<index::Float64>,
    ) -> index::V<index::Float32>
    where
        T: GeneratingUnreachableOperations + OutputGraph,
        ReduceConstantContinuation<V>: ReduceWith2Args<ConstantOpKind, Float32, OpIndex, W, (), (), (), (), ()>,
        EmitProjectionReducer<V>: WrapInTupleIfNeeded<ConstantOp>,
    {
        let mut input = index::V::<index::Float32>::new();
        if OperationMatcher::match_change(
            (*this).matcher,
            index::V::from_v(value),
            <ValueMatch<index::Float32>>::new(&raw mut input),
            OptionMatch::from_value(ChangeOpKind::FloatConversion),
            OptionMatch::new(),
            OptionMatch::from_value(RegisterRepresentation::float32()),
            OptionMatch::from_value(RegisterRepresentation::float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher).match_float64_constant(index::V::from_v(value), &raw mut c)
            && double_to_float32(c) as f64 == c
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::float32_constant_f32::<
                V,
                EmitProjectionReducer<V>,
                T,
                ConstantOp,
                W,
            >(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), double_to_float32(c));
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn is_bit(this: *mut Self, value: V<Word>) -> bool {
        (*(*this).matcher).is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(V::from_v(value))
    }

    #[inline]
    pub unsafe fn is_int8(this: *mut Self, value: V<Word>) -> bool {
        let op = (*(*this).matcher).try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            return eq_memory_representation((*op).loaded_rep, MemoryRepresentation::int8());
        }
        false
    }

    #[inline]
    pub unsafe fn is_int16(this: *mut Self, value: V<Word>) -> bool {
        let op = (*(*this).matcher).try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            return utils::eq(
                (*op).loaded_rep,
                any_of::<tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>>::new(
                    &MemoryRepresentation::int16(),
                    &MemoryRepresentation::int8(),
                ),
            );
        }
        false
    }

    #[inline]
    pub unsafe fn is_word32_converted_to_word64(
        this: *mut Self,
        value: V<Any>,
        sign_extended: *mut optional<bool>,
    ) -> bool {
        let change_op =
            (*(*this).matcher).try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::from_v(value));
        if !change_op.is_null() {
            if eq((*change_op).from.base, WordRepresentation::word32().base.base)
                && eq((*change_op).to.base, WordRepresentation::word64().base.base)
            {
                if matches!((*change_op).kind, ChangeOpKind::SignExtend) {
                    if !sign_extended.is_null() {
                        *sign_extended = optional::from_value(true);
                    }
                    return true;
                } else if matches!((*change_op).kind, ChangeOpKind::ZeroExtend) {
                    if !sign_extended.is_null() {
                        *sign_extended = optional::from_value(false);
                    }
                    return true;
                }
            }
        }
        let mut c: isize = 0;
        if (*(*this).matcher).match_integral_word64_constant_isize(value, &raw mut c) && c >= i32::MIN as isize {
            if c < 0 {
                if !sign_extended.is_null() {
                    *sign_extended = optional::from_value(true);
                }
                return true;
            } else if c <= i32::MAX as isize {
                // Sign- and zero-extension produce the same result.
                if !sign_extended.is_null() {
                    *sign_extended = optional::<bool>::new_bool();
                }
                return true;
            } else if c <= u32::MAX as isize {
                if !sign_extended.is_null() {
                    *sign_extended = optional::from_value(false);
                }
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn undo_word32_to_word64_conversion<T: Copy, U: Copy>(this: *mut Self, value: V<Word>) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32Constant,
    {
        // DCHECK(is_word32_converted_to_word64(value));
        let op = (*(*this).matcher).try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            return V::cast(ChangeOp::input::<Untagged>(op));
        }
        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Constant>::word32_constant(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            ConstantOp::word32((*(*this).matcher).cast::<ConstantOp>(V::from_v(value))),
        )
    }

    #[inline]
    pub unsafe fn try_remove_word32_to_word64_conversion(this: *mut Self, value: V<Word>) -> V<Word> {
        let op = (*(*this).matcher).try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            if eq((*op).from.base, WordRepresentation::word32().base.base)
                && eq((*op).to.base, WordRepresentation::word64().base.base)
                && utils::eq(
                    (*op).kind,
                    any_of::<tuple_2_2<*const ChangeOpKind, *const ChangeOpKind>>::new(
                        &ChangeOpKind::ZeroExtend,
                        &ChangeOpKind::SignExtend,
                    ),
                )
            {
                return V::from_v(V::<Word32>::cast(ChangeOp::input::<Untagged>(op)));
            }
        }
        value
    }

    /// Reduce the given value under the assumption that only the bits set in
    /// `truncation_mask` will be observed.
    #[inline]
    pub unsafe fn reduce_with_truncation<T: Copy, U: Copy>(
        this: *mut Self,
        value: V<Word>,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Word32ConstantI32 + ReduceIfReachableShift<Word, V<Word>> + Word32Constant,
    {
        // Remove bitwise-and with a mask whose zero-bits are not observed.
        let mut input = V::<Word>::new();
        let mut mask = V::<Word>::new();
        let mut mask_value: usize = 0;
        if OperationMatcher::match_bitwise_and::<_, ValueMatchWord>(
            (*this).matcher,
            V::from_v(value),
            &raw mut input,
            &raw mut mask,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::from_v(mask),
            rep,
            &raw mut mask_value,
            ptr::null_mut(),
        ) {
            if (mask_value & truncation_mask) == truncation_mask {
                return Self::reduce_with_truncation::<T, U>(this, input, truncation_mask, rep);
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V::<Word>::new();
        let mut right_shift_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
        let mut left_shift_input = V::<Word>::new();
        if (*(*this).matcher).match_constant_shift(
            V::from_v(value),
            &raw mut left_shift,
            &raw mut right_shift_kind,
            &raw mut value_rep,
            &raw mut right_shift_amount,
        ) && ShiftOp::is_right_shift(right_shift_kind)
            && (*(*this).matcher).match_constant_shift_shift_op_kind(
                V::from_v(left_shift),
                &raw mut left_shift_input,
                ShiftOpKind::ShiftLeft,
                value_rep,
                &raw mut left_shift_amount,
            )
            && (value_rep.max_unsigned_value().wrapping_shr(right_shift_amount as u32) & truncation_mask)
                == truncation_mask
        {
            if left_shift_amount == right_shift_amount {
                return left_shift_input;
            } else if left_shift_amount < right_shift_amount {
                let shift_amount = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), right_shift_amount.wrapping_sub(left_shift_amount));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    left_shift_input,
                    ConstOrV::<Word32, u32>::from_v(shift_amount),
                    right_shift_kind,
                    value_rep,
                );
            } else if left_shift_amount > right_shift_amount {
                let shift_amount = <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32ConstantI32>::word32_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), left_shift_amount.wrapping_sub(right_shift_amount));
                return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    left_shift_input,
                    ConstOrV::<Word32, u32>::from_v(shift_amount),
                    ShiftOpKind::ShiftLeft,
                    value_rep,
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn reduce_signed_div<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        left: index::V<Word>,
        right: isize,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, index::V<Word>>
            + WordConstant<V, W, X, Y, Z>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ChangeUint32ToUint64
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant,
    {
        // left / -1 => 0 - left
        if right == -1 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_sub(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<V, W, X, Y, Z>>::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0, rep), left, rep);
        }
        // left / 0 => 0
        if right == 0 {
            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<
                V,
                W,
                X,
                Y,
                Z,
            >>::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / min_signed_value  =>  left == min_signed_value
        if right == rep.min_signed_value() {
            let equal_op = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                index::V::from_v(left),
                index::V::from_v(
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<
                        V,
                        W,
                        X,
                        Y,
                        Z,
                    >>::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), right as usize, rep
                    ),
                ),
                rep.base,
            );
            if eq(rep.base.base, WordRepresentation::word64().base.base) {
                return index::V::from_v(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as ChangeUint32ToUint64>::change_uint32_to_uint64(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(equal_op)));
            } else {
                return index::V::from_v(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            // DCHECK_NE(right, rep.min_signed_value());
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_sub(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<V, W, X, Y, Z>>::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0, rep), Self::reduce_signed_div::<T, U, V, W, X, Y, Z>(this, left, abs_isize(right) as isize, rep), rep);
        }
        let mut quotient = left;
        if is_power_of_two_isize(right) {
            let shift = which_power_of_two_isize(right) as u32;
            // DCHECK_GT(shift, 0);
            if shift > 1 {
                quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_arithmetic(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                    quotient,
                    ConstOrV::new((rep.base.base.bit_width() as u32).wrapping_sub(1)),
                    rep,
                );
            }
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                quotient,
                ConstOrV::new((rep.base.base.bit_width() as u32).wrapping_sub(shift)),
                rep,
            );
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_add(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                quotient,
                left,
                rep,
            );
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_arithmetic(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                quotient,
                ConstOrV::new(shift),
                rep,
            );
            return quotient;
        }
        // DCHECK_GT(right, 0);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul = ReduceSignedDivClosure::<Next> { this_: this, left };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            ReduceSignedDivClosure::<Next>::call::<T, U, V, W, X, Y, Z>(
                &raw const lower_to_mul,
                right as i32,
                WordRepresentation::word32(),
            )
        } else {
            ReduceSignedDivClosure::<Next>::call_isize::<T, U, V, W, X, Y, Z>(
                &raw const lower_to_mul,
                right,
                WordRepresentation::word64(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_unsigned_div<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *mut Self,
        mut left: index::V<Word>,
        mut right: usize,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: WordConstant<V, W, X, Y, Z>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant
            + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        // left / 0 => 0
        if right == 0 {
            return <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<
                V,
                W,
                X,
                Y,
                Z,
            >>::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if is_power_of_two_usize(right) {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                left,
                ConstOrV::new(which_power_of_two(right) as u32),
                rep,
            );
        }
        // DCHECK_GT(right, 0);
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = count_trailing_zeros(right);
        left = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
            left,
            ConstOrV::new(shift),
            rep,
        );
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul = ReduceUnsignedDivClosure::<Next> { this_: this, left, shift };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            ReduceUnsignedDivClosure::<Next>::call::<T, U, V, W, X, Y, Z>(
                &raw const lower_to_mul,
                right as u32,
                WordRepresentation::word32(),
            )
        } else {
            ReduceUnsignedDivClosure::<Next>::call_usize::<T, U, V, W, X, Y, Z>(
                &raw const lower_to_mul,
                right,
                WordRepresentation::word64(),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_branch_condition<T: Copy, U: Copy>(
        this: *mut Self,
        mut condition: V<Word32>,
        negated: *mut bool,
    ) -> optional<V<Word32>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
    {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V::<Word32>::new();
            let mut right = V::<Word32>::new();
            if (*(*this).matcher).match_equal(V::from_v(condition), &raw mut left, &raw mut right)
                && (*(*this).matcher).match_zero(V::from_v(right))
            {
                reduced = true;
                condition = left;
                *negated = !*negated;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V::<Word32>::new();
            let mut right = V::<Word32>::new();
            if OperationMatcher::match_word_sub::<_, ValueMatch<Word32, u32>>(
                (*this).matcher,
                V::from_v(condition),
                &raw mut left,
                &raw mut right,
                WordRepresentation::word32(),
            ) {
                reduced = true;
                condition =
                    <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32Equal>::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        ConstOrV::<Word32, u32>::from_v(left),
                        ConstOrV::<Word32, u32>::from_v(right),
                    );
                *negated = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V::<Word32>::new();
            let mut right = V::<Word32>::new();
            if (*(*this).matcher).match_equal(V::from_v(condition), &raw mut left, &raw mut right) {
                let mut x = V::<Word32>::new();
                let mut mask = V::<Word32>::new();
                let mut _1: u32 = 0;
                let mut _2: u32 = 0;
                if OperationMatcher::match_bitwise_and::<_, ValueMatch<Word32, u32>>(
                    (*this).matcher,
                    V::from_v(left),
                    &raw mut x,
                    &raw mut mask,
                    WordRepresentation::word32(),
                ) && (*(*this).matcher).match_integral_word32_constant(V::from_v(mask), &raw mut _1)
                    && (*(*this).matcher).match_integral_word32_constant(V::from_v(right), &raw mut _2)
                    && _1 == _2
                    && is_power_of_two_u32(_1)
                {
                    reduced = true;
                    condition = left;
                    continue;
                }
            }
            // (x >> k1) & k2   =>   x & (k2 << k1)
            let mut shift = V::<Word32>::new();
            let mut _2_index = V::<Word32>::new();
            let mut x = V::<Word32>::new();
            let mut _1_int: i32 = 0;
            let mut _1: u32 = 0;
            let mut _2: u32 = 0;
            if OperationMatcher::match_bitwise_and::<_, ValueMatch<Word32, u32>>(
                (*this).matcher,
                V::from_v(condition),
                &raw mut shift,
                &raw mut _2_index,
                WordRepresentation::word32(),
            ) && (*(*this).matcher).match_constant_right_shift(
                V::from_v(shift),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut _1_int,
            ) && (*(*this).matcher).match_integral_word32_constant(V::from_v(_2_index), &raw mut _2)
            {
                _1 = _1_int as u32;
                if _1 <= count_leading_zeros_u32(_2) && (_2 as usize).wrapping_shl(_1) <= u32::MAX as usize {
                    return optional::from_value(<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as Word32BitwiseAnd>::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), ConstOrV::<Word32, u32>::from_v(x), ConstOrV::<Word32, u32>::new(_2.wrapping_shl(_1))));
                }
            }
            // Select(x, true, false) => x
            let select =
                (*(*this).matcher).try_cast::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(V::from_v(condition));
            if !select.is_null() {
                let mut left_val = Self::match_bool_constant(this, SelectOp::vtrue(select));
                let mut right_val = Self::match_bool_constant(this, SelectOp::vfalse(select));
                if left_val.to_bool() && right_val.to_bool() {
                    if *optional::deref_mut(&raw mut left_val) == *optional::deref_mut(&raw mut right_val) {
                        // Select(x, v, v) => v
                        return optional::from_value(<AssemblerOpInterface<
                            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
                        > as Word32ConstantI32>::word32_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            *optional::deref_mut(&raw mut left_val) as i32,
                        ));
                    }
                    if *optional::deref_mut(&raw mut left_val) == false {
                        // Select(x, false, true) => !x
                        *negated = !*negated;
                    }
                    condition = SelectOp::cond(select);
                    reduced = true;
                    continue;
                }
            }
            break;
        }
        if reduced { optional::from_value_ref(condition) } else { optional::<V<Word32>>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn match_bool_constant(this: *mut Self, condition: V<Any>) -> optional<bool> {
        let mut value: u32 = 0;
        if (*(*this).matcher).match_integral_word32_constant(condition, &raw mut value) {
            return optional::from_value(value != 0);
        }
        optional::<bool>::from_nullopt_t_bool(NULLOPT)
    }

    /// Returns true if loading the map of an object with map {map} can be constant
    /// folded and done at compile time or not. For instance, doing this for
    /// strings is not safe, since the map of a string could change during a GC,
    /// but doing this for a HeapNumber is always safe.
    #[inline]
    pub unsafe fn map_load_can_be_constant_folded(this: *mut Self, map: OptionalMapRef) -> bool {
        if !map.has_value() {
            return false;
        }
        if MapRef::is_js_object_map(ArrowOperatorHelper::arrow(&mut map.arrow()))
            && MapRef::is_stable(ArrowOperatorHelper::arrow(&mut map.arrow()))
        {
            CompilationDependencies::depend_on_stable_map(JSHeapBroker::dependencies((*this).broker), map.deref());
            // For JS objects, this is only safe is the map is stable.
            return true;
        }
        if eq_4(
            MapRef::instance_type(ArrowOperatorHelper::arrow(&mut map.arrow())),
            any_of::<tuple<*const InstanceType, *const InstanceType, *const InstanceType>>::new(
                &instance_types::BIG_INT_BASE_TYPE,
                &instance_types::HEAP_NUMBER_TYPE,
                &instance_types::ODDBALL_TYPE,
            ),
        ) {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn is_negative_power_of_two(x: isize) -> bool {
        if x >= 0 {
            return false;
        }
        if x == isize::MIN {
            return true;
        }
        let x_abs = x.wrapping_neg(); // This can't overflow after the check above.
        // DCHECK_GE(x_abs, 1);  // The subtraction below can't underflow.
        (x_abs & x_abs.wrapping_sub(1)) == 0
    }

    #[inline]
    pub unsafe fn count_leading_sign_bits(c: isize, rep: WordRepresentation) -> u16 {
        count_leading_sign_bits(c).wrapping_sub((64 - rep.base.base.bit_width() as i32) as u32) as u16
    }
}

pub type MachineOptimizationReducerGraphEmitter = MachineOptimizationReducer<
    VariableReducer<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>
    Construct<T, U, V, W, X, Y, Z, (), (), ()> for MachineOptimizationReducer<Next>
where
    Next: Construct<W, X, (), Y, (), (), Z, (), (), ()>,
    T: Data,
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { MachineOptimizationReducer::<Next>::construct::<T, U, V, W, X, Y, Z>(this) }
}

impl<Next: Copy> Destroy for MachineOptimizationReducer<Next>
where
    Next: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { MachineOptimizationReducer::<Next>::destroy(this) }
}

impl
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float32_constant_f32::<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float32_constant_f32::<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float32_constant_f32::<
                        ValueNumberingReducer<
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_add::<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_negate::<
                        MachineOptimizationReducer<
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                    >,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_negate::<
                        MachineOptimizationReducer<
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                    >,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_mul::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), recip as f64, rep)), rep);
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_mul::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), recip, rep)), rep);
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_mul::<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result =
                        VariableReducer::<LoopStackCheckElisionReducerReducerBase>::new_loop_invariant_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >(this)),
                            rep.base.base,
                        );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateLoopStackCheckElisionReducerLateLoadEliminationReducer);
                        if AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), lhs.base, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<LoopStackCheckElisionReducerReducerBase>::set_variable::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), result, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), &raw mut state) {
                            VariableReducer::<LoopStackCheckElisionReducerReducerBase>::set_variable::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), result, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_sqrt::<MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>>, (), (), (), (), (), (), (), _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_add::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(this)), &raw mut state);
                    }
                    return V::from_op_index(VariableReducer::<LoopStackCheckElisionReducerReducerBase>::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_round_up::<
                    MachineOptimizationReducer<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                                >,
                            >,
                        >,
                    >,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer::float_negate::<
                MachineOptimizationReducer<
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer,
                            >,
                        >,
                    >,
                >,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_add::<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_negate::<
                        MachineOptimizationReducer<
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                    >,
                                >,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_negate::<
                        MachineOptimizationReducer<
                            BranchEliminationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                    >,
                                >,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_mul::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), recip as f64, rep)), rep);
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_mul::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), recip, rep)), rep);
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>,
                            >,
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            ConstantOp,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>,
                            >,
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            ConstantOp,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_mul::<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducerBranchEliminationReducer::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        rep.base.base,
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateMachineOptimizationReducerBranchEliminationReducer);
                        if AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), lhs.base, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducerBranchEliminationReducer::set_variable::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), &raw mut state) {
                            VariableReducerBranchEliminationReducer::set_variable::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_sqrt::<MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>>, (), (), ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_add::<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>, AssemblerMachineOptimizationReducerBranchEliminationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(this)), &raw mut state);
                    }
                    return V::from_op_index(VariableReducerBranchEliminationReducer::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerBranchEliminationReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_round_up::<
                    MachineOptimizationReducer<
                        BranchEliminationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                                >,
                            >,
                        >,
                    >,
                    (),
                    (),
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                    >,
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerBranchEliminationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer::float_negate::<
                MachineOptimizationReducer<
                    BranchEliminationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer,
                            >,
                        >,
                    >,
                >,
                (),
                (),
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
                >,
                AssemblerMachineOptimizationReducerBranchEliminationReducer,
                ConstantOp,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerBranchEliminationReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            AssemblerMachineOptimizationReducerBranchEliminationReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                FloatBinopOp,
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float32_constant_f32::<
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float32_constant_f32::<
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float32_constant_f32::<
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        ConstantOp,
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_add::<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                        (),
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                        >,
                        (),
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_mul::<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_constant::<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        recip as f64,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_mul::<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_constant::<
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        recip,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_constant::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_constant::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            (),
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_mul::<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        rep.base.base,
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerMachineOptimizationReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), lhs.base, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>>::set_variable::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_constant::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), &raw mut state) {
                            VariableReducer::<WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>>::set_variable::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_sqrt::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>, (), (), _, _, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_add::<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_constant::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            >(this)),
                            &raw mut state,
                        );
                    }
                    return V::from_op_index(VariableReducer::<
                        WasmLoweringReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_round_up::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                    >,
                    (),
                    (),
                    _,
                    _,
                    _,
                    _,
                    _,
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::float_negate::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                >,
                (),
                (),
                _,
                _,
                _,
                _,
                _,
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            AssemblerWasmLoweringReducerMachineOptimizationReducer,
            FloatBinopOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_comparison_assembler(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_comparison::<
                _,
                _,
                EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                ComparisonOp,
                (),
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                left,
                right,
                kind,
                rep,
            ));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return Self::reduce_compare_equal::<
                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                List1ReducerBase,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                (),
            >(this, left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, V::cast(left)));
            right = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, V::cast(right)));
        }
        if left.base.eq(right.base)
            && !utils::eq(
                rep,
                any_of::<tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>>::new(
                    &RegisterRepresentation::float32(),
                    &RegisterRepresentation::float64(),
                ),
            )
            && eq_3(
                kind,
                AnyOfComparisonOpKind::new(
                    &ComparisonOpKind::UnsignedLessThanOrEqual,
                    &ComparisonOpKind::SignedLessThanOrEqual,
                    &ComparisonOpKind::UnsignedLessThan,
                    &ComparisonOpKind::SignedLessThan,
                ),
            )
        {
            match kind {
                ComparisonOpKind::Equal => {
                    unreachable!();
                }
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), 1),
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), 0),
            }
        }
        // constant folding
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq(
                        kind,
                        any_of::<tuple_2_2<*const ComparisonOpKind, *const ComparisonOpKind>>::new(
                            &ComparisonOpKind::SignedLessThan,
                            &ComparisonOpKind::SignedLessThanOrEqual,
                        ),
                    ) {
                        let mut _1: isize = 0;
                        let mut _2: isize = 0;
                        if (*(*this).matcher).match_integral_word_constant(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                        ) && (*(*this).matcher).match_integral_word_constant(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                        ) {
                            match kind {
                                ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                                ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
                                ComparisonOpKind::Equal | ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    unreachable!();
                                }
                            }
                        }
                    } else {
                        let mut _1: usize = 0;
                        let mut _2: usize = 0;
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            ptr::null_mut(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            ptr::null_mut(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                                ComparisonOpKind::UnsignedLessThanOrEqual => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
                                ComparisonOpKind::Equal | ComparisonOpKind::SignedLessThan | ComparisonOpKind::SignedLessThanOrEqual => {
                                    unreachable!();
                                }
                            }
                        }
                    }
                }
                RegisterRepresentationEnum::Float32 => {
                    let mut _1 = 0.0f32;
                    let mut _2 = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                            ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
                            ComparisonOpKind::Equal | ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                unreachable!();
                            }
                        }
                    }
                }
                RegisterRepresentationEnum::Float64 => {
                    let mut _1 = 0.0f64;
                    let mut _2 = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                            ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
                            ComparisonOpKind::Equal | ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                unreachable!();
                            }
                        }
                    }
                }
                _ => {
                    unreachable!();
                }
            }
        }
        if eq(rep.base, RegisterRepresentation::float64().base)
            && Self::is_float32_converted_to_float64(this, left)
            && Self::is_float32_converted_to_float64(this, right)
        {
            return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::comparison(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                >(this)),
                Self::undo_float32_to_float64_conversion::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    List1ReducerBase,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                >(this, V::cast(left))
                .base,
                Self::undo_float32_to_float64_conversion::<
                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    List1ReducerBase,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                    (),
                >(this, V::cast(right))
                .base,
                kind,
                RegisterRepresentation::float32(),
            );
        }
        if rep.base.is_word() {
            let rep_w = WordRepresentation::with_rep(rep);
            if matches!(kind, ComparisonOpKind::UnsignedLessThanOrEqual) {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(left, rep_w, &raw mut k, ptr::null_mut())
                    && k == 0
                {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), 1);
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && k == rep.base.max_unsigned_value()
                {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), 1);
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && k == 0
                {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        left,
                        V::from_v(
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_constant_2::<
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                                >,
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                ConstantOp,
                                (),
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                >(this)),
                                0,
                                rep_w,
                            ),
                        ),
                        rep_w.base,
                    );
                }
            }
            if matches!(kind, ComparisonOpKind::UnsignedLessThan) {
                // x < 0  =>  false
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && k == 0
                {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), 0);
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(left, rep_w, &raw mut k, ptr::null_mut())
                    && k == rep.base.max_unsigned_value()
                {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word32_constant_i32_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(this)), 0);
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                right,
                &raw mut y,
                rep_w,
                &raw mut _2,
            ) && _1 == _2
            {
                return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::comparison(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerMachineOptimizationReducer,
                    >(this)),
                    x.base,
                    y.base,
                    kind,
                    rep_w.base,
                );
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(V::from_v(left))).saturated_use_count.is(0) {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        x.base,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_constant_2::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            ConstantOp,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            >(this)),
                            unsigned(_2).wrapping_shl(_1 as u32),
                            rep_w,
                        )
                        .base,
                        kind,
                        rep_w.base,
                    );
                }
            }
            // k2 </<= (x >> k1)  =>  (k2 << k1) </<= x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                right,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(left, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(V::from_v(right))).saturated_use_count.is(0) {
                    return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                        >(this)),
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::word_constant_2::<
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
                            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
                            AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            ConstantOp,
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            >(this)),
                            unsigned(_2).wrapping_shl(_1 as u32),
                            rep_w,
                        )
                        .base,
                        x.base,
                        kind,
                        rep_w.base,
                    );
                }
            }
            // Map 64bit to 32bit comparisons.
            if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                let mut left_sign_extended = optional::<bool>::new_bool();
                let mut right_sign_extended = optional::<bool>::new_bool();
                if Self::is_word32_converted_to_word64(this, left, &raw mut left_sign_extended)
                    && Self::is_word32_converted_to_word64(this, right, &raw mut right_sign_extended)
                {
                    if ne_value_bool(&raw const left_sign_extended, &true)
                        && ne_value_bool(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let set_signed = |kind: ComparisonOpKind, is_signed: bool| match kind {
                            ComparisonOpKind::SignedLessThan | ComparisonOpKind::UnsignedLessThan => {
                                if is_signed {
                                    ComparisonOpKind::SignedLessThan
                                } else {
                                    ComparisonOpKind::UnsignedLessThan
                                }
                            }
                            ComparisonOpKind::SignedLessThanOrEqual | ComparisonOpKind::UnsignedLessThanOrEqual => {
                                if is_signed {
                                    ComparisonOpKind::SignedLessThanOrEqual
                                } else {
                                    ComparisonOpKind::UnsignedLessThanOrEqual
                                }
                            }
                            ComparisonOpKind::Equal => unreachable!(),
                        };
                        return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            >(this)),
                            Self::undo_word32_to_word64_conversion::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                List1ReducerBase,
                            >(this, V::from_v(V::<Word64>::cast(left)))
                            .base,
                            Self::undo_word32_to_word64_conversion::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                List1ReducerBase,
                            >(this, V::from_v(V::<Word64>::cast(right)))
                            .base,
                            set_signed(kind, false),
                            WordRepresentation::word32().base,
                        );
                    } else if ne_value_bool(&raw const left_sign_extended, &false)
                        && ne_value_bool(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                            >(this)),
                            Self::undo_word32_to_word64_conversion::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                List1ReducerBase,
                            >(this, V::from_v(V::<Word64>::cast(left)))
                            .base,
                            Self::undo_word32_to_word64_conversion::<
                                AssemblerWasmLoweringReducerMachineOptimizationReducer,
                                List1ReducerBase,
                            >(this, V::from_v(V::<Word64>::cast(right)))
                            .base,
                            kind,
                            WordRepresentation::word32().base,
                        );
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::reduce_comparison::<
            _,
            _,
            EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            AssemblerWasmLoweringReducerMachineOptimizationReducer,
            ComparisonOp,
            (),
        >(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>,
            left,
            right,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                AssemblerIfElseCascadeToSwitchReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float32_constant_f32::<
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    AssemblerIfElseCascadeToSwitchReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float32_constant_f32::<
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    AssemblerIfElseCascadeToSwitchReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    f32::NAN,
                ));
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float64_constant_f64::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float64_constant_f64::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    f64::NAN,
                ));
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float32_constant_f32::<
                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    AssemblerIfElseCascadeToSwitchReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    f32::NAN,
                ));
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float64_constant_f64::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    f64::NAN,
                ));
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_add::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                lhs,
                                V::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_constant::<
                                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    recip as f64,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                lhs,
                                V::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_constant::<
                                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    recip,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                        GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        f64::NAN,
                        rep,
                    ));
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                        GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        1.0,
                        rep,
                    ));
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_mul::<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<IfElseCascadeToSwitchReducer>::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateIfElseCascadeToSwitchReducer);
                        if AssemblerOpInterfaceIfElseCascadeToSwitchReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            ConditionWithHint::new_op_index(
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    lhs.base,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_constant_by_pointer(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerIfElseCascadeToSwitchReducer,
                                        >(
                                            this
                                        )),
                                        -f64::INFINITY,
                                        rep,
                                    ),
                                    rep.base,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) {
                            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<
                                AssemblerIfElseCascadeToSwitchReducer,
                            >(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                result,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_constant::<
                                    ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                    GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    f64::INFINITY,
                                    rep,
                                ),
                            );
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                &raw mut state,
                            );
                        }
                        if AssemblerOpInterfaceIfElseCascadeToSwitchReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            &raw mut state,
                        ) {
                            VariableReducer::<IfElseCascadeToSwitchReducer>::set_variable::<
                                AssemblerIfElseCascadeToSwitchReducer,
                            >(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                result,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_sqrt::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                        >,
                                    >,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                    _,
                                    _,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerIfElseCascadeToSwitchReducer,
                                    >(this)),
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_add::<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                        >,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerIfElseCascadeToSwitchReducer,
                                        >(
                                            this
                                        )),
                                        lhs,
                                        V::from_op_index(
                                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_constant::<
                                                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
                                                GraphEmitter<
                                                    StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>,
                                                >,
                                                (),
                                                (),
                                                (),
                                                (),
                                                (),
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                                    AssemblerIfElseCascadeToSwitchReducer,
                                                >(
                                                    this
                                                )),
                                                0.0,
                                                rep,
                                            ),
                                        ),
                                        rep,
                                    ),
                                    rep,
                                )
                                .base,
                            );
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this),
                                ),
                                &raw mut state,
                            );
                        }
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(
                                this,
                            )),
                            &raw mut state,
                        );
                    }
                    return V::from_op_index(VariableReducer::<IfElseCascadeToSwitchReducer>::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_round_up::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                    >,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceIfElseCascadeToSwitchReducer::float_negate::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
                >,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerIfElseCascadeToSwitchReducer>(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            AssemblerIfElseCascadeToSwitchReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerIfElseCascadeToSwitchReducer, List1_2>>,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                >,
                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_add::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>,
                                        >,
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                        >,
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                            >,
                                        >,
                                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                                        ConstantOp,
                                        GraphEmitter<
                                            StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>,
                                        >,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                                        >(
                                            this
                                        )),
                                        recip as f64,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>,
                                        >,
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                        >,
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                            >,
                                        >,
                                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                                        ConstantOp,
                                        GraphEmitter<
                                            StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>,
                                        >,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                                        >(
                                            this
                                        )),
                                        recip,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                >,
                            >,
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                            ConstantOp,
                            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer,
                                >,
                            >,
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                            ConstantOp,
                            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_mul::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result =
                        VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer::new_loop_invariant_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                            >(this)),
                            rep.base.base,
                        );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateLateEscapeAnalysisReducerValueNumberingReducer);
                        if AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), lhs.base, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), &raw mut state) {
                            VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer::set_variable::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_sqrt::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>>, (), (), ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_add::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>, AssemblerLateEscapeAnalysisReducerValueNumberingReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                            >(this)),
                            &raw mut state,
                        );
                    }
                    return V::from_op_index(
                        VariableReducerMachineOptimizationReducerLateEscapeAnalysisReducer::get_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                            >(this)),
                            result,
                        ),
                    );
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_round_up::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                        >,
                    >,
                    (),
                    (),
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer::float_negate::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                    >,
                >,
                (),
                (),
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
                >,
                AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                ConstantOp,
                GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerValueNumberingReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
                AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_add::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_mul::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), recip as f64, rep)), rep);
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_mul::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), recip, rep)), rep);
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>,
                            >,
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                            ConstantOp,
                            GraphEmitter<
                                StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>,
                            >,
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                            ConstantOp,
                            GraphEmitter<
                                StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_mul::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<
                        LateLoadEliminationReducerMachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateLateLoadEliminationReducer);
                        if AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), lhs.base, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>::set_variable::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), &raw mut state) {
                            VariableReducer::<LateLoadEliminationReducerMachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>>::set_variable::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_sqrt::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>, (), (), ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_add::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>, AssemblerLateLoadEliminationReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(this)), &raw mut state);
                    }
                    return V::from_op_index(VariableReducer::<
                        LateLoadEliminationReducerMachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_round_up::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >,
                    (),
                    (),
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                    >,
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer::float_negate::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                    >,
                >,
                (),
                (),
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
                >,
                AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                ConstantOp,
                GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            AssemblerLateLoadEliminationReducerMachineOptimizationReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                >,
                AssemblerLoopPeelingReducerMachineOptimizationReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_add::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            >,
                        >,
                        (),
                        (),
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLoopPeelingReducerMachineOptimizationReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>,
                                        >,
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                        >,
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                            >,
                                        >,
                                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                                        ConstantOp,
                                        GraphEmitter<
                                            StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>,
                                        >,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        recip as f64,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerLoopPeelingReducerMachineOptimizationReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>,
                                        >,
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                        >,
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<
                                                AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer,
                                            >,
                                        >,
                                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                                        ConstantOp,
                                        GraphEmitter<
                                            StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>,
                                        >,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        recip,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            >,
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                            ConstantOp,
                            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopPeelingReducerMachineOptimizationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                            >,
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                            ConstantOp,
                            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopPeelingReducerMachineOptimizationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_mul::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<LoopPeelingReducerStackBottom>::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateLoopPeelingReducer);
                        if AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), lhs.base, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<LoopPeelingReducerStackBottom>::set_variable::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), &raw mut state) {
                            VariableReducer::<LoopPeelingReducerStackBottom>::set_variable::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_sqrt::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>>, (), (), ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_add::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>, AssemblerLoopPeelingReducerMachineOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopPeelingReducerMachineOptimizationReducer,
                            >(this)),
                            &raw mut state,
                        );
                    }
                    return V::from_op_index(VariableReducer::<LoopPeelingReducerStackBottom>::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopPeelingReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_round_up::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                        >,
                    >,
                    (),
                    (),
                    ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                    >,
                    AssemblerLoopPeelingReducerMachineOptimizationReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopPeelingReducerMachineOptimizationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer::float_negate::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                    >,
                >,
                (),
                (),
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
                >,
                AssemblerLoopPeelingReducerMachineOptimizationReducer,
                ConstantOp,
                GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(
                    Self::asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(this),
                ),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            AssemblerLoopPeelingReducerMachineOptimizationReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                >,
                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                FloatBinopOp,
                GraphEmitter<
                    StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
                >,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                        AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                                List1ValueNumberingReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                        AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                                List1ValueNumberingReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                        AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                                List1ValueNumberingReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_add::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_mul::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), recip as f64, rep)), rep);
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_mul::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), recip, rep)), rep);
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                                    List1ValueNumberingReducer,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                                    List1ValueNumberingReducer,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_mul::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::new_loop_invariant_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), rep.base.base);
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateLoopStackCheckElisionReducerLoopUnrollingReducer);
                        if AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), lhs.base, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::set_variable::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), result, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), &raw mut state) {
                            VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::set_variable::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), result, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_sqrt::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>>, (), (), (), (), (), (), (), _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_add::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>, GraphEmitter<StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(this)), &raw mut state);
                    }
                    return V::from_op_index(
                        VariableReducer::<LoopStackCheckElisionReducer<LoopUnrollingReducer>>::get_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                            >(this)),
                            result,
                        ),
                    );
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_round_up::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                        >,
                    >,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer::float_negate::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
                    >,
                >,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer,
            FloatBinopOp,
            GraphEmitter<
                StackBottom<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>,
            >,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
                AssemblerMachineOptimizationReducerValueNumberingReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                        AssemblerMachineOptimizationReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                        AssemblerMachineOptimizationReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                        AssemblerMachineOptimizationReducerValueNumberingReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_add::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_negate::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        (),
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerMachineOptimizationReducerValueNumberingReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerMachineOptimizationReducerValueNumberingReducer,
                                                List1ReducerBase,
                                            >,
                                        >,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                                        >(
                                            this
                                        )),
                                        recip as f64,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerMachineOptimizationReducerValueNumberingReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerMachineOptimizationReducerValueNumberingReducer,
                                                List1ReducerBase,
                                            >,
                                        >,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                                        >(
                                            this
                                        )),
                                        recip,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerValueNumberingReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerValueNumberingReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_mul::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                    >::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        rep.base.base,
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateMachineOptimizationReducerValueNumberingReducer);
                        if AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), lhs.base, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>>::set_variable::<AssemblerMachineOptimizationReducerValueNumberingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), &raw mut state) {
                            VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>>::set_variable::<AssemblerMachineOptimizationReducerValueNumberingReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_sqrt::<MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>, (), (), (), (), (), (), (), _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_add::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerValueNumberingReducer,
                            >(this)),
                            &raw mut state,
                        );
                    }
                    return V::from_op_index(VariableReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer,
                                >,
                            >,
                        >,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerValueNumberingReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_round_up::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                        >,
                    >,
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    (),
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerValueNumberingReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer::float_negate::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
                    >,
                >,
                (),
                (),
                (),
                (),
                (),
                (),
                (),
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerValueNumberingReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            AssemblerMachineOptimizationReducerValueNumberingReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                FloatBinopOp,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                List1MachineLoweringReducer,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_add::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_negate::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        (),
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_negate::<
                        MachineLoweringReducer<
                            FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                        >,
                        (),
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                List1MachineLoweringReducer,
                                            >,
                                        >,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >(
                                            this
                                        )),
                                        recip as f64,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_mul::<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                >(this)),
                                lhs,
                                V::from_op_index(
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_constant::<
                                        ValueNumberingReducer<
                                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >,
                                        GraphEmitter<
                                            StackBottom<
                                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                                List1MachineLoweringReducer,
                                            >,
                                        >,
                                        (),
                                        (),
                                        (),
                                        (),
                                        (),
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                        >(
                                            this
                                        )),
                                        recip,
                                        rep,
                                    ),
                                ),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_constant::<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                                    List1MachineLoweringReducer,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_mul::<
                        EmitProjectionReducer<
                            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::new_loop_invariant_variable(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), rep.base.base);
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateWasmLoweringReducerStringEscapeAnalysisReducer);
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), lhs.base, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), result, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), &raw mut state) {
                            VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::set_variable::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), result, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_sqrt::<MachineLoweringReducer<FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>>, (), (), _, _, _, _, _, _, _>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_add::<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>, GraphEmitter<StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(this)),
                            &raw mut state,
                        );
                    }
                    return V::from_op_index(
                        VariableReducer::<WasmLoweringReducer<StringEscapeAnalysisReducer>>::get_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            >(this)),
                            result,
                        ),
                    );
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_round_up::<
                    MachineLoweringReducer<
                        FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                    >,
                    (),
                    (),
                    _,
                    _,
                    _,
                    _,
                    _,
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::float_negate::<
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >,
                (),
                (),
                _,
                _,
                _,
                _,
                _,
                _,
                _,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            FloatBinopOp,
            GraphEmitter<
                StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
            >,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_assembler(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_deoptimize_if::<
                _,
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                DeoptimizeIfOp,
                DeoptimizeIfOp,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                (),
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::match_bool_constant(this, V::from_v(condition));
        if decision.to_bool() {
            if *optional::deref_mut(&raw mut decision) != negated {
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer::deoptimize::<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                    >,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    DeoptimizeOp,
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                    >(this)),
                    frame_state,
                    parameters,
                );
            }
            // `deoptimize_if` doesn't produce a value.
            return V::invalid();
        }
        let mut new_condition = Self::reduce_branch_condition::<
            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
            List1MachineLoweringReducer,
        >(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            MachineLoweringReducer::<
                FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
            >::reduce_deoptimize_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                >(this)),
                *optional::value_mut(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V::<None_>::from_op_index(UniformReducerAdapter::reduce_deoptimize_if::<
                _,
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                DeoptimizeIfOp,
                DeoptimizeIfOp,
                AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                GraphEmitter<
                    StackBottom<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>,
                >,
                (),
                ReducerBase<
                    GraphEmitter<
                        StackBottom<
                            AssemblerWasmLoweringReducerStringEscapeAnalysisReducer,
                            List1MachineLoweringReducer,
                        >,
                    >,
                >,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
                >,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }
}

impl
    MachineOptimizationReducer<
        MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                FloatBinopOp,
                GraphEmitter<
                    StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                >,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<
                            StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float64_constant_f64::<
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_add::<
                        MemoryOptimizationReducer<
                            BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                            >,
                        >,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        List1GraphVisitor,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        List1GraphVisitor,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                            >,
                        >,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        List1GraphVisitor,
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        List1GraphVisitor,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_mul::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), recip as f64, rep)), rep);
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_mul::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), recip, rep)), rep);
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                    List1GraphVisitor,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<
                                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                                    List1GraphVisitor,
                                >,
                            >,
                            (),
                            (),
                            (),
                            (),
                            (),
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_mul::<
                        MemoryOptimizationReducer<
                            BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result =
                        VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::new_loop_invariant_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            rep.base.base,
                        );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateLateEscapeAnalysisReducerMemoryOptimizationReducer);
                        if AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), lhs.base, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), &raw mut state) {
                            VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::set_variable::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_sqrt::<MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_add::<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>, (), (), (), (), ()>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(this)), &raw mut state);
                    }
                    return V::from_op_index(
                        VariableReducer::<LateEscapeAnalysisReducerValueNumberingReducer>::get_variable(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                            >(this)),
                            result,
                        ),
                    );
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_round_up::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                        >,
                    >,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    List1GraphVisitor,
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    List1GraphVisitor,
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer::float_negate::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>,
                    >,
                >,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                List1GraphVisitor,
                AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                List1GraphVisitor,
                (),
                (),
                (),
                (),
                (),
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl
    MachineOptimizationReducer<
        MemoryOptimizationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                FloatBinopOp,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float32_constant_f32::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float64_constant_f64::<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_add::<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        List1,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        List1,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_negate::<
                        MachineOptimizationReducer<
                            MemoryOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                    >,
                                >,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        List1,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        List1,
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        ConstantOp,
                        GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_mul::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), recip as f64, rep)), rep);
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_mul::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), recip, rep)), rep);
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>,
                            >,
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            ConstantOp,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_constant::<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>,
                            >,
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            ConstantOp,
                            GraphEmitter<
                                StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>,
                            >,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_mul::<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducerMemoryOptimizationReducer::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        rep.base.base,
                    );
                    {
                        let mut state =
                            rt::room!(ControlFlowHelperIfStateMachineOptimizationReducerMemoryOptimizationReducer);
                        if AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), lhs.base, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_constant_by_pointer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) {
                            VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), f64::INFINITY, rep));
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), &raw mut state);
                        }
                        if AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), &raw mut state) {
                            VariableReducerMemoryOptimizationReducer::set_variable::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_sqrt::<MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_add::<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), lhs, V::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_constant::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, ConstantOp, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), 0.0, rep)), rep), rep).base);
                            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), &raw mut state);
                        }
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(this)), &raw mut state);
                    }
                    return V::from_op_index(VariableReducerMemoryOptimizationReducer::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_round_up::<
                    MachineOptimizationReducer<
                        MemoryOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                                >,
                            >,
                        >,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    List1,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    List1,
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    EmitProjectionReducer<
                        ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                    >,
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    ConstantOp,
                    GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer::float_negate::<
                MachineOptimizationReducer<
                    MemoryOptimizationReducer<
                        EmitProjectionReducer<
                            ValueNumberingReducer<
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer,
                            >,
                        >,
                    >,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                List1,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                List1,
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
                >,
                AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                ConstantOp,
                GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
            >(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            AssemblerMachineOptimizationReducerMemoryOptimizationReducer,
            FloatBinopOp,
            GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>,
        >(
            this as *mut UniformReducerAdapter<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl MachineOptimizationReducerGraphEmitter {
    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
                _,
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                AssemblerTurbolevEarlyLoweringReducer,
                FloatBinopOp,
                BlockOriginTrackingReducer,
            >(
                this as *mut UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f32 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f32(_1, _2),
                FloatBinopOpKind::Max => js_max_f32(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Power => pow(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Atan2 => atan2(_1 as f64, _2 as f64) as f32,
                FloatBinopOpKind::Mod => unreachable!(),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result));
            if !isnan(result) {
                return V::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float32_constant_f32::<
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    AssemblerTurbolevEarlyLoweringReducer,
                    ConstantOp,
                    BlockOriginTrackingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float32_constant_f32::<
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    AssemblerTurbolevEarlyLoweringReducer,
                    ConstantOp,
                    BlockOriginTrackingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    f32::NAN,
                ));
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::from_v(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut _2)
        {
            let result: f64 = match kind {
                FloatBinopOpKind::Add => _1 + _2,
                FloatBinopOpKind::Mul => _1 * _2,
                FloatBinopOpKind::Sub => _1 - _2,
                FloatBinopOpKind::Min => js_min_f64(_1, _2),
                FloatBinopOpKind::Max => js_max_f64(_1, _2),
                FloatBinopOpKind::Div => _1 / _2,
                FloatBinopOpKind::Mod => modulo(_1, _2),
                FloatBinopOpKind::Power => pow(_1, _2),
                FloatBinopOpKind::Atan2 => atan2(_1, _2),
            };
            // DCHECK_IMPLIES(std::isnan(k1) || std::isnan(k2), std::isnan(result) || (kind == Kind::Power && k2 == 0) /*
            //     Special case: NaN^0 == 1 */);
            if !isnan_f64(result) {
                return V::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float64_constant_f64::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float64_constant_f64::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    f64::NAN,
                ));
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !(*this).ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::from_v(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::from_v(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float32_constant_f32::<
                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
                    AssemblerTurbolevEarlyLoweringReducer,
                    ConstantOp,
                    BlockOriginTrackingReducer,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    f32::NAN,
                ));
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::from_v(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::from_v(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float64_constant_f64::<
                    (),
                    (),
                    (),
                    (),
                    (),
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    f64::NAN,
                ));
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_add::<
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_negate::<
                        Self,
                        (),
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -1.0) {
                    return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_negate::<
                        Self,
                        (),
                        (),
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                        _,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        lhs,
                        rep,
                    );
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::from_v(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_mul::<
                                VariableReducer<
                                    RequiredOptimizationReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                        >,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                                ),
                                lhs,
                                V::from_op_index(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_constant::<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    BlockOriginTrackingReducer,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(this)),
                                    recip as f64,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::from_v(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_mul::<
                                VariableReducer<
                                    RequiredOptimizationReducer<
                                        EmitProjectionReducer<
                                            ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                        >,
                                    >,
                                >,
                            >(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                                ),
                                lhs,
                                V::from_op_index(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_constant::<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    BlockOriginTrackingReducer,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(this)),
                                    recip,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return V::from_op_index(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        BlockOriginTrackingReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        f64::NAN,
                        rep,
                    ));
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::from_v(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_constant::<
                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                        BlockOriginTrackingReducer,
                        (),
                        (),
                        (),
                        (),
                        (),
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        1.0,
                        rep,
                    ));
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_mul::<
                        VariableReducer<
                            RequiredOptimizationReducer<
                                EmitProjectionReducer<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                >,
                            >,
                        >,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::from_v(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                    >::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateTurbolevEarlyLoweringReducer);
                        if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(
                                this,
                            )),
                            ConditionWithHint::new_op_index(
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_less_than_or_equal(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(this)),
                                    lhs.base,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_constant_by_pointer(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerTurbolevEarlyLoweringReducer,
                                        >(
                                            this
                                        )),
                                        -f64::INFINITY,
                                        rep,
                                    ),
                                    rep.base,
                                ),
                                BranchHint::False,
                            ),
                            &raw mut state,
                        ) {
                            VariableReducer::<
                                RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >,
                            >::set_variable::<AssemblerTurbolevEarlyLoweringReducer>(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                                ),
                                result,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_constant::<
                                    ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    BlockOriginTrackingReducer,
                                    (),
                                    (),
                                    (),
                                    (),
                                    (),
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(this)),
                                    f64::INFINITY,
                                    rep,
                                ),
                            );
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                                ),
                                &raw mut state,
                            );
                        }
                        if AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_bind_else(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(
                                this,
                            )),
                            &raw mut state,
                        ) {
                            VariableReducer::<
                                RequiredOptimizationReducer<
                                    EmitProjectionReducer<
                                        ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                    >,
                                >,
                            >::set_variable::<AssemblerTurbolevEarlyLoweringReducer>(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                                ),
                                result,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_sqrt::<
                                    Self,
                                    (),
                                    (),
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                    _,
                                >(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerTurbolevEarlyLoweringReducer,
                                    >(this)),
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_add::<
                                        VariableReducer<
                                            RequiredOptimizationReducer<
                                                EmitProjectionReducer<
                                                    ValueNumberingReducer<
                                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer,
                                                    >,
                                                >,
                                            >,
                                        >,
                                    >(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerTurbolevEarlyLoweringReducer,
                                        >(
                                            this
                                        )),
                                        lhs,
                                        V::from_op_index(
                                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_constant::<
                                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                                                BlockOriginTrackingReducer,
                                                (),
                                                (),
                                                (),
                                                (),
                                                (),
                                            >(
                                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                                    AssemblerTurbolevEarlyLoweringReducer,
                                                >(
                                                    this
                                                )),
                                                0.0,
                                                rep,
                                            ),
                                        ),
                                        rep,
                                    ),
                                    rep,
                                )
                                .base,
                            );
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_finish_if_block(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this),
                                ),
                                &raw mut state,
                            );
                        }
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer::control_flow_helper_end_if(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(
                                this,
                            )),
                            &raw mut state,
                        );
                    }
                    return V::from_op_index(VariableReducer::<
                        RequiredOptimizationReducer<
                            EmitProjectionReducer<
                                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
                            >,
                        >,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::from_v(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::from_v(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::from_v(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::from_v(b), -0.0)
            {
                return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_round_up::<
                    Self,
                    (),
                    (),
                    _,
                    _,
                    _,
                    _,
                    _,
                    _,
                    _,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceTurbolevEarlyLoweringReducer::float_negate::<Self, (), (), _, _, _, _, _, _, _>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerTurbolevEarlyLoweringReducer>(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::reduce_float_binop::<
            _,
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            AssemblerTurbolevEarlyLoweringReducer,
            FloatBinopOp,
            BlockOriginTrackingReducer,
        >(
            this as *mut UniformReducerAdapter<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            lhs,
            rhs,
            kind,
            rep,
        ))
    }
}

impl<T: Copy, U: Copy>
    MachineOptimizationReducer<
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
    >
{
    #[inline]
    pub unsafe fn reduce_compare_equal_2(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        rep: RegisterRepresentation,
    ) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32Constant
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ReduceIfReachableWordBinop<Word, V<Word>>,
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>:
            WrapInTupleIfNeeded<ComparisonOp> + WrapInTupleIfNeeded<ConstantOp>,
    {
        if left.base.eq(right.base) && !rep.base.is_float() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                1,
            );
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, V::cast(left)));
            right = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(this, V::cast(right)));
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return Self::reduce_compare_equal_2(this, right, left, rep);
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right)) {
            if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left)) {
                // k1 == k2  =>  k
                match rep.value() {
                    RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                        let mut _1: usize = 0;
                        let mut _2: usize = 0;
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            ptr::null_mut(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            ptr::null_mut(),
                        ) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (_1 == _2) as i32);
                        }
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o1));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o2));
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (o1.base.address() == o2.base.address()) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Float32 => {
                        let mut _1 = 0.0f32;
                        let mut _2 = 0.0f32;
                        if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (_1 == _2) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Float64 => {
                        let mut _1 = 0.0f64;
                        let mut _2 = 0.0f64;
                        if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                        {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (_1 == _2) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Tagged => 'switch: {
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o1));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o2));
                            if is_string_heap_object(o1.deref_heap_object())
                                && is_string_heap_object(o2.deref_heap_object())
                            {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 1);
                                }
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), (o1.base.address() == o2.base.address()) as i32);
                        }
                        if (Self::try_match_heap_object(this, left, 0) && (*(*this).matcher).is_op_mask_t::<{
                            OP_MASK_T_MASK_1095216660735
                        }, {
                            OpMaskT::<ConstantOp, 0xff000000ff, 17179869266>::VALUE
                        }>(
                            V::from_v(right)
                        )) || (Self::try_match_heap_object(this, right, 0) && (*(*this).matcher).is_op_mask_t::<{
                            OP_MASK_T_MASK_1095216660735
                        }, {
                            OpMaskT::<ConstantOp, 0xff000000ff, 17179869266>::VALUE
                        }>(
                            V::from_v(left)
                        )) {
                            // Comparing a HeapObject with a Smi always returns false.
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)), 0);
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            if rep.base.is_word() {
                let rep_w = WordRepresentation::with_rep(rep);
                // x - y == 0  =>  x == y
                let mut x = V::<Word>::new();
                let mut y = V::<Word>::new();
                if OperationMatcher::match_word_sub::<_, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut x,
                    &raw mut y,
                    rep_w,
                ) && (*(*this).matcher).match_zero(right)
                {
                    return Self::reduce_compare_equal_2(this, V::from_v(x), V::from_v(y), rep);
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = V::<Word>::new();
                let mut x = V::<Word>::new();
                let mut mask_op = V::<Word>::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::match_bitwise_and::<_, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher).match_constant_right_shift(
                    V::from_v(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher).match_integral_word_constant_usize(
                    V::from_v(mask_op),
                    rep_w,
                    &raw mut mask,
                    ptr::null_mut(),
                ) && (*(*this).matcher).match_integral_word_constant_usize(right, rep_w, &raw mut k, ptr::null_mut())
                    && mask <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                    && k <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                {
                    return Self::reduce_compare_equal_2(
                        this,
                        V::from_v(
                            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                x,
                                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                    mask.wrapping_shl(shift_amount as u32),
                                    rep_w,
                                ),
                                rep_w,
                            ),
                        ),
                        V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            k.wrapping_shl(shift_amount as u32),
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = V::<Word>::new();
                let mut _1: u16 = 0;
                let mut _2: isize = 0;
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut _1,
                ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                    && Self::count_leading_sign_bits(_2, rep_w) > _1
                    && (*(*(*this).matcher).get(V::from_v(left))).saturated_use_count.is(0)
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                        V::from_v(x),
                        V::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                            unsigned(_2).wrapping_shl(_1 as u32),
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
                // Map 64bit to 32bit equals.
                if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                    let mut left_sign_extended = optional::<bool>::new_bool();
                    let mut right_sign_extended = optional::<bool>::new_bool();
                    if Self::is_word32_converted_to_word64(this, left, &raw mut left_sign_extended)
                        && Self::is_word32_converted_to_word64(this, right, &raw mut right_sign_extended)
                    {
                        if eq_bool(&raw const left_sign_extended, &raw const right_sign_extended) {
                            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                                V::from_v(Self::undo_word32_to_word64_conversion::<T, U>(
                                    this,
                                    V::from_v(V::<Word64>::cast(left)),
                                )),
                                V::from_v(Self::undo_word32_to_word64_conversion::<T, U>(
                                    this,
                                    V::from_v(V::<Word64>::cast(right)),
                                )),
                                WordRepresentation::word32().base,
                            );
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>::reduce_comparison_3::<V<Any>, RegisterRepresentation, T>(this as *mut UniformReducerAdapter<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>, left, right, ComparisonOpKind::Equal, rep))
    }

    #[inline]
    pub unsafe fn undo_float32_to_float64_conversion_2(this: *mut Self, value: V<index::Float64>) -> V<index::Float32>
    where
        T: GeneratingUnreachableOperations + OutputGraph + CurrentOperationOrigin + InputGraph + FinalizeBlock,
        EmitProjectionReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>:
            WrapInTupleIfNeeded<ConstantOp>,
    {
        let mut input = V::<index::Float32>::new();
        if OperationMatcher::match_change(
            (*this).matcher,
            V::from_v(value),
            <ValueMatch<index::Float32>>::new(&raw mut input),
            OptionMatch::from_value(ChangeOpKind::FloatConversion),
            OptionMatch::new(),
            OptionMatch::from_value(RegisterRepresentation::float32()),
            OptionMatch::from_value(RegisterRepresentation::float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher).match_float64_constant(V::from_v(value), &raw mut c) && double_to_float32(c) as f64 == c {
            return AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::float32_constant_f32_2(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<T>(this)),
                double_to_float32(c),
            );
        }
        unreachable!()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceSignedDivClosure<Next> {
    pub this_: *mut MachineOptimizationReducer<Next>,
    pub left: V<Word>,
}

impl<Next: Copy> ReduceSignedDivClosure<Next> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *const Self,
        right: i32,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, index::V<Word>>
            + WordConstant<V, W, X, Y, Z>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant,
    {
        let magic = signed_division_by_constant_i32(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_mul_overflown_bits(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), (*this).left, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<V, W, X, Y, Z>>::word_constant(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_add(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
            (*this).left,
            ConstOrV::new((rep.base.base.bit_width() as u32).wrapping_sub(1)),
            rep,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_add(
            rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_arithmetic(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                quotient,
                ConstOrV::new(magic.shift),
                rep,
            ),
            sign_bit,
            rep,
        )
    }

    #[inline]
    pub unsafe fn call_isize<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *const Self,
        right: isize,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, index::V<Word>>
            + WordConstant<V, W, X, Y, Z>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant,
    {
        let magic = signed_division_by_constant_isize(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::int_mul_overflown_bits(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), (*this).left, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<V, W, X, Y, Z>>::word_constant(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_add(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
            rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
            (*this).left,
            ConstOrV::new((rep.base.base.bit_width() as u32).wrapping_sub(1)),
            rep,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_add(
            rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
            AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_arithmetic(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                quotient,
                ConstOrV::new(magic.shift),
                rep,
            ),
            sign_bit,
            rep,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceUnsignedDivClosure<Next> {
    pub this_: *mut MachineOptimizationReducer<Next>,
    pub left: V<Word>,
    pub shift: u32,
}

impl<Next: Copy> ReduceUnsignedDivClosure<Next> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *const Self,
        right: u32,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, index::V<Word>>
            + WordConstant<V, W, X, Y, Z>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant,
    {
        let mag = unsigned_division_by_constant_u32(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint_mul_overflown_bits(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), (*this).left, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<V, W, X, Y, Z>>::word_constant(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), mag.multiplier as usize, rep), rep);
        if mag.add {
            // DCHECK_GE(mag.shift, 1);
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_add(
                    rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_sub(
                            rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                            (*this).left,
                            quotient,
                            rep,
                        ),
                        ConstOrV::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                ConstOrV::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                quotient,
                ConstOrV::new(mag.shift),
                rep,
            );
        }
        quotient
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy>(
        this: *const Self,
        right: usize,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, index::V<Word>>
            + WordConstant<V, W, X, Y, Z>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + Word32Constant,
    {
        let mag = unsigned_division_by_constant_usize(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::uint_mul_overflown_bits(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), (*this).left, <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>> as WordConstant<V, W, X, Y, Z>>::word_constant(rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)), mag.multiplier, rep), rep);
        if mag.add {
            // DCHECK_GE(mag.shift, 1);
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_add(
                    rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                    AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                        rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                        AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::word_sub(
                            rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                            (*this).left,
                            quotient,
                            rep,
                        ),
                        ConstOrV::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                ConstOrV::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitter<StackBottom<T, U>>>>::shift_right_logical(
                rt::base_after::<AssemblerData, _, _>(MachineOptimizationReducer::asm::<T>((*this).this_)),
                quotient,
                ConstOrV::new(mag.shift),
                rep,
            );
        }
        quotient
    }
}

/// TODO(victorgomes): This also applies to JS. The bit patterns for `the_hole`
/// and `undefined` are signalling NaNs. Optimizing away an arithmetic
/// operation skips NaN quieting, allowing these sentinel bit patterns to
/// survive and be misinterpreted when stored in a FixedDoubleArray. This
/// could be re-enabled if we prove that the node does not flow into a
/// FixedDoubleArray store, or if we emit a silencing instead.
pub const SIGNALLING_NAN_POSSIBLE: bool = true;

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ReduceChange<V, W, X, Y, Z, (), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        Float64Constant<V, W, X, Y, Z> + Word32Constant + Word32ConstantI32,
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<ChangeOp> + WrapInTupleIfNeeded<ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_change(
        this: *mut Self,
        input: index::V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> index::V<Untagged> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_change::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            GraphEmitter<StackBottom<T, U>>,
            V,
            W,
            X,
            Y,
            Z,
        >(this, input, kind, assumption, from, to)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceChange<(), (), (), (), (), (), ()>: reduce_change(this: *mut Self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, (), (), (), (), (), (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ReduceChange<V, W, X, Y, Z, (), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        Float64Constant<V, W, X, Y, Z> + Word32Constant + Word32ConstantI32,
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<ChangeOp> + WrapInTupleIfNeeded<ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_change(
        this: *mut Self,
        input: index::V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> index::V<Untagged> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_change::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            GraphEmitter<StackBottom<T, U>>,
            V,
            W,
            X,
            Y,
            Z,
        >(this, input, kind, assumption, from, to)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy> ReduceChange<U, V, W, X, Y, Z, T2>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        Float64Constant<W, X, Y, Z, T2> + Word32Constant + Word32ConstantI32,
    U: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<ChangeOp> + WrapInTupleIfNeeded<ConstantOp>,
{
    #[inline(always)]
    unsafe fn reduce_change(
        this: *mut Self,
        input: index::V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> index::V<Untagged> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_change::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            GraphEmitter<StackBottom<U, V>>,
            W,
            X,
            Y,
            Z,
            T2,
        >(this, input, kind, assumption, from, to)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceChange<(), (), (), (), (), (), ()>: reduce_change(this: *mut Self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, BlockOriginTrackingReducer, (), (), (), (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceChange<(), (), (), (), (), (), ()>: reduce_change(this: *mut Self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceChange<(), (), (), (), (), (), ()>: reduce_change(this: *mut Self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change_2);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ReduceFloatUnary<V, W, X, Y, Z, (), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<FloatUnaryOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Float64Constant<V, W, X, Y, Z>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_float_unary(
        this: *mut Self,
        input: index::V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_float_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            V,
            W,
            X,
            Y,
            Z,
        >(this, input, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceFloatUnary<(), (), (), (), (), (), ()>: reduce_float_unary(this: *mut Self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, (), (), (), (), (), (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ReduceFloatUnary<V, W, X, Y, Z, (), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<FloatUnaryOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Float64Constant<V, W, X, Y, Z>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_float_unary(
        this: *mut Self,
        input: index::V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_float_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
            V,
            W,
            X,
            Y,
            Z,
        >(this, input, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy> ReduceFloatUnary<U, V, W, X, Y, Z, T2>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    U: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<FloatUnaryOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Float64Constant<W, X, Y, Z, T2>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_float_unary(
        this: *mut Self,
        input: index::V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_float_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            U,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
            W,
            X,
            Y,
            Z,
            T2,
        >(this, input, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceFloatUnary<(), (), (), (), (), (), ()>: reduce_float_unary(this: *mut Self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>, (), (), (), (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceFloatUnary<(), (), (), (), (), (), ()>: reduce_float_unary(this: *mut Self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceFloatUnary<(), (), (), (), (), (), ()>: reduce_float_unary(this: *mut Self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary_2);
rt::forward!(MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);
rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceFloatBinop: reduce_float_binop(this: *mut Self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ReduceWordBinop<V, W, X, Y, Z, (), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: OutputGraph
        + Get
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<WordBinopOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32Constant
        + TruncateWord64ToWord32
        + Word32Equal
        + Word32BitwiseAnd
        + ReduceIfReachableWordBinop<Word, index::V<Word>>
        + WordConstant<V, W, X, Y, Z>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ChangeUint32ToUint64
        + ReduceIfReachableShift<Word, index::V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_word_binop(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_word_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            GraphEmitter<StackBottom<T, U>>,
            V,
            W,
            X,
            Y,
            Z,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceWordBinop<(), (), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, (), (), (), (), (), ()>);

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy> ReduceWordBinop<V, W, X, Y, Z, (), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    T: OutputGraph
        + Get
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<WordBinopOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32Constant
        + TruncateWord64ToWord32
        + Word32Equal
        + Word32BitwiseAnd
        + ReduceIfReachableWordBinop<Word, index::V<Word>>
        + WordConstant<V, W, X, Y, Z>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ChangeUint32ToUint64
        + ReduceIfReachableShift<Word, index::V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_word_binop(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_word_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            GraphEmitter<StackBottom<T, U>>,
            V,
            W,
            X,
            Y,
            Z,
        >(this, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy, Z: Copy, T2: Copy> ReduceWordBinop<U, V, W, X, Y, Z, T2>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    U: OutputGraph
        + Get
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<WordBinopOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Word32Constant
        + TruncateWord64ToWord32
        + Word32Equal
        + Word32BitwiseAnd
        + ReduceIfReachableWordBinop<Word, index::V<Word>>
        + WordConstant<W, X, Y, Z, T2>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ChangeUint32ToUint64
        + ReduceIfReachableShift<Word, index::V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_word_binop(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_word_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            GraphEmitter<StackBottom<U, V>>,
            W,
            X,
            Y,
            Z,
            T2,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceWordBinop<(), (), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, BlockOriginTrackingReducer, (), (), (), (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceWordBinop<(), (), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceWordBinop<(), (), (), (), (), (), ()>: reduce_word_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop_2);

impl<T: Copy, U: Copy> ReduceOverflowCheckedBinop<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: OutputGraph
        + GeneratingUnreachableOperations
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<MakeTupleOp>
            + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        Word32ConstantI32 + Word32Constant + ReduceIfReachableWordBinop<Word, V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_overflow_checked_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            GraphEmitter<StackBottom<T, U>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, (), (), (), ()>);

impl<T: Copy, U: Copy> ReduceOverflowCheckedBinop<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    T: OutputGraph
        + GeneratingUnreachableOperations
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<MakeTupleOp>
            + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        Word32ConstantI32 + Word32Constant + ReduceIfReachableWordBinop<Word, V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        left: V<Word>,
        right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_overflow_checked_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            GraphEmitter<StackBottom<T, U>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(this, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceOverflowCheckedBinop<U, V>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    U: OutputGraph
        + GeneratingUnreachableOperations
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<OverflowCheckedBinopOp>
            + WrapInTupleIfNeeded<MakeTupleOp>
            + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        Word32ConstantI32 + Word32Constant + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Tuple<Word, Word32>> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_overflow_checked_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            GraphEmitter<StackBottom<U, V>>,
            U,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, BlockOriginTrackingReducer, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(this: *mut Self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop_2);

impl<T: Copy, U: Copy> ReduceComparison<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: OutputGraph
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<ComparisonOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ConstantI32
        + ReduceIfReachableWordBinop<Word, V<Word>>
        + Word32Constant
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_comparison::<T, U, GraphEmitter<StackBottom<T, U>>>(this, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy> ReduceComparison<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    T: OutputGraph
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<ComparisonOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ConstantI32
        + ReduceIfReachableWordBinop<Word, V<Word>>
        + Word32Constant
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        this: *mut Self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_comparison::<T, U, GraphEmitter<StackBottom<T, U>>>(this, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceComparison<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    U: OutputGraph
        + CurrentBlock
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<ComparisonOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Word32ConstantI32
        + ReduceIfReachableWordBinop<Word, index::V<Word>>
        + Word32Constant
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        this: *mut Self,
        left: index::V<Any>,
        right: index::V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> index::V<Word32> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_comparison::<
            U,
            V,
            GraphEmitter<StackBottom<U, V>>,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceComparison<(), ()>: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, BlockOriginTrackingReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceComparison<(), ()>: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceComparison<(), ()>: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison_2);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceComparison<(), ()>: reduce_comparison(this: *mut Self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison_assembler);

impl<T: Copy, U: Copy> ReduceShift<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ConstantI32
        + Word32Constant
        + ReduceIfReachableShift<Word, V<Word>>
        + ReduceIfReachableWordBinop<Word, V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_shift(
        this: *mut Self,
        left: V<Word>,
        right: V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_shift::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceShift<(), ()>: reduce_shift(this: *mut Self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, (), (), (), ()>);

impl<T: Copy, U: Copy> ReduceShift<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Word32ConstantI32
        + Word32Constant
        + ReduceIfReachableShift<Word, V<Word>>
        + ReduceIfReachableWordBinop<Word, V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_shift(
        this: *mut Self,
        left: V<Word>,
        right: V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_shift::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(this, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceShift<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    U: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<ShiftOp> + WrapInTupleIfNeeded<UnreachableOp> + WrapInTupleIfNeeded<ConstantOp>,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: Word32ConstantI32
        + Word32Constant
        + ReduceIfReachableShift<Word, index::V<Word>>
        + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_shift(
        this: *mut Self,
        left: index::V<Word>,
        right: index::V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_shift::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            U,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
        >(this, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceShift<(), ()>: reduce_shift(this: *mut Self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceShift<(), ()>: reduce_shift(this: *mut Self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceShift<(), ()>: reduce_shift(this: *mut Self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift_2);

pub trait ReduceBranch: Sized {
    unsafe fn reduce_branch(
        this: *mut Self,
        cond: V<Word32>,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_>;
}

impl<T: Copy, U: Copy, V: Copy> ReduceBranchWithCondition<V>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: GeneratingUnreachableOperations + Get + OutputGraph,
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >: ReduceGoto<(), (), (), ()> + ReduceBranch,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
{
    #[inline(always)]
    unsafe fn reduce_branch(
        this: *mut Self,
        condition: OpIndex,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> index::V<None_> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_branch_2::<
            T,
            U,
            V,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >(this, condition, if_true, if_false, hint)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as ReduceBranchWithCondition<()>: reduce_branch(this: *mut Self, condition: OpIndex, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = Self::reduce_branch_2::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor, LateEscapeAnalysisReducerValueNumberingReducer, LateLoadEliminationReducer<WasmCodeCoverageReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceBranchWithCondition<()>: reduce_branch(this: *mut Self, condition: OpIndex, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = Self::reduce_branch_3);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceBranchWithCondition<()>: reduce_branch(this: *mut Self, condition: OpIndex, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = Self::reduce_branch::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), ()>);

impl<T: Copy, U: Copy> ReduceBranchWithCondition<()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        Goto + Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<BranchOp>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_branch(
        this: *mut Self,
        condition: OpIndex,
        if_true: *mut Block,
        if_false: *mut Block,
        hint: BranchHint,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_branch::<
            T,
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
        >(this, condition, if_true, if_false, hint)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as ReduceBranchWithCondition<()>: reduce_branch(this: *mut Self, condition: OpIndex, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = Self::reduce_branch::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>);
rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceBranchWithCondition<()>: reduce_branch(this: *mut Self, condition: OpIndex, if_true: *mut Block, if_false: *mut Block, hint: BranchHint) -> V<None_> = Self::reduce_branch::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, BlockOriginTrackingReducer>);

pub trait ReduceDeoptimizeIf: Sized {
    unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_>;
}

pub trait ReduceTrapIf: Sized {
    unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_>;
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> assembler::ReduceTrapIf<T, U, V, W, X, Y>
    for MachineOptimizationReducer<Next>
where
    T: GeneratingUnreachableOperations + OutputGraph,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        Word32Equal + Word32BitwiseAnd + Word32ConstantI32,
    ReduceTrapIfContinuation<V>:
        ReduceWith4Args<index::V<Word32>, OptionalV<EagerFrameState>, bool, TrapId, OpIndex, W, X, X, (), Y, 0, ()>,
    EmitProjectionReducer<V>: WrapInTupleIfNeeded<TrapIfOp> + WrapInTupleIfNeeded<WasmTrapOp>,
    ReduceWasmTrapContinuation<V>: ReduceWith2Args<OptionalV<EagerFrameState>, TrapId, OpIndex, W, X, X, (), (), ()>,
{
    #[inline(always)]
    unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: index::V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> index::V<None_> {
        MachineOptimizationReducer::<Next>::reduce_trap_if::<T, U, V, W, X, Y>(
            this,
            condition,
            frame_state,
            negated,
            trap_id,
        )
    }
}

pub trait ReduceSelect: Sized {
    unsafe fn reduce_select(
        this: *mut Self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any>;
}

impl<Next: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> assembler::ReduceSelect<T, U, V, W, X, Y>
    for MachineOptimizationReducer<Next>
where
    ReduceSelectContinuation<T>: ReduceWith6Args<
            index::V<Word32>,
            index::V<Any>,
            index::V<Any>,
            RegisterRepresentation,
            BranchHint,
            SelectOpImplementation,
            OpIndex,
            V,
            W,
            X,
            (),
            Y,
            (),
        >,
    U: OutputGraph,
    EmitProjectionReducer<T>: WrapInTupleIfNeeded<SelectOp>,
{
    #[inline(always)]
    unsafe fn reduce_select(
        this: *mut Self,
        cond: index::V<Word32>,
        vtrue: index::V<Any>,
        vfalse: index::V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> index::V<Any> {
        MachineOptimizationReducer::<Next>::reduce_select::<T, U, V, W, X, Y>(
            this, cond, vtrue, vfalse, rep, hint, implem,
        )
    }
}

pub trait ReduceSwitch: Sized {
    unsafe fn reduce_switch(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_>;
}

impl<T: Copy, U: Copy, V: Copy> copying_phase::ReduceSwitch<V>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    T: GeneratingUnreachableOperations + Get + OutputGraph,
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >: ReduceGoto<(), (), (), ()> + ReduceSwitch,
{
    #[inline(always)]
    unsafe fn reduce_switch(
        this: *mut Self,
        input: index::V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> index::V<None_> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_switch_2::<
            T,
            U,
            V,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >(this, input, cases, default_case, default_hint)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as copying_phase::ReduceSwitch<()>: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = Self::reduce_switch_2::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor, LateEscapeAnalysisReducerValueNumberingReducer, LateLoadEliminationReducer<WasmCodeCoverageReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as copying_phase::ReduceSwitch<()>: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = Self::reduce_switch_3);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as copying_phase::ReduceSwitch<()>: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = Self::reduce_switch::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), ()>);

impl<T: Copy, U: Copy> copying_phase::ReduceSwitch<()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: Goto,
    T: OutputGraph + CurrentBlock + CurrentOperationOrigin + InputGraph + FinalizeBlock + AddPredecessor,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<SwitchOp>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_switch(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_switch::<
            T,
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
        >(this, input, cases, default_case, default_hint)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as copying_phase::ReduceSwitch<()>: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = Self::reduce_switch::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, GraphEmitter<StackBottom<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1>>>);
rt::forward!(MachineOptimizationReducerGraphEmitter as copying_phase::ReduceSwitch<()>: reduce_switch(this: *mut Self, input: V<Word32>, cases: Vector<SwitchOpCase>, default_case: *mut Block, default_hint: BranchHint) -> V<None_> = Self::reduce_switch::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, BlockOriginTrackingReducer>);

impl<T: Copy, U: Copy> ReduceStore<V<None_>, (), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        IntPtrConstant + Word32ConstantI32 + ReduceIfReachableShift<Word, V<Word>> + Word32Constant,
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + Get
        + PhaseZone
        + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<StoreOp>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_store(
        this: *mut Self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_store::<
            T,
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(
            this,
            base_idx,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_scale,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceStore<V<None_>, (), ()>: reduce_store(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

impl<T: Copy, U: Copy> ReduceStore<V<None_>, (), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        IntPtrConstant + Word32ConstantI32 + ReduceIfReachableShift<Word, V<Word>> + Word32Constant,
    T: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + Get
        + PhaseZone
        + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<StoreOp>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
{
    #[inline(always)]
    unsafe fn reduce_store(
        this: *mut Self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_store::<
            T,
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(
            this,
            base_idx,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_scale,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceStore<index::V<None_>, U, V>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        IntPtrConstant + Word32ConstantI32 + ReduceIfReachableShift<Word, index::V<Word>> + Word32Constant,
    U: GeneratingUnreachableOperations
        + OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + Get
        + PhaseZone
        + CurrentBlock,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<StoreOp>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
{
    #[inline(always)]
    unsafe fn reduce_store(
        this: *mut Self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional<u8>,
        offset: i32,
        element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> index::V<None_> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_store::<
            U,
            V,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
        >(
            this,
            base_idx,
            index,
            value,
            kind,
            stored_rep,
            write_barrier,
            memory_order,
            offset,
            element_scale,
            maybe_initializing_or_transitioning,
            maybe_trusted_pointer_tag,
        )
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceStore<V<None_>, (), ()>: reduce_store(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceStore<V<None_>, (), ()>: reduce_store(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceStore<V<None_>, (), ()>: reduce_store(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store_2);

impl<T: Copy, U: Copy> ReduceLoad<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        IntPtrConstant + HeapConstant<Map> + Word32Constant,
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + Get
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<LoadOp>,
{
    #[inline(always)]
    unsafe fn reduce_load(
        this: *mut Self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_scale: u8,
    ) -> OpIndex {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_load::<
            T,
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(this, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, (), (), (), ()>);

impl<T: Copy, U: Copy> ReduceLoad<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        IntPtrConstant + HeapConstant<Map> + Word32Constant,
    T: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + Get
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>: Asm<T>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        WrapInTupleIfNeeded<LoadOp>,
{
    #[inline(always)]
    unsafe fn reduce_load(
        this: *mut Self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_scale: u8,
    ) -> OpIndex {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_load::<
            T,
            U,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            GraphEmitter<StackBottom<T, U>>,
            GraphEmitter<StackBottom<T, U>>,
            ReducerBase<GraphEmitter<StackBottom<T, U>>>,
        >(this, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceLoad<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        IntPtrConstant + HeapConstant<Map> + Word32Constant,
    U: OutputGraph
        + CurrentOperationOrigin
        + InputGraph
        + FinalizeBlock
        + Get
        + PhaseZone
        + CurrentBlock
        + GeneratingUnreachableOperations,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>: Asm<U>,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        WrapInTupleIfNeeded<LoadOp>,
{
    #[inline(always)]
    unsafe fn reduce_load(
        this: *mut Self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        offset: i32,
        element_scale: u8,
    ) -> OpIndex {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_load::<
            U,
            V,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            GraphEmitter<StackBottom<U, V>>,
            GraphEmitter<StackBottom<U, V>>,
            ReducerBase<GraphEmitter<StackBottom<U, V>>>,
        >(this, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>, BlockOriginTrackingReducer, ReducerBase<GraphEmitter<StackBottom<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>>>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceLoad<(), ()>: reduce_load(this: *mut Self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load_2);

pub type ReduceSignedDivClosureGraphEmitter = ReduceSignedDivClosure<
    VariableReducer<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;

pub type ReduceUnsignedDivClosureGraphEmitter = ReduceUnsignedDivClosure<
    VariableReducer<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;
