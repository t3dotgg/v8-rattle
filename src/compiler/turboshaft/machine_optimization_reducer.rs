// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-optimization-reducer.h

use crate::instance_types;
use crate::lib::math::{
    abs, abs_f64, ceil_2, floor, isfinite, isfinite_f64, isnan, isnan_f64, isnormal, isnormal_f64, nearbyint, sqrt,
    trunc,
};
use crate::lib::optional::{NULLOPT, OptionalBitfieldCheck_2, optional_2, optional_3};
use crate::lib::tuple::{tuple, tuple_2};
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
use crate::src::base::logging::{check_eq_3, unreachable};
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::{New, SmallVector};
use crate::src::base::template_meta_programming::list::{
    List1AssemblerOpInterface, List1GraphVisitor, List1MachineLoweringReducer, List1ReducerBase,
    List1RequiredOptimizationReducer, List1ValueNumberingReducer, List1_2,
};
use crate::src::base::vector::Vector;
use crate::src::common::globals::{BranchHint, MAX_UINT32, SIMD256_SIZE, has_smi_tag};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId, negate_branch_hint};
use crate::src::compiler::globals::MAX_DOUBLE_REPRESENTABLE_INT64;
use crate::src::compiler::heap_refs::{MapRef, OptionalMapRef};
use crate::src::compiler::js_heap_broker::{
    JSHeapBroker, UnparkedScopeIfNeeded, try_make_ref, try_make_ref_handle_heap_object,
};
use crate::src::compiler::turboshaft::{assembler, copying_phase, index, late_escape_analysis_reducer, utils};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerIfElseCascadeToSwitchReducer, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer,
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
    CanonicalizeEmbeddedBuiltinsConstantIfNeeded, ConditionWithHint, ControlFlowHelperIfState, EmitProjectionReducer,
    GraphEmitter, HasRep_2, ReduceIfReachableChange, ReduceIfReachableComparison, ReduceIfReachableConstant,
    ReduceIfReachableDeoptimize, ReduceIfReachableFloatBinopFloat, ReduceIfReachableFloatUnaryFloat,
    ReduceIfReachableGoto, ReduceIfReachableLoad, ReduceIfReachableMakeTuple, ReduceIfReachableOverflowCheckedBinop,
    ReduceIfReachableShift, ReduceIfReachableStore, ReduceIfReachableUnreachable, ReduceIfReachableWasmTrap,
    ReduceIfReachableWord64Add3, ReduceIfReachableWordBinop, ReducerBase, SetVariable, StackBottom,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::copying_phase::{
    ReduceChange, ReduceComparison, ReduceComparisonWithLeft, ReduceFloatBinop, ReduceFloatUnary, ReduceLoad,
    ReduceOverflowCheckedBinop, ReduceShift, ReduceSimd256Extract128Lane, ReduceStaticAssert, ReduceStore,
    ReduceTaggedBitcast, ReduceWord64AddSub128Binop, ReduceWordBinop, ReduceWordUnary,
};
use crate::src::compiler::turboshaft::fast_api_call_lowering_reducer::FastApiCallLoweringReducer;
use crate::src::compiler::turboshaft::graph::{Block, Graph};
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, EagerFrameState, Float, None_, OpIndex, OptionalOpIndex, OptionalV, Simd128, Simd256,
    Tuple, Untagged, V, Word, Word32, Word64, Word64Pair, WordWithBits,
};
use crate::src::compiler::turboshaft::late_load_elimination_reducer::LateLoadEliminationReducer;
use crate::src::compiler::turboshaft::machine_lowering_reducer::{
    ControlFlowHelperBindElse, ControlFlowHelperBindIf, ControlFlowHelperEndIf, ControlFlowHelperFinishIfBlock,
    MachineLoweringReducer,
};
use crate::src::compiler::turboshaft::memory_optimization_reducer::MemoryOptimizationReducer;
use crate::src::compiler::turboshaft::operation_matcher::{
    Matches, OperationMatcher, OptionMatch, ValueMatch, ValueMatchWord,
};
use crate::src::compiler::turboshaft::operations::{
    AllocateOp, ChangeOp, ChangeOpAssumption, ChangeOpKind, ComparisonOp, ComparisonOpKind, ConstantOp, ConstantOpKind,
    ConstantOpStorage, FloatBinopOp, FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind, Input, LoadOp, LoadOpKind,
    OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735, OP_MASK_T_MASK_18446744069414584575,
    OP_MASK_T_MASK_281470681743615, OP_MASK_T_VALUE_76, OpMaskT, Operation, OperationT, OverflowCheckedBinopOp,
    OverflowCheckedBinopOpKind, PhiOp, ProjectionOp, SelectOp, SelectOpImplementation, ShiftOp, ShiftOpKind,
    Simd256ConstantOp, SupportedOperations, SwitchOpCase, TaggedBitcastOp, TaggedBitcastOpKind, Word64AddSub128BinopOp,
    Word64AddSub128BinopOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOpKind,
    create_operation_comparison_op_word_representation,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MultiSwitch, RegisterRepresentation, RegisterRepresentationEnum,
    WordRepresentation, WordRepresentationEnum, eq, eq_memory_representation, ne,
};
use crate::src::compiler::turboshaft::required_optimization_reducer::{Construct, RequiredOptimizationReducer};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    ReduceBitcastWord32PairToFloat64Continuation, ReduceBranchContinuation, ReduceChangeContinuation,
    ReduceComparisonContinuation, ReduceDeoptimizeIfContinuation, ReduceFloatBinopContinuation,
    ReduceFloatUnaryContinuation, ReduceLoadContinuation, ReduceOperationWith11Args, ReduceOperationWith2Args,
    ReduceOperationWith2ArgsStr, ReduceOperationWith3Args, ReduceOperationWith3ArgsWordUnaryOpKind,
    ReduceOperationWith4Args, ReduceOperationWith4ArgsBlock, ReduceOperationWith4ArgsBool,
    ReduceOperationWith4ArgsComparisonOpKind, ReduceOperationWith4ArgsOptionalOpIndex,
    ReduceOperationWith4ArgsOverflowCheckedBinopOpKind, ReduceOperationWith4ArgsRegisterRepresentation,
    ReduceOperationWith4ArgsShiftOpKind, ReduceOperationWith4ArgsSwitchOpCase, ReduceOperationWith5ArgsOpIndex,
    ReduceOperationWith5ArgsUntagged, ReduceOperationWith6Args, ReduceOperationWith7Args,
    ReduceOverflowCheckedBinopContinuation, ReduceSelectContinuation, ReduceShiftContinuation,
    ReduceStaticAssertContinuation, ReduceStoreContinuation, ReduceSwitchContinuation, ReduceTaggedBitcastContinuation,
    ReduceTrapIfContinuation, ReduceWord64AddSub128BinopContinuation, ReduceWordUnaryContinuation,
    UniformReducerAdapter,
};
use crate::src::compiler::turboshaft::utils::{
    AnyOfComparisonOpKind, AnyOfFloatBinopOpKind, AnyOfWordBinopOpKind, MultiSwitchIntegral, all_of, any_of, eq_3,
    eq_4, eq_register_representation, multi_2, should_skip_optimization_step,
};
use crate::src::compiler::turboshaft::value_numbering_reducer::{Find, ValueNumberingReducer};
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer, VariableReducerMachineOptimizationReducerSelectLoweringReducer,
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
use crate::src::copies::lib::optional::{eq_bool, ne_value_bool};
use crate::src::handles::handles::Handle_2;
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
use rt::{Place as _, Ptr, Text as _};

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
        check_eq_3!(masked_value & !mask, 0, c"masked_value & ~mask == 0");
        this
    }

    #[inline]
    pub unsafe fn detect(matcher: Ptr<OperationMatcher>, graph: Ptr<Graph>, index: V<Word>) -> OptionalBitfieldCheck_2 {
        // There are two patterns to check for here:
        // 1. Single-bit checks: `(val >> shift) & 1`, where:
        //    - the shift may be omitted, and/or
        //    - the result may be truncated from 64 to 32
        // 2. Equality checks: `(val & mask) == expected`, where:
        //    - val may be truncated from 64 to 32 before masking (see
        //      ReduceWordEqualForConstantRhs)
        let op = graph.get(index.base);
        let equal = op.try_cast_op_mask_t::<ComparisonOp, { OP_MASK_T_MASK_281470681743615 }, { OP_MASK_T_VALUE_76 }>();
        if !equal.is_null() {
            let left_and = graph.get(equal.left::<Word32>().base).try_cast_op_mask_t::<WordBinopOp, { OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 17179869249>::VALUE }>();
            if !left_and.is_null() {
                let mut mask: u32 = 0;
                let mut masked_value: u32 = 0;
                if matcher.match_integral_word32_constant(V::from_v(left_and.right()), mask.p())
                    && matcher.match_integral_word32_constant(
                        V::from_v_word32_word_with_bits(equal.right::<Word32>()),
                        masked_value.p(),
                    )
                {
                    if (masked_value & !mask) != 0 {
                        return OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT);
                    }
                    let truncate = graph.get(left_and.left().base).try_cast_op_mask_t::<ChangeOp, { OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318285>::VALUE }>();
                    if !truncate.is_null() {
                        return OptionalBitfieldCheck_2::from_value(Self::new(
                            V::from_v_word64_word_with_bits(truncate.input::<Word64>()),
                            mask,
                            masked_value,
                            true,
                        ));
                    } else {
                        return OptionalBitfieldCheck_2::from_value(Self::new(
                            left_and.left(),
                            mask,
                            masked_value,
                            false,
                        ));
                    }
                }
            }
        } else {
            let truncate = op.try_cast_op_mask_t::<ChangeOp, { OP_MASK_T_MASK_18446744069414584575 }, { OpMaskT::<ChangeOp, 0xffffffff000000ff, 281526516318285>::VALUE }>();
            if !truncate.is_null() {
                return Self::try_detect_shift_and_mask_one_bit::<64, usize>(
                    matcher,
                    V::from_v_word64_word_with_bits(truncate.input::<Word64>()),
                );
            } else {
                return Self::try_detect_shift_and_mask_one_bit::<32, u32>(matcher, index);
            }
        }
        OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT)
    }

    #[inline]
    pub unsafe fn try_combine(&self, other: Self) -> OptionalBitfieldCheck_2 {
        if self.source.ne(other.source.base) || self.truncate_from_64_bit != other.truncate_from_64_bit {
            return OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT);
        }
        let overlapping_bits = self.mask & other.mask;
        // It would be kind of strange to have any overlapping bits, but they can be
        // allowed as long as they don't require opposite values in the same
        // positions.
        if (self.masked_value & overlapping_bits) != (other.masked_value & overlapping_bits) {
            return OptionalBitfieldCheck_2::from_nullopt_t(NULLOPT);
        }
        OptionalBitfieldCheck_2::from_value(Self::new(
            self.source,
            self.mask | other.mask,
            self.masked_value | other.masked_value,
            self.truncate_from_64_bit,
        ))
    }

    #[inline]
    pub unsafe fn try_detect_shift_and_mask_one_bit<const N: usize, T: Copy>(
        matcher: Ptr<OperationMatcher>,
        index: V<Word>,
    ) -> OptionalBitfieldCheck_2
    where
        V<WordWithBits<N>>: HasRep_2,
        ValueMatch<WordWithBits<N>, T>: Matches,
        V<Any>: New<V<WordWithBits<N>>, WordWithBits<N>>,
        OperationT<ShiftOp>: Input<WordWithBits<N>>,
        V<Word>: New<V<WordWithBits<N>>, WordWithBits<N>>,
    {
        let rep = <V<WordWithBits<N>> as HasRep_2>::value();
        // Look for the pattern `(val >> shift) & 1`. The shift may be omitted.
        let mut value = V::<WordWithBits<N>>::new();
        let mut constant: usize = 0;
        if matcher.match_bitwise_and_with_constant::<_, T>(V::from_v(index), value.p(), constant.p(), rep)
            && constant == 1
        {
            let mut input = V::<WordWithBits<N>>::new();
            let mut shift_amount: i32 = 0;
            if matcher.match_constant_right_shift(
                <V<Any> as New<V<WordWithBits<N>>, WordWithBits<N>>>::new(value),
                input.p(),
                rep,
                shift_amount.p(),
            ) && shift_amount >= 0
                && shift_amount < 32
            {
                let mask = 1i32.wrapping_shl(shift_amount as u32) as u32;
                return OptionalBitfieldCheck_2::from_value(Self::new(
                    <V<Word> as New<V<WordWithBits<N>>, WordWithBits<N>>>::new(input),
                    mask,
                    mask,
                    eq(rep.base.base, WordRepresentation::word64().base.base),
                ));
            }
            return OptionalBitfieldCheck_2::from_value(Self::new(
                <V<Word> as New<V<WordWithBits<N>>, WordWithBits<N>>>::new(value),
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
    pub broker: Ptr<JSHeapBroker>,
    pub matcher: Ptr<OperationMatcher>,
    /// Only wasm needs NaNs to be deterministic.
    pub ensure_deterministic_nan: bool,
}

rt::derives!([Next: Copy] MachineOptimizationReducer<Next>, base: Next);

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
    pub unsafe fn construct(&self) {
        BranchEliminationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_constant(right_value.wrapping_neg(), rep),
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)),
                        );
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p())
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null())
                        && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .word_constant(0, rep),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .shift_left(
                            left,
                            <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<Word> = if self
                            .is_word32_converted_to_word64(V::from_v(left), Ptr::null())
                        {
                            V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>(left))
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(
                            V::from_v(left_ignore_extensions),
                            a.p(),
                            b.p(),
                            WordRepresentation::word32(),
                        ) && a.eq(b.base)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(
                        V::from_v(left),
                        x.p(),
                        ShiftOpKind::ShiftRightLogical,
                        rep,
                        shift.p(),
                    ) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base)
                            && shift < 32
                            && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32)
                            && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null())
                        {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p())
                            && shift.wrapping_add(inner_shift) < rep.bit_width() as i32
                            && right_value
                                <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .shift_right_logical(
                                    x,
                                    <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32),
                                    rep,
                                ),
                                right,
                                rep,
                            );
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                    )
                                    .word_constant(l, rep),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(x2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(y2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => {
                    return self
                        .reduce_signed_div::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>(
                            left,
                            right_value_signed,
                            rep,
                        );
                }
                WordBinopOpKind::UnsignedDiv => return self
                    .reduce_unsigned_div::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>(
                    left,
                    right_value,
                    rep,
                ),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(
                        right_value_signed,
                        any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut 1),
                            Ptr::to(&mut -1),
                        ),
                    ) {
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .shift_right_logical(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .shift_right_arithmetic(
                                left,
                                <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .word_add(left, m, rep),
                                rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                                )
                                .word_constant(right_value_signed.wrapping_sub(1) as usize, rep),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_mul(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .int_div(left, right, rep),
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
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_bitwise_and(
                            left,
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .word_constant(right_value.wrapping_sub(1), rep),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                        )
                        .word_mul(
                            right,
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .uint_div(left, right, rep),
                            rep,
                        ),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer, List1_2>(
            left, right, kind, rep,
        );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLateLoadEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
    }
}

impl<T: Copy, U: Copy>
    MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
{
    #[inline]
    pub unsafe fn destroy(&self) {
        BranchEliminationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::destroy(self);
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
    pub unsafe fn construct(&self) {
        BranchEliminationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_sub(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1AssemblerOpInterface>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1AssemblerOpInterface>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_add(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_add(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_add(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1AssemblerOpInterface>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1AssemblerOpInterface>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_sub(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_mul(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerMachineOptimizationReducerBranchEliminationReducer, List1AssemblerOpInterface>(left, right, kind, rep);
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerBranchEliminationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
    }
}

impl<T: Copy> MachineOptimizationReducer<EmitProjectionReducer<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        UniformReducerAdapter<T>: assembler::Destroy,
    {
        EmitProjectionReducer::<T>::destroy(self);
    }
}

impl
    MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::construct(self);
        self.m().broker = self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_constant(right_value.wrapping_neg(), rep),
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)),
                        );
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p())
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null())
                        && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word_constant(0, rep),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .shift_left(
                            left,
                            <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<Word> = if self
                            .is_word32_converted_to_word64(V::from_v(left), Ptr::null())
                        {
                            V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(left))
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(
                            V::from_v(left_ignore_extensions),
                            a.p(),
                            b.p(),
                            WordRepresentation::word32(),
                        ) && a.eq(b.base)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(
                        V::from_v(left),
                        x.p(),
                        ShiftOpKind::ShiftRightLogical,
                        rep,
                        shift.p(),
                    ) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base)
                            && shift < 32
                            && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32)
                            && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null())
                        {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p())
                            && shift.wrapping_add(inner_shift) < rep.bit_width() as i32
                            && right_value
                                <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .shift_right_logical(
                                    x,
                                    <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32),
                                    rep,
                                ),
                                right,
                                rep,
                            );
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word_constant(l, rep),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(x2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(y2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => {
                    return self
                        .reduce_signed_div::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
                            left,
                            right_value_signed,
                            rep,
                        );
                }
                WordBinopOpKind::UnsignedDiv => return self
                    .reduce_unsigned_div::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
                        left,
                        right_value,
                        rep,
                    ),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(
                        right_value_signed,
                        any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut 1),
                            Ptr::to(&mut -1),
                        ),
                    ) {
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .shift_right_logical(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .shift_right_arithmetic(
                                left,
                                <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word_add(left, m, rep),
                                rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word_constant(right_value_signed.wrapping_sub(1) as usize, rep),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_mul(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .int_div(left, right, rep),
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
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_bitwise_and(
                            left,
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word_constant(right_value.wrapping_sub(1), rep),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_mul(
                            right,
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .uint_div(left, right, rep),
                            rep,
                        ),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(
            left, right, kind, rep,
        );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_comparison_assembler(
        &self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer,
            >::reduce_comparison::<V<Any>, RegisterRepresentation>(
                self, left, right, kind, rep
            ));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return self.reduce_compare_equal::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>(left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(self.try_remove_word32_to_word64_conversion(V::cast(left)));
            right = V::<Any>::from_v(self.try_remove_word32_to_word64_conversion(V::cast(right)));
        }
        if left.eq(right.base)
            && !utils::eq(
                rep,
                any_of::<tuple_2<Ptr<RegisterRepresentation>, Ptr<RegisterRepresentation>>>::new(
                    Ptr::to(&mut RegisterRepresentation::float32()),
                    Ptr::to(&mut RegisterRepresentation::float64()),
                ),
            )
            && eq_3(
                kind,
                AnyOfComparisonOpKind::new(
                    Ptr::to(&mut ComparisonOpKind::UnsignedLessThanOrEqual),
                    Ptr::to(&mut ComparisonOpKind::SignedLessThanOrEqual),
                    Ptr::to(&mut ComparisonOpKind::UnsignedLessThan),
                    Ptr::to(&mut ComparisonOpKind::SignedLessThan),
                ),
            )
        {
            match kind {
                ComparisonOpKind::Equal => {
                    unreachable!();
                }
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(1);
                }
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(0);
                }
            }
        }
        // constant folding
        if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(right))
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq(
                        kind,
                        any_of::<tuple_2<Ptr<ComparisonOpKind>, Ptr<ComparisonOpKind>>>::new(
                            Ptr::to(&mut ComparisonOpKind::SignedLessThan),
                            Ptr::to(&mut ComparisonOpKind::SignedLessThanOrEqual),
                        ),
                    ) {
                        let mut _1: isize = 0;
                        let mut _2: isize = 0;
                        if self.matcher.match_integral_word_constant(left, WordRepresentation::with_rep(rep), _1.p())
                            && self.matcher.match_integral_word_constant(
                                right,
                                WordRepresentation::with_rep(rep),
                                _2.p(),
                            )
                        {
                            match kind {
                                ComparisonOpKind::SignedLessThan => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::SignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word32_constant_i32((_1 <= _2) as i32);
                                }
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
                        if self.matcher.match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            _1.p(),
                            Ptr::null(),
                        ) && self.matcher.match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            _2.p(),
                            Ptr::null(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                    )
                                    .word32_constant_i32((_1 <= _2) as i32);
                                }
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
                    if self.matcher.match_float32_constant(left, _1.p())
                        && self.matcher.match_float32_constant(right, _2.p())
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word32_constant_i32((_1 <= _2) as i32);
                            }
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
                    if self.matcher.match_float64_constant(left, _1.p())
                        && self.matcher.match_float64_constant(right, _2.p())
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                                )
                                .word32_constant_i32((_1 <= _2) as i32);
                            }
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
            && self.is_float32_converted_to_float64(left)
            && self.is_float32_converted_to_float64(right)
        {
            return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).comparison(self.undo_float32_to_float64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(V::cast(left)).base, self.undo_float32_to_float64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(V::cast(right)).base, kind, RegisterRepresentation::float32());
        }
        if rep.is_word() {
            let rep_w = WordRepresentation::with_rep(rep);
            if matches!(kind, ComparisonOpKind::UnsignedLessThanOrEqual) {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(left, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(1);
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(1);
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .equal(
                        left,
                        V::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                            )
                            .word_constant(0, rep_w),
                        ),
                        rep_w.base,
                    );
                }
            }
            if matches!(kind, ComparisonOpKind::UnsignedLessThan) {
                // x < 0  =>  false
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(0);
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(left, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(0);
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(left, x.p(), rep_w, _1.p())
                && self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(right, y.p(), rep_w, _2.p())
                && _1 == _2
            {
                return rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                )
                .comparison(x.base, y.base, kind, rep_w.base);
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: isize = 0;
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(left, x.p(), rep_w, _1.p())
                && self.matcher.match_integral_word_constant(right, rep_w, _2.p())
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if self.matcher.get(V::<AnyOrNone>::from_v_any(left)).saturated_use_count.is(0) {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .comparison(
                        x.base,
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_constant(unsigned(_2).wrapping_shl(_1 as u32), rep_w)
                        .base,
                        kind,
                        rep_w.base,
                    );
                }
            }
            // k2 </<= (x >> k1)  =>  (k2 << k1) </<= x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(right, x.p(), rep_w, _1.p())
                && self.matcher.match_integral_word_constant(left, rep_w, _2.p())
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if self.matcher.get(V::<AnyOrNone>::from_v_any(right)).saturated_use_count.is(0) {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .comparison(
                        rt::base_after!(
                            self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                        )
                        .word_constant(unsigned(_2).wrapping_shl(_1 as u32), rep_w)
                        .base,
                        x.base,
                        kind,
                        rep_w.base,
                    );
                }
            }
            // Map 64bit to 32bit comparisons.
            if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                let mut left_sign_extended = optional_2::<bool>::new();
                let mut right_sign_extended = optional_2::<bool>::new();
                if self.is_word32_converted_to_word64(left, left_sign_extended.p())
                    && self.is_word32_converted_to_word64(right, right_sign_extended.p())
                {
                    if ne_value_bool(left_sign_extended.p(), Ptr::to(&mut true))
                        && ne_value_bool(right_sign_extended.p(), Ptr::to(&mut true))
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
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).comparison(self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(left))).base, self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(right))).base, set_signed(kind, false), WordRepresentation::word32().base);
                    } else if ne_value_bool(left_sign_extended.p(), Ptr::to(&mut false))
                        && ne_value_bool(right_sign_extended.p(), Ptr::to(&mut false))
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer).comparison(self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(left))).base, self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(right))).base, kind, WordRepresentation::word32().base);
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_comparison::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>::reduce_simd256_extract128_lane(self, input, lane))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::construct(
            self,
        );
        self.m().broker = self.asm::<AssemblerIfElseCascadeToSwitchReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
            AssemblerData,
            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan = self.asm::<AssemblerIfElseCascadeToSwitchReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerIfElseCascadeToSwitchReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_constant(right_value.wrapping_neg(), rep),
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)),
                        );
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p())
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null())
                        && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word_constant(0, rep),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .shift_left(
                            left,
                            <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<Word> = if self
                            .is_word32_converted_to_word64(V::from_v(left), Ptr::null())
                        {
                            V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(left))
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(
                            V::from_v(left_ignore_extensions),
                            a.p(),
                            b.p(),
                            WordRepresentation::word32(),
                        ) && a.eq(b.base)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word_constant(1, rep);
                        } else if self.asm::<AssemblerIfElseCascadeToSwitchReducer>().get(left.base).is_op_mask_t::<{
                            OP_MASK_T_MASK_1095216660735
                        }, {
                            OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE
                        }>(
                        ) {
                            return rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(
                        V::from_v(left),
                        x.p(),
                        ShiftOpKind::ShiftRightLogical,
                        rep,
                        shift.p(),
                    ) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base)
                            && shift < 32
                            && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32)
                            && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null())
                        {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerIfElseCascadeToSwitchReducer>(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerIfElseCascadeToSwitchReducer>(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerIfElseCascadeToSwitchReducer>(), AssemblerData, AssemblerOpInterfaceIfElseCascadeToSwitchReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p())
                            && shift.wrapping_add(inner_shift) < rep.bit_width() as i32
                            && right_value
                                <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .shift_right_logical(
                                    x,
                                    <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32),
                                    rep,
                                ),
                                right,
                                rep,
                            );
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    rt::base_after!(
                                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .word_constant(l, rep),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(x2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(y2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => {
                    return self.reduce_signed_div::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(
                        left,
                        right_value_signed,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return self.reduce_unsigned_div::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(
                        left,
                        right_value,
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(
                        right_value_signed,
                        any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut 1),
                            Ptr::to(&mut -1),
                        ),
                    ) {
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .shift_right_logical(
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .shift_right_arithmetic(
                                left,
                                <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_add(left, m, rep),
                                rt::base_after!(
                                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                                )
                                .word_constant(right_value_signed.wrapping_sub(1) as usize, rep),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_mul(
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .int_div(left, right, rep),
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
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_bitwise_and(
                            left,
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .word_constant(right_value.wrapping_sub(1), rep),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                        )
                        .word_mul(
                            right,
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .uint_div(left, right, rep),
                            rep,
                        ),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                AssemblerData,
                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerIfElseCascadeToSwitchReducer, List1_2>(left, right, kind, rep);
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerIfElseCascadeToSwitchReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerIfElseCascadeToSwitchReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceIfElseCascadeToSwitchReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>::reduce_simd256_extract128_lane(self, input, lane))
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
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_sub(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1AssemblerOpInterface>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1AssemblerOpInterface>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_add(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_add(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_add(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1AssemblerOpInterface>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1AssemblerOpInterface>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_sub(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_mul(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self
            .try_reduce_to_ror::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer, List1AssemblerOpInterface>(
                left, right, kind, rep,
            );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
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
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1AssemblerOpInterface>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1AssemblerOpInterface>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1AssemblerOpInterface>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1AssemblerOpInterface>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_mul(rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer, List1AssemblerOpInterface>(left, right, kind, rep);
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateLoadEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
    }
}

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>::construct(self);
        self.m().broker = self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1AssemblerOpInterface>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1AssemblerOpInterface>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1AssemblerOpInterface>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1AssemblerOpInterface>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_mul(rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self
            .try_reduce_to_ror::<AssemblerLoopPeelingReducerMachineOptimizationReducer, List1AssemblerOpInterface>(
                left, right, kind, rep,
            );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopPeelingReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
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
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_sub(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_add(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_add(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_add(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_sub(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_mul(rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(), AssemblerData, AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self
            .try_reduce_to_ror::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer, List1ValueNumberingReducer>(
                left, right, kind, rep,
            );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLoopStackCheckElisionReducerLoopUnrollingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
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
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_constant(right_value.wrapping_neg(), rep),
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)),
                        );
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p())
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null())
                        && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .word_constant(0, rep),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .shift_left(
                            left,
                            <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<Word> = if self
                            .is_word32_converted_to_word64(V::from_v(left), Ptr::null())
                        {
                            V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>(left))
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(
                            V::from_v(left_ignore_extensions),
                            a.p(),
                            b.p(),
                            WordRepresentation::word32(),
                        ) && a.eq(b.base)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(
                        V::from_v(left),
                        x.p(),
                        ShiftOpKind::ShiftRightLogical,
                        rep,
                        shift.p(),
                    ) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base)
                            && shift < 32
                            && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32)
                            && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null())
                        {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p())
                            && shift.wrapping_add(inner_shift) < rep.bit_width() as i32
                            && right_value
                                <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .shift_right_logical(
                                    x,
                                    <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32),
                                    rep,
                                ),
                                right,
                                rep,
                            );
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                    )
                                    .word_constant(l, rep),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(x2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(y2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self
                    .reduce_signed_div::<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>(
                        left,
                        right_value_signed,
                        rep,
                    ),
                WordBinopOpKind::UnsignedDiv => return self
                    .reduce_unsigned_div::<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>(
                        left,
                        right_value,
                        rep,
                    ),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(
                        right_value_signed,
                        any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut 1),
                            Ptr::to(&mut -1),
                        ),
                    ) {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .shift_right_logical(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .shift_right_arithmetic(
                                left,
                                <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .word_add(left, m, rep),
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                                )
                                .word_constant(right_value_signed.wrapping_sub(1) as usize, rep),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_mul(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .int_div(left, right, rep),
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
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_bitwise_and(
                            left,
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .word_constant(right_value.wrapping_sub(1), rep),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                        )
                        .word_mul(
                            right,
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .uint_div(left, right, rep),
                            rep,
                        ),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerMachineOptimizationReducerValueNumberingReducer, List1ReducerBase>(
            left, right, kind, rep,
        );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerValueNumberingReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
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
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
            AssemblerData,
            AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_sub(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_add(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_add(x, rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_add(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_add(x, rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_add(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_sub(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_mul(rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(), AssemblerData, AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self
            .try_reduce_to_ror::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(
                left, right, kind, rep,
            );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_assembler(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::reduce_deoptimize_if::<V<Word32>, V<EagerFrameState>>(
                self,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(condition));
        if decision.to_bool() {
            if *decision.deref_mut() != negated {
                rt::base_after!(
                    self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                )
                .deoptimize(frame_state, parameters);
            }
            // `DeoptimizeIf` doesn't produce a value.
            return V::invalid();
        }
        let new_condition = self.reduce_branch_condition::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer, List1MachineLoweringReducer>(condition, negated.p());
        if new_condition.to_bool() {
            rt::base_after!(
                self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                AssemblerData,
                MachineLoweringReducer<
                    FastApiCallLoweringReducer<VariableReducerMachineOptimizationReducerSelectLoweringReducer>,
                >
            )
            .reduce_deoptimize_if(*new_condition.value_mut(), frame_state, negated, parameters)
        } else {
            V::<None_>::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
            >::reduce_deoptimize_if::<V<Word32>, V<EagerFrameState>>(
                self, condition, frame_state, negated, parameters
            ))
        }
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerWasmLoweringReducerStringEscapeAnalysisReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
    }
}

impl
    MachineOptimizationReducer<
        MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        MemoryOptimizationReducer::<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>::construct(self);
        self.m().broker = self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_mul(rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self
            .try_reduce_to_ror::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>(
                left, right, kind, rep,
            );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerMemoryOptimizationReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
    }
}

impl<T: Copy> MachineOptimizationReducer<MemoryOptimizationReducer<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MemoryOptimizationReducer<T>: Destroy,
    {
        <MemoryOptimizationReducer<T> as Destroy>::destroy(self);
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
    pub unsafe fn construct(&self) {
        MemoryOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >,
        >::construct(self);
        self.m().broker = self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1 && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p()) && k == -1 {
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null()) && (_1 | _2) == rep.max_unsigned_value() {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(V::from_v(left), x.p(), ShiftOpKind::ShiftRightLogical, rep, shift.p()) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base) && shift < 32 && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32) && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null()) {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0;  // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_mul(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer).uint_div(left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>(left, right, kind, rep);
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<
            ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>,
        >::reduce_simd256_extract128_lane(self, input, lane))
    }
}

pub type MachineOptimizationReducerGraphEmitter = MachineOptimizationReducer<
    VariableReducer<
        RequiredOptimizationReducer<
            EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
        >,
    >,
>;

impl MachineOptimizationReducerGraphEmitter {
    #[inline]
    pub unsafe fn construct(&self) {
        VariableReducer::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >::construct_stack_bottom_required_optimization_reducer(self);
        self.m().broker = self.asm::<AssemblerTurbolevEarlyLoweringReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
            AssemblerData,
            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan = self.asm::<AssemblerTurbolevEarlyLoweringReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        VariableReducer::<
            RequiredOptimizationReducer<
                EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>,
            >,
        >::destroy(self);
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>,
            >::reduce_word_binop::<V<Word>>(self, left, right, kind, rep));
        }
        // DCHECK_EQ(rep, any_of(WordRepresentation::word32(), WordRepresentation::word64()));
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_word_binop(right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, _1.p(), Ptr::null())
            && self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, _2.p(), Ptr::null())
        {
            match kind {
                WordBinopOpKind::Add => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let right_bitfield = BitfieldCheck::detect(
                self.matcher,
                self.asm::<AssemblerTurbolevEarlyLoweringReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word32_bitwise_and(
                                        ConstOrV::from_v(V::<Word32>::cast(source)),
                                        <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().mask),
                                    ),
                                ),
                                <ConstOrV<Word32, u32>>::new(combined_bitfield.arrow_mut().masked_value),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(right), rep, right_value.p(), Ptr::null()) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && self.matcher.match_word_binop_word(
                    V::from_v(left),
                    ValueMatchWord::new(a.p()),
                    ValueMatchWord::new(_1.p()),
                    OptionMatch::from_value(kind),
                    OptionMatch::from_value(rep),
                )
                && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if self.matcher.get(V::from_v(left)).saturated_use_count.is(0) {
                    return self.reduce_word_binop(a, self.reduce_word_binop(_1, _2, kind, rep), kind, rep);
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return self.reduce_word_binop(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_constant(right_value.wrapping_neg(), rep),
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
                    if right_value == 1 && self.is_bit(left) {
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)),
                        );
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && self.matcher.match_bitwise_xor(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant(V::from_v(y), rep, k.p())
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
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep)
                        && self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, _1.p(), Ptr::null())
                        && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word_constant(0, rep),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .shift_left(
                            left,
                            <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<Word> = if self
                            .is_word32_converted_to_word64(V::from_v(left), Ptr::null())
                        {
                            V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>(left))
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(
                            V::from_v(left_ignore_extensions),
                            a.p(),
                            b.p(),
                            WordRepresentation::word32(),
                        ) && a.eq(b.base)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word_constant(1, rep);
                        } else if self.asm::<AssemblerTurbolevEarlyLoweringReducer>().get(left.base).is_op_mask_t::<{
                            OP_MASK_T_MASK_1095216660735
                        }, {
                            OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE
                        }>(
                        ) {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word_constant(0, rep);
                        }
                    }
                    let mut x = V::<Word>::new();
                    let mut shift: i32 = 0;
                    let mut inner_shift: i32 = 0;
                    if self.matcher.match_constant_shift_shift_op_kind(
                        V::from_v(left),
                        x.p(),
                        ShiftOpKind::ShiftRightLogical,
                        rep,
                        shift.p(),
                    ) {
                        // (x >>> K) & M  =>  x >>> K  if M has all the bits that are
                        // left.
                        let left_bits = rep.max_unsigned_value().wrapping_shr(shift as u32);
                        if (right_value & left_bits) == left_bits {
                            return left;
                        }
                        // A bit field of a word that was extended to 64 bits:
                        // (extend(x) >>> K) & M  =>  zero-extend((x >>> K) & M)
                        if eq(rep.base.base, WordRepresentation::word64().base.base)
                            && shift < 32
                            && right_value <= (MAX_UINT32 as usize).wrapping_shr(shift as u32)
                            && self.is_word32_converted_to_word64(V::from_v(x), Ptr::null())
                        {
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerTurbolevEarlyLoweringReducer>(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerTurbolevEarlyLoweringReducer>(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerTurbolevEarlyLoweringReducer>(), AssemblerData, AssemblerOpInterfaceTurbolevEarlyLoweringReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p())
                            && shift.wrapping_add(inner_shift) < rep.bit_width() as i32
                            && right_value
                                <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32)
                        {
                            return rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .shift_right_logical(
                                    x,
                                    <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32),
                                    rep,
                                ),
                                right,
                                rep,
                            );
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if self.matcher.match_constant_left_shift(V::from_v(left), x.p(), rep, l.p()) && l >= k_2 {
                            return left;
                        }
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left), x.p(), y.p(), rep) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word_constant(l, rep),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(x2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep)
                                && self.matcher.match_integral_word_constant_usize(
                                    V::from_v(y2),
                                    rep,
                                    l.p(),
                                    Ptr::null(),
                                )
                                && (l & mask) == l
                            {
                                return rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word_bitwise_and(y, right, rep),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    y,
                                    rep,
                                );
                            }
                        } else if self.matcher.match_word_mul(V::from_v(left), x.p(), y.p(), rep) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if self.matcher.match_integral_word_constant_usize(V::from_v(y), rep, l.p(), Ptr::null())
                                && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => {
                    return self
                        .reduce_signed_div::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>(
                            left,
                            right_value_signed,
                            rep,
                        );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return self
                        .reduce_unsigned_div::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>(
                            left,
                            right_value,
                            rep,
                        );
                }
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(
                        right_value_signed,
                        any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(
                            Ptr::to(&mut 0),
                            Ptr::to(&mut 1),
                            Ptr::to(&mut -1),
                        ),
                    ) {
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_constant(0, rep);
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
                        let bits = rep.bit_width() as u32;
                        let n = which_power_of_two_isize(right_value_signed) as u32;
                        let m = rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .shift_right_logical(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .shift_right_arithmetic(
                                left,
                                <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word_add(left, m, rep),
                                rt::base_after!(
                                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                                )
                                .word_constant(right_value_signed.wrapping_sub(1) as usize, rep),
                                rep,
                            ),
                            m,
                            rep,
                        );
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_mul(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .int_div(left, right, rep),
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
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_bitwise_and(
                            left,
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .word_constant(right_value.wrapping_sub(1), rep),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                        )
                        .word_mul(
                            right,
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .uint_div(left, right, rep),
                            rep,
                        ),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(left), zero.p(), x.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                y = right;
                return rt::base_after!(
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                )
                .word_sub(x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if self.matcher.match_zero(V::from_v(left))
            && eq_3(
                kind,
                AnyOfWordBinopOpKind::new(
                    Ptr::to(&mut WordBinopOpKind::SignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedDiv),
                    Ptr::to(&mut WordBinopOpKind::UnsignedMod),
                    Ptr::to(&mut WordBinopOpKind::SignedMod),
                ),
            )
        {
            return rt::base_after!(
                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                AssemblerData,
                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
            )
            .word_constant(0, rep);
        }
        if left.eq(right.base) {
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
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerTurbolevEarlyLoweringReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceTurbolevEarlyLoweringReducer
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>(
            left, right, kind, rep,
        );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>::reduce_word_binop::<V<Word>>(self, left, right, kind, rep))
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

impl<T: Copy, U: Copy> late_escape_analysis_reducer::Destroy
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
{
    #[inline(always)]
    unsafe fn destroy(&self) {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::destroy(self)
    }
}

rt::forward!(MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>> as Construct: construct(&self) = Self::construct);

impl<T: Copy> late_escape_analysis_reducer::Destroy for MachineOptimizationReducer<EmitProjectionReducer<T>>
where
    UniformReducerAdapter<T>: assembler::Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { MachineOptimizationReducer::<EmitProjectionReducer<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as Construct: construct(&self) = Self::construct);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>> as Construct: construct(&self) = Self::construct);

impl<T: Copy> late_escape_analysis_reducer::Destroy for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    MemoryOptimizationReducer<T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::destroy(self) }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as Construct: construct(&self) = Self::construct);

impl<Next: Copy> MachineOptimizationReducer<Next> {
    #[inline]
    pub unsafe fn asm<T: Copy>(&self) -> Ptr<T> { self.p().cast::<u8>().sub(size_of::<AssemblerData>()).cast() }

    // TODO(mslekova): Implement ReduceSelect and ReducePhi,
    // by reducing `(f > 0) ? f : -f` to `fabs(f)`.

    #[inline]
    pub unsafe fn reduce_change<T: Copy, U: Copy, V: Copy>(
        &self,
        mut input: index::V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> index::V<Untagged>
    where
        EmitProjectionReducer<T>: ReduceOperationWith5ArgsUntagged<ReduceChangeContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64> + ReduceIfReachableConstant<usize>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p().cast::<UniformReducerAdapter<T>>().reduce_change_untagged(input, kind, assumption, from, to),
            );
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input =
                index::V::<Untagged>::from_v(self.try_remove_word32_to_word64_conversion(
                    index::V::from_v_word64_word_with_bits(index::V::cast(input)),
                ));
        }
        let mut value: usize = 0;
        if from.is_word()
            && self.matcher.match_integral_word_constant_usize(
                index::V::from_v_untagged(input),
                WordRepresentation::with_rep(from),
                value.p(),
                Ptr::null(),
            )
        {
            match multi_2::<
                _,
                _,
                _,
                MultiSwitch<RegisterRepresentation>,
                { MultiSwitchIntegral::<ChangeOpKind, 16>::MAX_VALUE },
                MultiSwitchIntegral<ChangeOpKind, 16>,
            >(kind, from, to)
            {
                139 => {
                    return index::V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word64_constant_isize(value as i32 as isize),
                    );
                }
                138 => {
                    return index::V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word64_constant(value as u32 as usize),
                    );
                }
                269 => {
                    return index::V::from_v_float32(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float32_constant(Float32::from_bits(value as u32)),
                    );
                }
                413 => {
                    return index::V::from_v_float64(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float64_constant(Float64::from_bits(value)),
                    );
                }
                390 => {
                    return index::V::from_v_float64(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float64_constant_f64(value as i32 as f64),
                    );
                }
                406 => {
                    return index::V::from_v_float64(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float64_constant_f64(value as isize as f64),
                    );
                }
                391 => {
                    return index::V::from_v_float64(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float64_constant_f64(value as u32 as f64),
                    );
                }
                28 => {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant(value as u32),
                    );
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && self.matcher.match_float32_constant_float32(index::V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return index::V::from_v_float64(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_constant_f64(value.get_scalar() as f64),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return index::V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word32_constant(value.get_bits()),
                );
            }
        }
        let mut value = Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && self.matcher.match_float64_constant_float64(index::V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return index::V::from_v_float32(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float32_constant_f32(double_to_float32_no_inline(value.get_scalar())),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return index::V::from_v_word64_word_with_bits(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word64_constant(bit_cast::<usize, _>(value.p())),
                );
            }
            if matches!(kind, ChangeOpKind::SignedFloatTruncateOverflowToMin) {
                let truncated: f64 = rt::math::trunc(value.get_scalar());
                if eq(to.base, WordRepresentation::word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= MAX_DOUBLE_REPRESENTABLE_INT64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return index::V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word64_constant_isize(result),
                    );
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(result),
                    );
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return index::V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word32_constant_i32(double_to_int32_no_inline(value.get_scalar())),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return index::V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word32_constant((value.get_bits() >> 32) as u32),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return index::V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word32_constant(value.get_bits() as u32),
                );
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && self.matcher.match_float32_constant(index::V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return index::V::from_v_float64(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_constant_f64(value as f64),
                );
            }
        }
        let input_op = self.matcher.get(index::V::from_v_untagged(input));
        let change_op = input_op.try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>();
        if !change_op.is_null() {
            if eq(change_op.from.base, to.base)
                && eq(change_op.to.base, from.base)
                && change_op.is_reversible_by(kind, SIGNALLING_NAN_POSSIBLE)
            {
                return change_op.input::<Untagged>();
            }
        }
        index::V::from_op_index(
            self.p().cast::<UniformReducerAdapter<T>>().reduce_change_untagged(input, kind, assumption, from, to),
        )
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64<T: Copy, U: Copy, V: Copy>(
        &self,
        hi_word32: index::V<Word32>,
        lo_word32: index::V<Word32>,
    ) -> index::V<index::Float64>
    where
        EmitProjectionReducer<T>:
            ReduceOperationWith2Args<index::V<Word32>, ReduceBitcastWord32PairToFloat64Continuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<Float64>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<T>>()
                    .reduce_bitcast_word32_pair_to_float64::<index::V<Word32>>(hi_word32, lo_word32),
            );
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if self.matcher.match_integral_word32_constant(index::V::from_v_word32_word_with_bits(hi_word32), hi.p())
            && self.matcher.match_integral_word32_constant(index::V::from_v_word32_word_with_bits(lo_word32), lo.p())
        {
            return rt::base_after!(
                self.asm::<U>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            )
            .float64_constant_f64(bit_cast::<f64, _>(Ptr::to(&mut (((hi as usize) << 32) | lo as usize))));
        }
        index::V::from_op_index(
            self.p()
                .cast::<UniformReducerAdapter<T>>()
                .reduce_bitcast_word32_pair_to_float64::<index::V<Word32>>(hi_word32, lo_word32),
        )
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast<T: Copy, U: Copy, V: Copy>(
        &self,
        input: index::V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> index::V<Any>
    where
        EmitProjectionReducer<T>:
            ReduceOperationWith4ArgsRegisterRepresentation<index::V<Any>, ReduceTaggedBitcastContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableConstant<TaggedSmi>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<T>>()
                    .reduce_tagged_bitcast::<index::V<Any>>(input, from, to, kind),
            );
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast =
            self.matcher.try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(index::V::<
                AnyOrNone,
            >::from_v_any(
                input
            ));
        if !input_bitcast.is_null() {
            if eq_register_representation(
                all_of::new(input_bitcast.to.p(), from.p()),
                RegisterRepresentation::word_ptr(),
            ) && eq_register_representation(
                all_of::new(input_bitcast.from.p(), to.p()),
                RegisterRepresentation::tagged(),
            ) {
                return index::V::from_op_index(input_bitcast.input());
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast =
            self.matcher.try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(index::V::<
                AnyOrNone,
            >::from_v_any(
                input
            ));
        if !input_bitcast.is_null()
            && to.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!(input_bitcast.kind, TaggedBitcastOpKind::Smi))
        {
            if eq(input_bitcast.from.base, to.base) {
                return index::V::from_op_index(input_bitcast.input());
            }
            if eq(input_bitcast.from.base, RegisterRepresentation::word32().base) {
                // DCHECK_EQ(to, RegisterRepresentation::word64());
                return index::V::from_v_word64_word_with_bits(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .change_uint32_to_uint64(ConstOrV::from_op_index(input_bitcast.input())),
                );
            }
            // DCHECK(input_bitcast->from == RegisterRepresentation::word64() && to == RegisterRepresentation::word32());
            return index::V::from_v_word32_word_with_bits(
                rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .truncate_word64_to_word32(ConstOrV::from_op_index(input_bitcast.input())),
            );
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.is_word() {
            let cst = self
                .matcher
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(index::V::<AnyOrNone>::from_v_any(input));
            if !cst.is_null() {
                if matches!(cst.kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return index::V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word64_constant(cst.integral()),
                        );
                    } else {
                        // DCHECK_EQ(to, RegisterRepresentation::word32());
                        return index::V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word32_constant(cst.integral() as u32),
                        );
                    }
                }
            }
        }
        let cst =
            self.matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(index::V::<AnyOrNone>::from_v_any(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if cst.is_integral() && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(cst.integral() as u32) {
                    return index::V::from_v_smi(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .smi_constant(TaggedSmi::with_ptr(cst.integral())),
                    );
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!(cst.kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant(cst.smi().ptr() as u32),
                    );
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return index::V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word64_constant(cst.smi().ptr()),
                    );
                }
            }
        }
        index::V::from_op_index(
            self.p().cast::<UniformReducerAdapter<T>>().reduce_tagged_bitcast::<index::V<Any>>(input, from, to, kind),
        )
    }

    #[inline]
    pub unsafe fn reduce_float_unary<T: Copy, U: Copy, V: Copy>(
        &self,
        input: index::V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float>
    where
        EmitProjectionReducer<T>: ReduceOperationWith3Args<index::V<Float>, ReduceFloatUnaryContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
            ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p().cast::<UniformReducerAdapter<T>>().reduce_float_unary::<index::V<Float>>(input, kind, rep),
            );
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && self.matcher.match_float32_constant(index::V::from_v_float(input), f32_k.p())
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
                return index::V::from_v_float32(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float32_constant_f32(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return index::V::from_v_float32(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && self.matcher.match_float64_constant(index::V::from_v_float(input), f64_k.p())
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
                    return index::V::from_v_float64(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float64_constant_f64(result),
                    );
                }
                if !self.ensure_deterministic_nan {
                    return index::V::from_v_float64(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float64_constant_f64(f64::NAN),
                    );
                }
            }
        }
        if matches!(kind, FloatUnaryOpKind::SilenceNaN) && self.is_never_signalling_nan(input) {
            return input;
        }
        index::V::from_op_index(
            self.p().cast::<UniformReducerAdapter<T>>().reduce_float_unary::<index::V<Float>>(input, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_unary<T: Copy, U: Copy, V: Copy>(
        &self,
        mut input: index::V<Word>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        EmitProjectionReducer<T>:
            ReduceOperationWith3ArgsWordUnaryOpKind<index::V<Word>, ReduceWordUnaryContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<usize>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p().cast::<UniformReducerAdapter<T>>().reduce_word_unary::<index::V<Word>>(input, kind, rep),
            );
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = self.try_remove_word32_to_word64_conversion(input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && self.matcher.match_integral_word32_constant(index::V::from_v(input), w32_k.p())
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant(reverse_bytes_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::CountLeadingZeros => {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant(count_leading_zeros_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::CountTrailingZeros => {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant(count_trailing_zeros_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::PopCount => {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant(count_population_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::SignExtend8 => {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(w32_k as i8 as i32),
                    );
                }
                WordUnaryOpKind::SignExtend16 => {
                    return index::V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(w32_k as i16 as i32),
                    );
                }
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && self.matcher.match_integral_word64_constant(index::V::from_v(input), w64_k.p())
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return index::V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word64_constant(reverse_bytes_usize(w64_k)),
                        );
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return index::V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word64_constant(count_leading_zeros_usize(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return index::V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word64_constant(count_trailing_zeros(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::PopCount => {
                        return index::V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word64_constant(count_population_usize(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::SignExtend8 => {
                        return index::V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word64_constant_isize(w64_k as i8 as isize),
                        );
                    }
                    WordUnaryOpKind::SignExtend16 => {
                        return index::V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word64_constant_isize(w64_k as i16 as isize),
                        );
                    }
                }
            }
        }
        index::V::from_op_index(
            self.p().cast::<UniformReducerAdapter<T>>().reduce_word_unary::<index::V<Word>>(input, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_float_binop<T: Copy, U: Copy, V: Copy, W: Copy>(
        &self,
        lhs: index::V<Float>,
        rhs: index::V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float>
    where
        EmitProjectionReducer<T>: ReduceOperationWith4Args<index::V<Float>, ReduceFloatBinopContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<Float32>
            + ReduceIfReachableConstant<Float64>
            + ReduceIfReachableFloatBinopFloat
            + ReduceIfReachableFloatUnaryFloat
            + ControlFlowHelperBindIf<U, V>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ControlFlowHelperFinishIfBlock<U, V>
            + ControlFlowHelperBindElse<U, V>
            + ControlFlowHelperEndIf<U, V>,
        VariableReducer<W>: SetVariable,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p().cast::<UniformReducerAdapter<T>>().reduce_float_binop::<index::V<Float>>(lhs, rhs, kind, rep),
            );
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v_float(lhs))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v_float(rhs))
            && !self.ensure_deterministic_nan
        {
            return self.reduce_float_binop::<T, U, V, W>(rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && self.matcher.match_float32_constant(index::V::from_v_float(lhs), _1.p())
            && self.matcher.match_float32_constant(index::V::from_v_float(rhs), _2.p())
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
                return index::V::from_v_float32(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float32_constant_f32(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return index::V::from_v_float32(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && self.matcher.match_float64_constant(index::V::from_v_float(lhs), _1.p())
            && self.matcher.match_float64_constant(index::V::from_v_float(rhs), _2.p())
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
                return index::V::from_v_float64(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_constant_f64(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return index::V::from_v_float64(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_constant_f64(f64::NAN),
                );
            }
        }
        // All NaN folding is disabled for Wasm; architectures disagree on which
        // input to take in case both are NaN, sometimes it even depends on the
        // exact NaN which one is propagated as the result.
        // Even though the Wasm spec allows propagating any NaN input, we want
        // determinism here for differential fuzzing across compilers.
        if !self.ensure_deterministic_nan {
            // NaN <op> rhs  =>  NaN (except for Kind::Power).
            // lhs <op> NaN  =>  NaN.
            let mut nan = Float32::new();
            if (self.matcher.match_float32_constant_float32(index::V::from_v_float(lhs), nan.p())
                && nan.is_nan()
                && !matches!(kind, FloatBinopOpKind::Power))
                || (self.matcher.match_float32_constant_float32(index::V::from_v_float(rhs), nan.p()) && nan.is_nan())
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return index::V::from_v_float32(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if (self.matcher.match_float64_constant_float64(index::V::from_v_float(lhs), nan.p())
                && nan.is_nan()
                && !matches!(kind, FloatBinopOpKind::Power))
                || (self.matcher.match_float64_constant_float64(index::V::from_v_float(rhs), nan.p()) && nan.is_nan())
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return index::V::from_v_float64(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float64_constant_f64(f64::NAN),
                );
            }
        }
        if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v_float(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(index::V::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if self.matcher.match_float_f64(index::V::from_v_float(rhs), 2.0) {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float_add(lhs, lhs, rep);
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(index::V::from_v_float(rhs), -1.0) {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float_negate(lhs, rep);
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(index::V::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(index::V::from_v_float(rhs), -1.0) {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float_negate(lhs, rep);
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if self.matcher.match_float32_constant(index::V::from_v_float(rhs), k.p())
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .float_mul(
                                lhs,
                                index::V::from_op_index(
                                    rt::base_after!(
                                        self.asm::<U>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                    )
                                    .float_constant(recip as f64, rep),
                                ),
                                rep,
                            );
                        }
                    }
                } else {
                    // DCHECK_EQ(rep, FloatRepresentation::Float64());
                    let mut k = 0.0f64;
                    if self.matcher.match_float64_constant(index::V::from_v_float(rhs), k.p())
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .float_mul(
                                lhs,
                                index::V::from_op_index(
                                    rt::base_after!(
                                        self.asm::<U>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                    )
                                    .float_constant(recip, rep),
                                ),
                                rep,
                            );
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if self.matcher.match_float_f64(index::V::from_v_float(rhs), 0.0) {
                    return index::V::from_op_index(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float_constant(f64::NAN, rep),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(index::V::from_v_float(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(index::V::from_v_float(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if self.matcher.match_float_f64(index::V::from_v_float(rhs), 0.0)
                    || self.matcher.match_float_f64(index::V::from_v_float(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return index::V::from_op_index(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .float_constant(1.0, rep),
                    );
                }
                if self.matcher.match_float_f64(index::V::from_v_float(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .float_mul(lhs, lhs, rep);
                }
                if self.matcher.match_float_f64(index::V::from_v_float(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = rt::base_after!(self.asm::<U>(), AssemblerData, VariableReducer<W>)
                        .new_loop_invariant_variable(rep.base.base);
                    {
                        let mut state =
                            rt::room::<ControlFlowHelperIfState<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>();
                        if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ControlFlowHelperBindIf<U, V>>::control_flow_helper_bind_if(&rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>), ConditionWithHint::new_op_index(rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>).float_less_than_or_equal(lhs.base, rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>).float_constant(-f64::INFINITY, rep), rep.base), BranchHint::False), state.p()) {
                            <VariableReducer<W> as SetVariable>::set_variable(&rt::base_after!(self.asm::<U>(), AssemblerData, VariableReducer<W>), result, rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>).float_constant(f64::INFINITY, rep));
                            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ControlFlowHelperFinishIfBlock<U, V>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>), state.p());
                        }
                        if <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ControlFlowHelperBindElse<U, V>>::control_flow_helper_bind_else(&rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>), state.p()) {
                            <VariableReducer<W> as SetVariable>::set_variable(&rt::base_after!(self.asm::<U>(), AssemblerData, VariableReducer<W>), result, rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>).float_sqrt(rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>).float_add(lhs, index::V::from_op_index(rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>).float_constant(0.0, rep)), rep), rep).base);
                            <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ControlFlowHelperFinishIfBlock<U, V>>::control_flow_helper_finish_if_block(&rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>), state.p());
                        }
                        <AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>> as ControlFlowHelperEndIf<U, V>>::control_flow_helper_end_if(&rt::base_after!(self.asm::<U>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>), state.p());
                    }
                    return index::V::from_op_index(
                        rt::base_after!(self.asm::<U>(), AssemblerData, VariableReducer<W>).get_variable(result),
                    );
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && self.matcher.match_float_f64(index::V::from_v_float(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = index::V::<Float>::new();
            let mut b = index::V::<Float>::new();
            let mut c = index::V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && self.matcher.match_float_round_down(index::V::from_v_float(rhs), a.p(), rep)
                && self.matcher.match_float_sub(index::V::from_v_float(a), b.p(), c.p(), rep)
                && self.matcher.match_float_f64(index::V::from_v_float(b), -0.0)
            {
                return rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .float_round_up(c, rep);
            }
            // -0.0 - rhs  =>  -rhs
            return rt::base_after!(
                self.asm::<U>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            )
            .float_negate(rhs, rep);
        }
        index::V::from_op_index(
            self.p().cast::<UniformReducerAdapter<T>>().reduce_float_binop::<index::V<Float>>(lhs, rhs, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn try_match_heap_object(&self, idx: V<Any>, depth: i32) -> bool {
        let max_depth: i32 = 2;
        if depth == max_depth {
            return false;
        }
        if self.matcher.match_heap_constant(idx, Ptr::null()) {
            return true;
        }
        if self.matcher.is::<{ OperationT::<AllocateOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(idx)) {
            return true;
        }
        if self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<TaggedBitcastOp, 0xff000000ff, 4294967376>::VALUE }>(V::<AnyOrNone>::from_v_any(idx)) {
            return true;
        }
        // A Phi whose inputs are all HeapObject is itself a HeapObject.
        let phi = self.matcher.try_cast_op_mask_t::<PhiOp, { OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<PhiOp, 0xff000000ff, 17179869285>::VALUE }>(V::<AnyOrNone>::from_v_any(idx));
        if !phi.is_null() {
            return all_of_container_op_index(phi.inputs_phi_op(), move |input: V<Any>| {
                self.try_match_heap_object(input, depth.wrapping_add(1))
            });
        }
        // For anything else, assume that it's not a heap object.
        false
    }

    #[inline]
    pub unsafe fn try_reduce_ror_in_tree<T: Copy, U: Copy>(
        &self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional_3<V<Word>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word, V<Word>>,
    {
        // Traces tree of XOR or OR operations to find pairs of shifts that form
        // a rotation, and reduces them.
        //
        // Examples for 32-bit with another operand 'z':
        //   ((x << y) ^ z) ^ (x >>> (32 - y))  =>  (x ror (32 - y)) ^ z
        //   ((x << y) | z) | (x >>> (32 - y))  =>  (x ror (32 - y)) | z

        // DCHECK(kind == WordBinopOp::Kind::BitwiseXor || kind == WordBinopOp::Kind::BitwiseOr);
        let max_operands: usize = 8;
        rt::object!(SmallVector<OpIndex, 8>, operands = <SmallVector<OpIndex, 8>>::construct());
        rt::object!(SmallVector<OpIndex, 8>, worklist = <SmallVector<OpIndex, 8>>::construct());
        worklist.push_back(left.base);
        worklist.push_back(right.base);
        let mut has_shl = false;
        let mut has_shr = false;
        // Searching for a tree of XORs (or ORs).
        while !worklist.empty() && operands.size() < max_operands {
            let current_op = *worklist.back_mut();
            worklist.pop_back(1);
            let binop = self
                .matcher
                .try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(V::from_op_index(current_op));
            if !binop.is_null() && binop.kind == kind {
                worklist.push_back(binop.right().base);
                worklist.push_back(binop.left().base);
            } else {
                operands.push_back(current_op);
                let shift = self
                    .matcher
                    .try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_op_index(current_op));
                if !shift.is_null() {
                    if matches!(shift.kind, ShiftOpKind::ShiftLeft) {
                        has_shl = true;
                    }
                    if matches!(shift.kind, ShiftOpKind::ShiftRightLogical) {
                        has_shr = true;
                    }
                }
            }
        }
        if !has_shl || !has_shr {
            return optional_3::new();
        }
        if operands.size() <= 2 {
            return optional_3::new();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < operands.size() {
            'next: {
                let op1 = *operands.index_mut(i);
                let s1 =
                    self.matcher.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_op_index(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j = i + 1;
                while j < operands.size() {
                    'next2: {
                        let op2 = *operands.index_mut(j);
                        let s2 = self
                            .matcher
                            .try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_op_index(op2));
                        if s2.is_null() {
                            break 'next2;
                        }
                        let shl_node: Ptr<ShiftOp>;
                        let shr_node: Ptr<ShiftOp>;
                        if matches!(s1.kind, ShiftOpKind::ShiftLeft)
                            && matches!(s2.kind, ShiftOpKind::ShiftRightLogical)
                        {
                            shl_node = s1;
                            shr_node = s2;
                        } else if matches!(s1.kind, ShiftOpKind::ShiftRightLogical)
                            && matches!(s2.kind, ShiftOpKind::ShiftLeft)
                        {
                            shl_node = s2;
                            shr_node = s1;
                        } else {
                            break 'next2;
                        }
                        if shl_node.left::<Word>().ne(shr_node.left::<Word>().base) {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if self
                            .matcher
                            .match_integral_word32_constant(V::from_v_word32_word_with_bits(shl_node.right()), l.p())
                            && self.matcher.match_integral_word32_constant(
                                V::from_v_word32_word_with_bits(shr_node.right()),
                                r.p(),
                            )
                        {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.bit_width() as u32).wrapping_sub(1);
                            if (l & mask).wrapping_add(r & mask) == rep.bit_width() as u32 {
                                let ror = rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .rotate_right(
                                    shl_node.left::<Word>(),
                                    ConstOrV::from_v(shr_node.right()),
                                    rep,
                                );
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < operands.size() {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = rt::base_after!(
                                            self.asm::<T>(),
                                            AssemblerData,
                                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                        )
                                        .word_binop(
                                            result,
                                            V::from_op_index(*operands.index_mut(k)),
                                            kind,
                                            rep,
                                        );
                                    }
                                    k += 1;
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !worklist.empty() {
                                    result = rt::base_after!(
                                        self.asm::<T>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                    )
                                    .word_binop(
                                        result,
                                        V::from_op_index(*worklist.back_mut()),
                                        kind,
                                        rep,
                                    );
                                    worklist.pop_back(1);
                                }
                                return optional_3::from_value(result);
                            }
                        }
                    }
                    j += 1;
                }
            }
            i += 1;
        }
        optional_3::new()
    }

    #[inline]
    pub unsafe fn try_reduce_to_ror<T: Copy, U: Copy>(
        &self,
        left: V<Word>,
        right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional_3<V<Word>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word, V<Word>>,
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
            any_of::<tuple_2<Ptr<WordBinopOpKind>, Ptr<WordBinopOpKind>>>::new(
                Ptr::to(&mut WordBinopOpKind::BitwiseOr),
                Ptr::to(&mut WordBinopOpKind::BitwiseXor),
            ),
        ) {
            return optional_3::new();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = self.try_reduce_ror_in_tree::<T, U>(left, right, kind, rep);
        if ror.to_bool() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high = self.matcher.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_v(left));
        if high.is_null() {
            return optional_3::new();
        }
        let mut low = self.matcher.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(V::from_v(right));
        if low.is_null() {
            return optional_3::new();
        }
        if matches!(low.kind, ShiftOpKind::ShiftLeft) {
            swap_mut(low.p(), high.p());
        }
        if !matches!(high.kind, ShiftOpKind::ShiftLeft) || !matches!(low.kind, ShiftOpKind::ShiftRightLogical) {
            return optional_3::new();
        }
        let x = high.left::<Word>();
        if low.left::<Word>().ne(x.base) {
            return optional_3::new();
        }
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if self.matcher.match_integral_word_constant_usize(
            V::from_v_word32_word_with_bits(high.right()),
            rep,
            _1.p(),
            Ptr::null(),
        ) && self.matcher.match_integral_word_constant_usize(
            V::from_v_word32_word_with_bits(low.right()),
            rep,
            _2.p(),
            Ptr::null(),
        ) && _1.wrapping_add(_2) == rep.bit_width() as usize
            && _1 >= 0
            && _2 >= 0
        {
            if _1 == 0 || _2 == 0 {
                if matches!(kind, WordBinopOpKind::BitwiseXor) {
                    return optional_3::from_value(
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word_constant(0, rep),
                    );
                } else {
                    // DCHECK_EQ(kind, WordBinopOp::Kind::BitwiseOr);
                    return optional_3::from_value(x);
                }
            }
            return optional_3::from_value(
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .rotate_right(x, ConstOrV::from_v(low.right()), rep),
            );
        }
        if matches!(kind, WordBinopOpKind::BitwiseXor) {
            // Can't guarantee that rotation amount is not 0.
            return optional_3::new();
        }
        // DCHECK_EQ(kind, WordBinopOp::Kind::BitwiseOr);
        let mut a = V::<Word>::new();
        let mut b = V::<Word>::new();
        let mut k: usize = 0;
        if self.matcher.match_word_sub::<_, ValueMatchWord>(
            V::from_v_word32_word_with_bits(high.right()),
            a.p(),
            b.p(),
            rep,
        ) && self.matcher.match_integral_word_constant_usize(V::from_v(a), rep, k.p(), Ptr::null())
            && b.eq(low.right().base)
            && k == rep.bit_width() as usize
        {
            return optional_3::from_value(
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .rotate_right(x, ConstOrV::from_v(V::<Word32>::cast(b)), rep),
            );
        } else if self.matcher.match_word_sub::<_, ValueMatchWord>(
            V::from_v_word32_word_with_bits(low.right()),
            a.p(),
            b.p(),
            rep,
        ) && self.matcher.match_integral_word_constant_usize(V::from_v(a), rep, k.p(), Ptr::null())
            && b.eq(high.right().base)
            && k == rep.bit_width() as usize
        {
            return optional_3::from_value(
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .rotate_right(x, ConstOrV::from_v(low.right()), rep),
            );
        }
        optional_3::new()
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop<T: Copy, U: Copy, V: Copy>(
        &self,
        mut left: index::V<Word>,
        mut right: index::V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Tuple<Word, Word32>>
    where
        EmitProjectionReducer<T>: ReduceOperationWith4ArgsOverflowCheckedBinopOpKind<
                index::V<Word>,
                ReduceOverflowCheckedBinopContinuation<T>,
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<usize>
            + ReduceIfReachableOverflowCheckedBinop<Word, index::V<Word>>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + ReduceIfReachableMakeTuple,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<T>>()
                    .reduce_overflow_checked_binop::<index::V<Word>>(left, right, kind, rep),
            );
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::from_v(right))
        {
            return self.reduce_overflow_checked_binop::<T, U, V>(right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if self.matcher.match_integral_word32_constant_i32(index::V::from_v(left), _1.p())
                && self.matcher.match_integral_word32_constant_i32(index::V::from_v(right), _2.p())
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, res.p()),
                };
                return index::V::from_v_word32_pair(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .make_tuple_indices::<Word32>(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(res),
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(overflow as i32),
                    ),
                );
            }
        } else {
            // DCHECK_EQ(rep, WordRepresentation::word64());
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if self.matcher.match_integral_word64_constant_isize(index::V::from_v(left), _1.p())
                && self.matcher.match_integral_word64_constant_isize(index::V::from_v(right), _2.p())
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, res.p()),
                };
                return index::V::from_v_word64_tuple(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .make_tuple_indices::<Word64>(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word64_constant_isize(res),
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(overflow as i32),
                    ),
                );
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if utils::eq(
            kind,
            any_of::<tuple_2<Ptr<OverflowCheckedBinopOpKind>, Ptr<OverflowCheckedBinopOpKind>>>::new(
                Ptr::to(&mut OverflowCheckedBinopOpKind::SignedAdd),
                Ptr::to(&mut OverflowCheckedBinopOpKind::SignedSub),
            ),
        ) && self.matcher.match_zero(index::V::from_v(right))
        {
            return rt::base_after!(
                self.asm::<U>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
            )
            .make_tuple_indices::<Word>(
                left,
                rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .word32_constant_i32(0),
            );
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if self.matcher.match_integral_word_constant(index::V::from_v(right), rep, k.p()) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .make_tuple_indices::<Word>(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word_constant(0, rep),
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(false as i32),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .make_tuple_indices::<Word>(
                        left,
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(false as i32),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .int_sub_check_overflow(
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word_constant(0, rep),
                        left,
                        rep,
                    );
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .int_add_check_overflow(left, left, rep);
                }
            }
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedAdd) && left.eq(right.base) {
            let mut amount: u16 = 0;
            // untag_smi(x) + untag_smi(x)  =>  (x, false)
            // (where untag_smi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = index::V::<Word32>::new();
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(
                index::V::from_v(left),
                x.p(),
                WordRepresentation::word32(),
                amount.p(),
            ) && amount == 1
            {
                return index::V::from_v_word32_pair(
                    rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .make_tuple_indices::<Word32>(
                        x,
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word32_constant_i32(0),
                    ),
                );
            }
            // t1 = untag_smi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where untag_smi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind = WordBinopOpKind::Add;
            let mut t1 = index::V::<Word32>::new();
            let mut tk = index::V::<Word32>::new();
            if self.matcher.match_word_binop(
                index::V::from_v(left),
                ValueMatch::<Word32, u32>::new(t1.p()),
                ValueMatch::<Word32, u32>::new(tk.p()),
                OptionMatch::from_ptr(bitwise_op_kind.p()),
                OptionMatch::from_value(WordRepresentation::word32()),
            ) {
                let mut x = index::V::<Word32>::new();
                if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(
                    index::V::from_v_word32_word_with_bits(t1),
                    x.p(),
                    WordRepresentation::word32(),
                    amount.p(),
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if self
                        .matcher
                        .match_integral_word32_constant_i32(index::V::from_v_word32_word_with_bits(tk), k.p())
                    {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return rt::base_after!(
                                        self.asm::<U>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                    )
                                    .make_tuple_indices::<Word>(
                                        rt::base_after!(
                                            self.asm::<U>(),
                                            AssemblerData,
                                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                        )
                                        .word_binop(
                                            index::V::from_v_word32_word_with_bits(x),
                                            index::V::from_v_word32_word_with_bits(
                                                rt::base_after!(
                                                    self.asm::<U>(),
                                                    AssemblerData,
                                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                                )
                                                .word32_constant_i32(k << 1),
                                            ),
                                            bitwise_op_kind,
                                            WordRepresentation::word32(),
                                        ),
                                        rt::base_after!(
                                            self.asm::<U>(),
                                            AssemblerData,
                                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                        )
                                        .word32_constant_i32(0),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        index::V::from_op_index(
            self.p()
                .cast::<UniformReducerAdapter<T>>()
                .reduce_overflow_checked_binop::<index::V<Word>>(left, right, kind, rep),
        )
    }

    /// Checks if {al, ah} is the result of an add128(x, 0, y, 0) and {bh} is
    /// another constant 0 high half, and returns the nested add128 if so.
    /// Returns nullptr if it fails to match the pattern.
    #[inline]
    pub unsafe fn try_match_add3(&self, al: V<Word64>, ah: V<Word64>, bh: V<Word64>) -> Ptr<Word64AddSub128BinopOp> {
        let p0 = self.matcher.try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(
            V::from_v_word64_word_with_bits(al),
        );
        if p0.is_null() || p0.index != 0 {
            return Ptr::null();
        }
        let p1 = self.matcher.try_cast::<ProjectionOp, { OperationT::<ProjectionOp>::OPCODE as u8 }>(
            V::from_v_word64_word_with_bits(ah),
        );
        if p1.is_null() || p1.index != 1 {
            return Ptr::null();
        }
        if p0.input().ne(p1.input().base) {
            return Ptr::null();
        }
        if !self.matcher.get(V::from_v_word64_word_with_bits(al)).saturated_use_count.is(0)
            || !self.matcher.get(V::from_v_word64_word_with_bits(ah)).saturated_use_count.is(0)
        {
            return Ptr::null();
        }
        let nested =
            self.matcher.try_cast::<Word64AddSub128BinopOp, { OperationT::<Word64AddSub128BinopOp>::OPCODE as u8 }>(
                V::<AnyOrNone>::from_v_any(p0.input()),
            );
        if nested.is_null() {
            return Ptr::null();
        }
        if !matches!(nested.kind, Word64AddSub128BinopOpKind::Add) {
            return Ptr::null();
        }
        if !self.matcher.match_zero(V::from_v_word64_word_with_bits(nested.left_high()))
            || !self.matcher.match_zero(V::from_v_word64_word_with_bits(nested.right_high()))
            || !self.matcher.match_zero(V::from_v_word64_word_with_bits(bh))
        {
            return Ptr::null();
        }
        nested
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop<T: Copy, U: Copy, V: Copy>(
        &self,
        al: index::V<Word64>,
        ah: index::V<Word64>,
        bl: index::V<Word64>,
        bh: index::V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> index::V<Word64Pair>
    where
        EmitProjectionReducer<T>:
            ReduceOperationWith5ArgsOpIndex<index::V<Word64>, ReduceWord64AddSub128BinopContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableWord64Add3,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<T>>()
                    .reduce_word64_add_sub128_binop::<index::V<Word64>>(al, ah, bl, bh, kind),
            );
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = self.try_match_add3(al, ah, bh);
            if !nested.is_null() {
                return rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .word64_add3(nested.left_low(), nested.right_low(), bl);
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = self.try_match_add3(bl, bh, ah);
            if !nested.is_null() {
                return rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .word64_add3(al, nested.left_low(), nested.right_low());
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        index::V::from_op_index(
            self.p()
                .cast::<UniformReducerAdapter<T>>()
                .reduce_word64_add_sub128_binop::<index::V<Word64>>(al, ah, bl, bh, kind),
        )
    }

    #[inline]
    pub unsafe fn reduce_comparison<T: Copy, U: Copy>(
        &self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32>
    where
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >: ReduceOperationWith4ArgsComparisonOpKind<
                V<Any>,
                RegisterRepresentation,
                ReduceComparisonContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word, V<Word>>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ReduceIfReachableConstant<Float32>,
        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>:
            Find<ComparisonOp, T, U, false, { OperationT::<ComparisonOp>::OPCODE as u8 }>,
    {
        if should_skip_optimization_step() {
            return V::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<
                        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                    >>()
                    .reduce_comparison::<V<Any>, RegisterRepresentation>(left, right, kind, rep),
            );
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return self.reduce_compare_equal::<T, U, ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>(left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(self.try_remove_word32_to_word64_conversion(V::cast(left)));
            right = V::<Any>::from_v(self.try_remove_word32_to_word64_conversion(V::cast(right)));
        }
        if left.eq(right.base)
            && !utils::eq(
                rep,
                any_of::<tuple_2<Ptr<RegisterRepresentation>, Ptr<RegisterRepresentation>>>::new(
                    Ptr::to(&mut RegisterRepresentation::float32()),
                    Ptr::to(&mut RegisterRepresentation::float64()),
                ),
            )
            && eq_3(
                kind,
                AnyOfComparisonOpKind::new(
                    Ptr::to(&mut ComparisonOpKind::UnsignedLessThanOrEqual),
                    Ptr::to(&mut ComparisonOpKind::SignedLessThanOrEqual),
                    Ptr::to(&mut ComparisonOpKind::UnsignedLessThan),
                    Ptr::to(&mut ComparisonOpKind::SignedLessThan),
                ),
            )
        {
            match kind {
                ComparisonOpKind::Equal => {
                    unreachable!();
                }
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(1);
                }
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(0);
                }
            }
        }
        // constant folding
        if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(right))
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq(
                        kind,
                        any_of::<tuple_2<Ptr<ComparisonOpKind>, Ptr<ComparisonOpKind>>>::new(
                            Ptr::to(&mut ComparisonOpKind::SignedLessThan),
                            Ptr::to(&mut ComparisonOpKind::SignedLessThanOrEqual),
                        ),
                    ) {
                        let mut _1: isize = 0;
                        let mut _2: isize = 0;
                        if self.matcher.match_integral_word_constant(left, WordRepresentation::with_rep(rep), _1.p())
                            && self.matcher.match_integral_word_constant(
                                right,
                                WordRepresentation::with_rep(rep),
                                _2.p(),
                            )
                        {
                            match kind {
                                ComparisonOpKind::SignedLessThan => {
                                    return rt::base_after!(
                                        self.asm::<T>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::SignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<T>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                    )
                                    .word32_constant_i32((_1 <= _2) as i32);
                                }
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
                        if self.matcher.match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            _1.p(),
                            Ptr::null(),
                        ) && self.matcher.match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            _2.p(),
                            Ptr::null(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => {
                                    return rt::base_after!(
                                        self.asm::<T>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<T>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                    )
                                    .word32_constant_i32((_1 <= _2) as i32);
                                }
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
                    if self.matcher.match_float32_constant(left, _1.p())
                        && self.matcher.match_float32_constant(right, _2.p())
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .word32_constant_i32((_1 <= _2) as i32);
                            }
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
                    if self.matcher.match_float64_constant(left, _1.p())
                        && self.matcher.match_float64_constant(right, _2.p())
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .word32_constant_i32((_1 <= _2) as i32);
                            }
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
            && self.is_float32_converted_to_float64(left)
            && self.is_float32_converted_to_float64(right)
        {
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .comparison(
                self.undo_float32_to_float64_conversion::<T, U>(V::cast(left)).base,
                self.undo_float32_to_float64_conversion::<T, U>(V::cast(right)).base,
                kind,
                RegisterRepresentation::float32(),
            );
        }
        if rep.is_word() {
            let rep_w = WordRepresentation::with_rep(rep);
            if matches!(kind, ComparisonOpKind::UnsignedLessThanOrEqual) {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(left, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(1);
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(1);
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .equal(
                        left,
                        V::from_v(
                            rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word_constant(0, rep_w),
                        ),
                        rep_w.base,
                    );
                }
            }
            if matches!(kind, ComparisonOpKind::UnsignedLessThan) {
                // x < 0  =>  false
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(0);
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(left, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word32_constant_i32(0);
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(left, x.p(), rep_w, _1.p())
                && self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(right, y.p(), rep_w, _2.p())
                && _1 == _2
            {
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .comparison(x.base, y.base, kind, rep_w.base);
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: isize = 0;
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(left, x.p(), rep_w, _1.p())
                && self.matcher.match_integral_word_constant(right, rep_w, _2.p())
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if self.matcher.get(V::<AnyOrNone>::from_v_any(left)).saturated_use_count.is(0) {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .comparison(
                        x.base,
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word_constant(unsigned(_2).wrapping_shl(_1 as u32), rep_w)
                        .base,
                        kind,
                        rep_w.base,
                    );
                } else {
                    // If the shift has uses, we only apply the transformation if the
                    // result would be GVNed away.
                    let rhs = rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word_constant(unsigned(_2).wrapping_shl(_1 as u32), rep_w);
                    rt::object!(SmallVector<usize, 32>, storage = <SmallVector<usize, 32>>::construct());
                    let cmp = create_operation_comparison_op_word_representation(storage, x, rhs, kind, rep_w);
                    if rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
                    )
                    .will_gvn_op(cmp)
                    {
                        return rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .comparison(x.base, rhs.base, kind, rep_w.base);
                    }
                }
            }
            // k2 </<= (x >> k1)  =>  (k2 << k1) </<= x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(right, x.p(), rep_w, _1.p())
                && self.matcher.match_integral_word_constant(left, rep_w, _2.p())
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if self.matcher.get(V::<AnyOrNone>::from_v_any(right)).saturated_use_count.is(0) {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .comparison(
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word_constant(unsigned(_2).wrapping_shl(_1 as u32), rep_w)
                        .base,
                        x.base,
                        kind,
                        rep_w.base,
                    );
                } else {
                    // If the shift has uses, we only apply the transformation if the
                    // result would be GVNed away.
                    let lhs = rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word_constant(unsigned(_2).wrapping_shl(_1 as u32), rep_w);
                    rt::object!(SmallVector<usize, 32>, storage = <SmallVector<usize, 32>>::construct());
                    let cmp = create_operation_comparison_op_word_representation(storage, lhs, x, kind, rep_w);
                    if rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>
                    )
                    .will_gvn_op(cmp)
                    {
                        return rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .comparison(lhs.base, x.base, kind, rep_w.base);
                    }
                }
            }
            // Map 64bit to 32bit comparisons.
            if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                let mut left_sign_extended = optional_2::<bool>::new();
                let mut right_sign_extended = optional_2::<bool>::new();
                if self.is_word32_converted_to_word64(left, left_sign_extended.p())
                    && self.is_word32_converted_to_word64(right, right_sign_extended.p())
                {
                    if ne_value_bool(left_sign_extended.p(), Ptr::to(&mut true))
                        && ne_value_bool(right_sign_extended.p(), Ptr::to(&mut true))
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
                        return rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .comparison(
                            self.undo_word32_to_word64_conversion::<T, U>(V::from_v_word64_word_with_bits(V::cast(
                                left,
                            )))
                            .base,
                            self.undo_word32_to_word64_conversion::<T, U>(V::from_v_word64_word_with_bits(V::cast(
                                right,
                            )))
                            .base,
                            set_signed(kind, false),
                            WordRepresentation::word32().base,
                        );
                    } else if ne_value_bool(left_sign_extended.p(), Ptr::to(&mut false))
                        && ne_value_bool(right_sign_extended.p(), Ptr::to(&mut false))
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .comparison(
                            self.undo_word32_to_word64_conversion::<T, U>(V::from_v_word64_word_with_bits(V::cast(
                                left,
                            )))
                            .base,
                            self.undo_word32_to_word64_conversion::<T, U>(V::from_v_word64_word_with_bits(V::cast(
                                right,
                            )))
                            .base,
                            kind,
                            WordRepresentation::word32().base,
                        );
                    }
                }
            }
        }
        V::from_op_index(
            self.p()
                .cast::<UniformReducerAdapter<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >>()
                .reduce_comparison::<V<Any>, RegisterRepresentation>(left, right, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_shift<T: Copy, U: Copy, V: Copy>(
        &self,
        mut left: index::V<Word>,
        right: index::V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word>
    where
        EmitProjectionReducer<T>:
            ReduceOperationWith4ArgsShiftOpKind<index::V<Word>, index::V<Word32>, ReduceShiftContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableUnreachable
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableShift<Word, index::V<Word>>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<T>>()
                    .reduce_shift::<index::V<Word>, index::V<Word32>>(left, right, kind, rep),
            );
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = self.try_remove_word32_to_word64_conversion(left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if self.matcher.match_integral_word_constant_usize(index::V::from_v(left), rep, c_unsigned.p(), c_signed.p()) {
            let mut amount: u32 = 0;
            if self.matcher.match_integral_word32_constant(index::V::from_v_word32_word_with_bits(right), amount.p()) {
                amount = amount & (rep.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                rt::base_after!(
                                    self.asm::<U>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                )
                                .unreachable();
                                return index::V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => {
                                return index::V::from_v_word32_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<U>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                    )
                                    .word32_constant_i32((c_signed as i32).wrapping_shr(amount)),
                                );
                            }
                            WordRepresentationEnum::Word64 => {
                                return index::V::from_v_word64_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<U>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                    )
                                    .word64_constant_isize(c_signed.wrapping_shr(amount)),
                                );
                            }
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return index::V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<U>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                )
                                .word32_constant((c_unsigned as u32).wrapping_shr(amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return index::V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<U>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                )
                                .word64_constant(c_unsigned.wrapping_shr(amount)),
                            );
                        }
                    },
                    ShiftOpKind::ShiftLeft => {
                        return rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word_constant(c_unsigned.wrapping_shl(amount), rep);
                    }
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return index::V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<U>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                )
                                .word32_constant(rotate_right32(c_unsigned as u32, amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return index::V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<U>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                )
                                .word64_constant(rotate_right64(c_unsigned, amount as usize)),
                            );
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return index::V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<U>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                )
                                .word32_constant(rotate_left32(c_unsigned as u32, amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return index::V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<U>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                                )
                                .word64_constant(rotate_left64(c_unsigned, amount as usize)),
                            );
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if self.matcher.match_integral_word32_constant_i32(index::V::from_v_word32_word_with_bits(right), amount.p())
            && 0 <= amount
            && amount < rep.bit_width() as i32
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
                if self.matcher.match_constant_shift_shift_op_kind(
                    index::V::from_v(left),
                    x.p(),
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    rep,
                    k.p(),
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .shift_right_arithmetic_shift_out_zeros(
                            x,
                            <ConstOrV<Word32, u32>>::new(k.wrapping_sub(l) as u32),
                            rep,
                        );
                    } else if k < l {
                        return rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .shift_left(
                            x,
                            <ConstOrV<Word32, u32>>::new(l.wrapping_sub(k) as u32),
                            rep,
                        );
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if self.matcher.match_constant_right_shift(index::V::from_v(left), x.p(), rep, k.p()) && k == amount {
                    return rt::base_after!(
                        self.asm::<U>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                    )
                    .word_bitwise_and(
                        x,
                        rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word_constant(rep.max_unsigned_value().wrapping_shl(k as u32), rep),
                        rep,
                    );
                }
            }
            if utils::eq(
                kind,
                any_of::<tuple_2<Ptr<ShiftOpKind>, Ptr<ShiftOpKind>>>::new(
                    Ptr::to(&mut ShiftOpKind::ShiftRightArithmetic),
                    Ptr::to(&mut ShiftOpKind::ShiftRightArithmeticShiftOutZeros),
                ),
            ) {
                let mut x = index::V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if self.matcher.match_constant_shift_shift_op_kind(
                    index::V::from_v(left),
                    x.p(),
                    ShiftOpKind::ShiftLeft,
                    rep,
                    left_shift_amount.p(),
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.bit_width() as i32 - 1 && self.is_bit(x) {
                        return rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<U>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                            )
                            .word_constant(0, rep),
                            x,
                            rep,
                        );
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.bit_width() as i32 - 8 && self.is_int8(x) {
                        return x;
                    }
                    // x << (bit_width - 8) >> (bit_width - 8)  =>  x  if x is within Int8
                    if amount <= rep.bit_width() as i32 - 16 && self.is_int16(x) {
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
                any_of::<tuple<Ptr<ShiftOpKind>, Ptr<ShiftOpKind>, Ptr<ShiftOpKind>>>::new(
                    Ptr::to(&mut ShiftOpKind::ShiftRightArithmetic),
                    Ptr::to(&mut ShiftOpKind::ShiftRightArithmeticShiftOutZeros),
                    Ptr::to(&mut ShiftOpKind::ShiftRightLogical),
                ),
            ) {
                let mut x = index::V::<Word>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if self.matcher.match_constant_shift(
                    index::V::from_v(left),
                    x.p(),
                    inner_kind.p(),
                    inner_rep.p(),
                    inner_amount.p(),
                ) && eq(inner_rep.base.base, rep.base.base)
                    && inner_amount.wrapping_add(amount) < rep.bit_width() as i32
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
                        return rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .shift(
                            x,
                            <ConstOrV<Word32, u32>>::new(inner_amount.wrapping_add(amount) as u32),
                            combined_kind,
                            rep,
                        );
                    }
                    if matches!(inner_kind, ShiftOpKind::ShiftRightLogical)
                        && matches!(kind, ShiftOpKind::ShiftRightLogical)
                    {
                        return rt::base_after!(
                            self.asm::<U>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                        )
                        .shift(
                            x,
                            <ConstOrV<Word32, u32>>::new(inner_amount.wrapping_add(amount) as u32),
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
            if self.matcher.match_bitwise_and_with_constant::<_, u32>(
                index::V::from_v_word32_word_with_bits(right),
                amount.p(),
                mask.p(),
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .shift(left, ConstOrV::from_v(amount), kind, rep);
            }
        }
        index::V::from_op_index(
            self.p()
                .cast::<UniformReducerAdapter<T>>()
                .reduce_shift::<index::V<Word>, index::V<Word32>>(left, right, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_branch_2<T: Copy, U: Copy, V: Copy>(
        &self,
        condition: OpIndex,
        mut if_true: Ptr<Block>,
        mut if_false: Ptr<Block>,
        mut hint: BranchHint,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + ReduceIfReachableGoto,
        BranchEliminationReducer<V>: ReduceBranch,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let decision = self.match_bool_constant(index::V::from_op_index(condition));
            if decision.to_bool() {
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .goto(if *decision.deref_mut() { if_true } else { if_false });
                return index::V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let new_condition = optional_3::<OpIndex>::from_word32(Ptr::to(
                &mut self.reduce_branch_condition::<T, U>(index::V::from_op_index(condition), negated.p()),
            ));
            if new_condition.to_bool() {
                if negated {
                    swap_mut(if_true.p(), if_false.p());
                    hint = negate_branch_hint(hint);
                }
                return rt::base_after!(self.asm::<T>(), AssemblerData, Self).reduce_branch_2::<T, U, V>(
                    *new_condition.value_mut(),
                    if_true,
                    if_false,
                    hint,
                );
            }
        }
        <BranchEliminationReducer<V> as ReduceBranch>::reduce_branch(
            &self.p().cast::<BranchEliminationReducer<V>>(),
            index::V::<Word32>::from_op_index(condition),
            if_true,
            if_false,
            hint,
        )
    }

    #[inline]
    pub unsafe fn reduce_branch<T: Copy, U: Copy, V: Copy>(
        &self,
        condition: OpIndex,
        mut if_true: Ptr<Block>,
        mut if_false: Ptr<Block>,
        mut hint: BranchHint,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>
            + ReduceIfReachableGoto,
        EmitProjectionReducer<V>: ReduceOperationWith4ArgsBlock<OpIndex, ReduceBranchContinuation<V>>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let decision = self.match_bool_constant(index::V::from_op_index(condition));
            if decision.to_bool() {
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .goto(if *decision.deref_mut() { if_true } else { if_false });
                return index::V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let new_condition = optional_3::<OpIndex>::from_word32(Ptr::to(
                &mut self.reduce_branch_condition::<T, U>(index::V::from_op_index(condition), negated.p()),
            ));
            if new_condition.to_bool() {
                if negated {
                    swap_mut(if_true.p(), if_false.p());
                    hint = negate_branch_hint(hint);
                }
                return rt::base_after!(self.asm::<T>(), AssemblerData, Self).reduce_branch::<T, U, V>(
                    *new_condition.value_mut(),
                    if_true,
                    if_false,
                    hint,
                );
            }
        }
        index::V::from_op_index(
            self.p().cast::<UniformReducerAdapter<V>>().reduce_branch::<OpIndex>(condition, if_true, if_false, hint),
        )
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_word32<T: Copy, U: Copy, V: Copy>(
        &self,
        condition: index::V<Word32>,
        frame_state: index::V<EagerFrameState>,
        mut negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> index::V<None_>
    where
        BranchEliminationReducer<T>: ReduceDeoptimizeIf,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableDeoptimize
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>,
    {
        if should_skip_optimization_step() {
            return <BranchEliminationReducer<T> as ReduceDeoptimizeIf>::reduce_deoptimize_if(
                &self.p().cast::<BranchEliminationReducer<T>>(),
                condition,
                frame_state,
                negated,
                parameters,
            );
        }
        let decision = self.match_bool_constant(index::V::from_v_word32_word_with_bits(condition));
        if decision.to_bool() {
            if *decision.deref_mut() != negated {
                rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .deoptimize(frame_state, parameters);
            }
            // `DeoptimizeIf` doesn't produce a value.
            return index::V::invalid();
        }
        let new_condition = self.reduce_branch_condition::<U, V>(condition, negated.p());
        if new_condition.to_bool() {
            rt::base_after!(self.asm::<U>(), AssemblerData, Self).reduce_deoptimize_if_word32::<T, U, V>(
                *new_condition.value_mut(),
                frame_state,
                negated,
                parameters,
            )
        } else {
            <BranchEliminationReducer<T> as ReduceDeoptimizeIf>::reduce_deoptimize_if(
                &self.p().cast::<BranchEliminationReducer<T>>(),
                condition,
                frame_state,
                negated,
                parameters,
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if<T: Copy, U: Copy, V: Copy>(
        &self,
        condition: index::V<Word32>,
        frame_state: index::V<EagerFrameState>,
        mut negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> index::V<None_>
    where
        EmitProjectionReducer<T>: ReduceOperationWith4ArgsBool<index::V<Word32>, index::V<EagerFrameState>, ReduceDeoptimizeIfContinuation<T>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableDeoptimize
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>,
    {
        if should_skip_optimization_step() {
            return index::V::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<T>>()
                    .reduce_deoptimize_if::<index::V<Word32>, index::V<EagerFrameState>>(
                        condition,
                        frame_state,
                        negated,
                        parameters,
                    ),
            );
        }
        let decision = self.match_bool_constant(index::V::from_v_word32_word_with_bits(condition));
        if decision.to_bool() {
            if *decision.deref_mut() != negated {
                rt::base_after!(
                    self.asm::<U>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>
                )
                .deoptimize(frame_state, parameters);
            }
            // `DeoptimizeIf` doesn't produce a value.
            return index::V::invalid();
        }
        let new_condition = self.reduce_branch_condition::<U, V>(condition, negated.p());
        if new_condition.to_bool() {
            rt::base_after!(self.asm::<U>(), AssemblerData, Self).reduce_deoptimize_if::<T, U, V>(
                *new_condition.value_mut(),
                frame_state,
                negated,
                parameters,
            )
        } else {
            index::V::<None_>::from_op_index(
                self.p()
                    .cast::<UniformReducerAdapter<T>>()
                    .reduce_deoptimize_if::<index::V<Word32>, index::V<EagerFrameState>>(
                        condition,
                        frame_state,
                        negated,
                        parameters,
                    ),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if<T: Copy, U: Copy, V: Copy>(
        &self,
        condition: index::V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWasmTrap
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>,
        BranchEliminationReducer<V>: ReduceTrapIf,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let decision = self.match_bool_constant(index::V::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *decision.deref_mut() != negated {
                    rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .wasm_trap_eager_frame_state(frame_state, trap_id);
                }
                // `trap_if` doesn't produce a value.
                return index::V::invalid();
            }
            let new_condition = self.reduce_branch_condition::<T, U>(condition, negated.p());
            if new_condition.to_bool() {
                return rt::base_after!(self.asm::<T>(), AssemblerData, Self).reduce_trap_if::<T, U, V>(
                    *new_condition.value_mut(),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        <BranchEliminationReducer<V> as ReduceTrapIf>::reduce_trap_if(
            &self.p().cast::<BranchEliminationReducer<V>>(),
            condition,
            frame_state,
            negated,
            trap_id,
        )
    }

    #[inline]
    pub unsafe fn reduce_trap_if_2<T: Copy, U: Copy, V: Copy>(
        &self,
        condition: index::V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWasmTrap
            + ReduceIfReachableComparison<index::V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word32, index::V<Word32>>,
        EmitProjectionReducer<V>: ReduceOperationWith4ArgsOptionalOpIndex<
                index::V<Word32>,
                OptionalV<EagerFrameState>,
                ReduceTrapIfContinuation<V>,
            >,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let decision = self.match_bool_constant(index::V::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *decision.deref_mut() != negated {
                    rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .wasm_trap_eager_frame_state(frame_state, trap_id);
                }
                // `trap_if` doesn't produce a value.
                return index::V::invalid();
            }
            let new_condition = self.reduce_branch_condition::<T, U>(condition, negated.p());
            if new_condition.to_bool() {
                return rt::base_after!(self.asm::<T>(), AssemblerData, Self).reduce_trap_if_2::<T, U, V>(
                    *new_condition.value_mut(),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        index::V::from_op_index(
            self.p().cast::<UniformReducerAdapter<V>>().reduce_trap_if::<index::V<Word32>, OptionalV<EagerFrameState>>(
                condition,
                frame_state,
                negated,
                trap_id,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_select_2<T: Copy>(
        &self,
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
            let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(cond));
            if decision.to_bool() {
                return *if *decision.deref_mut() { vtrue.p() } else { vfalse.p() };
            }
        }
        <BranchEliminationReducer<T> as ReduceSelect>::reduce_select(
            &self.p().cast::<BranchEliminationReducer<T>>(),
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        )
    }

    #[inline]
    pub unsafe fn reduce_select<T: Copy>(
        &self,
        cond: V<Word32>,
        mut vtrue: V<Any>,
        mut vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any>
    where
        EmitProjectionReducer<T>: ReduceOperationWith6Args<V<Word32>, V<Any>, V<Any>, ReduceSelectContinuation<T>, 0>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to remove the Select.
            let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(cond));
            if decision.to_bool() {
                return *if *decision.deref_mut() { vtrue.p() } else { vfalse.p() };
            }
        }
        V::from_op_index(
            self.p()
                .cast::<UniformReducerAdapter<T>>()
                .reduce_select::<V<Word32>, V<Any>, V<Any>, 0>(cond, vtrue, vfalse, rep, hint, implem),
        )
    }

    #[inline]
    pub unsafe fn reduce_static_assert<T: Copy>(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_>
    where
        EmitProjectionReducer<T>: ReduceOperationWith2ArgsStr<V<Word32>, ReduceStaticAssertContinuation<T>>,
    {
        'no_change: {
            let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *decision.deref_mut() {
                    // Drop the assert, the condition holds true.
                    return V::invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        V::from_op_index(
            self.p().cast::<UniformReducerAdapter<T>>().reduce_static_assert::<V<Word32>>(condition, source),
        )
    }

    #[inline]
    pub unsafe fn reduce_switch_2<T: Copy, U: Copy, V: Copy>(
        &self,
        input: index::V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: Ptr<Block>,
        default_hint: BranchHint,
    ) -> index::V<None_>
    where
        BranchEliminationReducer<V>: ReduceSwitch,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableGoto,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if self.matcher.match_integral_word32_constant_i32(index::V::from_v_word32_word_with_bits(input), value.p())
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if if_value.value == value {
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .goto(if_value.destination);
                        return index::V::new();
                    }
                }
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .goto(default_case);
                return index::V::new();
            }
        }
        <BranchEliminationReducer<V> as ReduceSwitch>::reduce_switch(
            &self.p().cast::<BranchEliminationReducer<V>>(),
            input,
            cases,
            default_case,
            default_hint,
        )
    }

    #[inline]
    pub unsafe fn reduce_switch<T: Copy, U: Copy, V: Copy>(
        &self,
        input: index::V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: Ptr<Block>,
        default_hint: BranchHint,
    ) -> index::V<None_>
    where
        EmitProjectionReducer<V>: ReduceOperationWith4ArgsSwitchOpCase<index::V<Word32>, ReduceSwitchContinuation<V>>,
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableGoto,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if self.matcher.match_integral_word32_constant_i32(index::V::from_v_word32_word_with_bits(input), value.p())
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if if_value.value == value {
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .goto(if_value.destination);
                        return index::V::new();
                    }
                }
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .goto(default_case);
                return index::V::new();
            }
        }
        index::V::from_op_index(self.p().cast::<UniformReducerAdapter<V>>().reduce_switch(
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn reduce_store<T: Copy, U: Copy, V: Copy>(
        &self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        mut value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_2<u8>,
        mut offset: i32,
        mut element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> index::V<None_>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableConstant<usize> + ReduceIfReachableShift<Word, index::V<Word>> + ReduceIfReachableStore,
        EmitProjectionReducer<V>: ReduceOperationWith11Args<ReduceStoreContinuation<V>>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if stored_rep.size_in_bytes() <= 4 {
                value = self.try_remove_word32_to_word64_conversion(index::V::from_op_index(value)).base;
            }
            index = OptionalOpIndex::from_op_index(self.reduce_memory_index::<T, U>(
                index.value_or_invalid(),
                offset.p(),
                element_scale.p(),
            ));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = self
                        .reduce_with_truncation::<T, U>(
                            index::V::from_op_index(value),
                            u8::MAX as usize,
                            WordRepresentation::word32(),
                        )
                        .base;
                }
                3 | 2 => {
                    value = self
                        .reduce_with_truncation::<T, U>(
                            index::V::from_op_index(value),
                            u16::MAX as usize,
                            WordRepresentation::word32(),
                        )
                        .base;
                }
                5 | 4 => {
                    value = self
                        .reduce_with_truncation::<T, U>(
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
            if !index.valid() && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627841>::VALUE }>(index::V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*self.matcher).cast::<WordBinopOp>(index::V::from_op_index(base_idx));
                base_idx = base.left().base;
                index = OptionalOpIndex::from_op_index(base.right().base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                rt::base_after!(self.asm::<T>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>).store_optional_op_index_atomic_memory_order(base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return index::V::invalid();
            }
            return index::V::from_op_index(self.p().cast::<UniformReducerAdapter<V>>().reduce_store(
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
        index::V::from_op_index(self.p().cast::<UniformReducerAdapter<V>>().reduce_store(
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
    pub unsafe fn reduce_load<T: Copy, U: Copy, V: Copy>(
        &self,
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
            CanonicalizeEmbeddedBuiltinsConstantIfNeeded
                + ReduceIfReachableConstant<ConstantOpStorage>
                + ReduceIfReachableConstant<usize>
                + ReduceIfReachableLoad,
        EmitProjectionReducer<V>: ReduceOperationWith7Args<ReduceLoadContinuation<V>>,
    {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            loop {
                index = OptionalOpIndex::from_op_index(self.reduce_memory_index::<T, U>(
                    index.value_or_invalid(),
                    offset.p(),
                    element_scale.p(),
                ));
                if !kind.tagged_base_bit() && !index.valid() {
                    let mut left = index::V::<Word64>::new();
                    let mut right = index::V::<Word64>::new();
                    if self.matcher.match_word_add::<_, ValueMatch<Word64, usize>>(
                        index::V::from_op_index(base_idx),
                        left.p(),
                        right.p(),
                        WordRepresentation::word_ptr(),
                    ) && self.try_adjust_offset(
                        offset.p(),
                        self.matcher.get(index::V::from_v_word64_word_with_bits(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base_bit() && !kind.is_atomic() && !index.valid() {
                let base = self
                    .matcher
                    .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(index::V::from_op_index(base_idx));
                if !base.is_null()
                    && utils::eq(
                        base.kind,
                        any_of::<tuple_2<Ptr<ConstantOpKind>, Ptr<ConstantOpKind>>>::new(
                            Ptr::to(&mut ConstantOpKind::HeapObject),
                            Ptr::to(&mut ConstantOpKind::CompressedHeapObject),
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map)
                        && utils::eq(
                            loaded_rep,
                            any_of::<tuple_2<Ptr<MemoryRepresentation>, Ptr<MemoryRepresentation>>>::new(
                                Ptr::to(&mut MemoryRepresentation::tagged_pointer()),
                                Ptr::to(&mut MemoryRepresentation::any_tagged()),
                            ),
                        )
                    {
                        // DCHECK_EQ(result_rep, RegisterRepresentation::Tagged());
                        // Only few loads should be loading the map from a ConstantOp
                        // HeapObject, so unparking the JSHeapBroker here rather than before
                        // the optimization pass itself it probably more efficient.

                        // DCHECK_IMPLIES(pkind != TurboshaftPipelineKind::CSA && pkind != TurboshaftPipelineKind::TSABuiltin, broker
                        //     != nullptr);
                        if !self.broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.broker, true));
                            let map = try_make_ref::<_, MapRef>(
                                self.broker,
                                base.handle().map(),
                                Flags::<u32, u32, u32>::new(),
                            );
                            if self.map_load_can_be_constant_folded(map) {
                                return rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .heap_constant::<Map, Handle_2<Map>>(Ptr::to(&mut map.arrow()).arrow().object())
                                .base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String, length)
                        && eq_memory_representation(loaded_rep, MemoryRepresentation::uint32())
                    {
                        // DCHECK_EQ(result_rep, RegisterRepresentation::word32());
                        // DCHECK_IMPLIES(pkind != TurboshaftPipelineKind::CSA && pkind != TurboshaftPipelineKind::TSABuiltin, broker
                        //     != nullptr);
                        if !self.broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct(self.broker, true));
                            let ref_ = try_make_ref_handle_heap_object(
                                self.broker,
                                base.handle(),
                                Flags::<u32, u32, u32>::new(),
                            );
                            if ref_.has_value() && Ptr::to(&mut ref_.arrow()).arrow().is_string() {
                                return rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .word32_constant(Ptr::to(&mut ref_.arrow()).arrow().as_string().length())
                                .base;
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
            if !index.valid() && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627841>::VALUE }>(index::V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*self.matcher).cast::<WordBinopOp>(index::V::from_op_index(base_idx));
                base_idx = base.left().base;
                index = OptionalOpIndex::from_op_index(base.right().base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return rt::base_after!(self.asm::<T>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>).load_optional_op_index_register_representation(base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return self.p().cast::<UniformReducerAdapter<V>>().reduce_load(
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        self.p().cast::<UniformReducerAdapter<V>>().reduce_load(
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
    pub unsafe fn reduce_compare_equal<T: Copy, U: Copy, V: Copy>(
        &self,
        mut left: index::V<Any>,
        mut right: index::V<Any>,
        rep: RegisterRepresentation,
    ) -> index::V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word, index::V<Word>>
            + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>,
        UniformReducerAdapter<V>: ReduceComparison<index::V<Any>, RegisterRepresentation, OpIndex, (), ()>,
    {
        if left.eq(right.base) && !rep.is_float() {
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word32_constant_i32(1);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = index::V::<Any>::from_v(self.try_remove_word32_to_word64_conversion(index::V::cast(left)));
            right = index::V::<Any>::from_v(self.try_remove_word32_to_word64_conversion(index::V::cast(right)));
        }
        if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::<AnyOrNone>::from_v_any(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::<AnyOrNone>::from_v_any(right))
        {
            return self.reduce_compare_equal::<T, U, V>(right, left, rep);
        }
        if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::<AnyOrNone>::from_v_any(right)) {
            if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(index::V::<AnyOrNone>::from_v_any(left)) {
                // k1 == k2  =>  k
                match rep.value() {
                    RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                        let mut _1: usize = 0;
                        let mut _2: usize = 0;
                        if self.matcher.match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            _1.p(),
                            Ptr::null(),
                        ) && self.matcher.match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            _2.p(),
                            Ptr::null(),
                        ) {
                            return rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word32_constant_i32((_1 == _2) as i32);
                        }
                        let mut o1 = Handle_2::<HeapObject>::new();
                        let mut o2 = Handle_2::<HeapObject>::new();
                        if self.matcher.match_heap_constant(left, o1.p())
                            && self.matcher.match_heap_constant(right, o2.p())
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct(self.broker, true));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o1));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o2));
                            return rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word32_constant_i32((o1.base.address() == o2.base.address()) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Float32 => {
                        let mut _1 = 0.0f32;
                        let mut _2 = 0.0f32;
                        if self.matcher.match_float32_constant(left, _1.p())
                            && self.matcher.match_float32_constant(right, _2.p())
                        {
                            return rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word32_constant_i32((_1 == _2) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Float64 => {
                        let mut _1 = 0.0f64;
                        let mut _2 = 0.0f64;
                        if self.matcher.match_float64_constant(left, _1.p())
                            && self.matcher.match_float64_constant(right, _2.p())
                        {
                            return rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word32_constant_i32((_1 == _2) as i32);
                        }
                    }
                    RegisterRepresentationEnum::Tagged => 'switch: {
                        let mut o1 = Handle_2::<HeapObject>::new();
                        let mut o2 = Handle_2::<HeapObject>::new();
                        if self.matcher.match_heap_constant(left, o1.p())
                            && self.matcher.match_heap_constant(right, o2.p())
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct(self.broker, true));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o1));
                            // DCHECK_IMPLIES(broker, broker->IsCanonicalHandle(o2));
                            if is_string_heap_object(o1.deref_heap_object())
                                && is_string_heap_object(o2.deref_heap_object())
                            {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return rt::base_after!(
                                        self.asm::<T>(),
                                        AssemblerData,
                                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                    )
                                    .word32_constant_i32(1);
                                }
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word32_constant_i32((o1.base.address() == o2.base.address()) as i32);
                        }
                        if (self.try_match_heap_object(left, 0) && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>(index::V::<AnyOrNone>::from_v_any(right))) || (self.try_match_heap_object(right, 0) && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>(index::V::<AnyOrNone>::from_v_any(left))) {
                            // Comparing a HeapObject with a Smi always returns false.
                            return rt::base_after!(self.asm::<T>(), AssemblerData, AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>).word32_constant_i32(0);
                        }
                    }
                    _ => {
                        unreachable!();
                    }
                }
            }
            if rep.is_word() {
                let rep_w = WordRepresentation::with_rep(rep);
                // x - y == 0  =>  x == y
                let mut x = index::V::<Word>::new();
                let mut y = index::V::<Word>::new();
                if self.matcher.match_word_sub::<_, ValueMatchWord>(left, x.p(), y.p(), rep_w)
                    && self.matcher.match_zero(right)
                {
                    return self.reduce_compare_equal::<T, U, V>(index::V::from_v(x), index::V::from_v(y), rep);
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = index::V::<Word>::new();
                let mut x = index::V::<Word>::new();
                let mut mask_op = index::V::<Word>::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if self.matcher.match_bitwise_and::<_, ValueMatchWord>(left, shift.p(), mask_op.p(), rep_w)
                    && self.matcher.match_constant_right_shift(index::V::from_v(shift), x.p(), rep_w, shift_amount.p())
                    && self.matcher.match_integral_word_constant_usize(
                        index::V::from_v(mask_op),
                        rep_w,
                        mask.p(),
                        Ptr::null(),
                    )
                    && self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null())
                    && mask <= rep.max_unsigned_value().wrapping_shr(shift_amount as u32)
                    && k <= rep.max_unsigned_value().wrapping_shr(shift_amount as u32)
                {
                    return self.reduce_compare_equal::<T, U, V>(
                        index::V::from_v(
                            rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word_bitwise_and(
                                x,
                                rt::base_after!(
                                    self.asm::<T>(),
                                    AssemblerData,
                                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                                )
                                .word_constant(mask.wrapping_shl(shift_amount as u32), rep_w),
                                rep_w,
                            ),
                        ),
                        index::V::from_v(
                            rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word_constant(k.wrapping_shl(shift_amount as u32), rep_w),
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
                if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(left, x.p(), rep_w, _1.p())
                    && self.matcher.match_integral_word_constant(right, rep_w, _2.p())
                    && Self::count_leading_sign_bits(_2, rep_w) > _1
                    && self.matcher.get(index::V::<AnyOrNone>::from_v_any(left)).saturated_use_count.is(0)
                {
                    return rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .equal(
                        index::V::from_v(x),
                        index::V::from_v(
                            rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word_constant(unsigned(_2).wrapping_shl(_1 as u32), rep_w),
                        ),
                        rep_w.base,
                    );
                }
                // Map 64bit to 32bit equals.
                if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                    let mut left_sign_extended = optional_2::<bool>::new();
                    let mut right_sign_extended = optional_2::<bool>::new();
                    if self.is_word32_converted_to_word64(left, left_sign_extended.p())
                        && self.is_word32_converted_to_word64(right, right_sign_extended.p())
                    {
                        if eq_bool(left_sign_extended.p(), right_sign_extended.p()) {
                            return rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .equal(
                                index::V::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<T, U>(
                                    index::V::from_v_word64_word_with_bits(index::V::cast(left)),
                                )),
                                index::V::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<T, U>(
                                    index::V::from_v_word64_word_with_bits(index::V::cast(right)),
                                )),
                                WordRepresentation::word32().base,
                            );
                        }
                    }
                }
            }
        }
        index::V::from_op_index(<UniformReducerAdapter<V> as ReduceComparison<
            index::V<Any>,
            RegisterRepresentation,
            OpIndex,
            (),
            (),
        >>::reduce_comparison(
            &self.p().cast::<UniformReducerAdapter<V>>(),
            left,
            right,
            ComparisonOpKind::Equal,
            rep,
        ))
    }

    /// Try to match a constant and add it to `offset`. Return `true` if
    /// successful.
    #[inline]
    pub unsafe fn try_adjust_offset(
        &self,
        offset: Ptr<i32>,
        maybe_constant: Ptr<Operation>,
        element_scale: u8,
    ) -> bool {
        if !maybe_constant.is::<{ OPERATION_T_OPCODE as u8 }>() {
            return false;
        }
        let constant = (*maybe_constant).cast::<ConstantOp>();
        if ne(constant.rep.base, WordRepresentation::word_ptr().base.base) || !constant.is_integral() {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = constant.signed_integral();
        let mut new_offset: i32 = 0;
        if element_scale > 31 {
            return false;
        }
        if diff <= (i32::MAX >> element_scale) as isize
            && diff >= (i32::MIN >> element_scale) as isize
            && !signed_add_overflow32(*offset, (unsigned(diff) << element_scale) as i32, new_offset.p())
        {
            *offset.m() = new_offset;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn try_adjust_index<T: Copy, U: Copy>(
        &self,
        offset: i32,
        index: Ptr<OpIndex>,
        maybe_constant: Ptr<Operation>,
        element_scale: u8,
    ) -> bool
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
    {
        if !maybe_constant.is::<{ OPERATION_T_OPCODE as u8 }>() {
            return false;
        }
        let constant = (*maybe_constant).cast::<ConstantOp>();
        if ne(constant.rep.base, WordRepresentation::word_ptr().base.base) || !constant.is_integral() {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = constant.signed_integral();
        let mut new_index: isize = 0;
        if !signed_add_overflow64(offset as isize, diff.wrapping_shl(element_scale as u32), new_index.p()) {
            *index.m() = rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .int_ptr_constant(new_index)
            .base;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn try_adjust_element_scale(&self, element_scale: Ptr<u8>, maybe_constant: OpIndex) -> bool {
        let mut diff: usize = 0;
        if !self.matcher.match_integral_word_constant_usize(
            V::from_op_index(maybe_constant),
            WordRepresentation::word_ptr(),
            diff.p(),
            Ptr::null(),
        ) {
            return false;
        }
        // DCHECK_LT(*element_scale, WordRepresentation::word_ptr().bit_width());
        if diff < (WordRepresentation::word_ptr().bit_width() as usize).wrapping_sub(*element_scale as usize) {
            *element_scale.m() = (*element_scale).wrapping_add(diff as u8);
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
        &self,
        mut index: OpIndex,
        offset: Ptr<i32>,
        element_scale: Ptr<u8>,
    ) -> OpIndex
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
    {
        while index.valid() {
            let index_op = self.matcher.get(V::from_op_index(index));
            if self.try_adjust_offset(offset, index_op, *element_scale) {
                index = OpIndex::invalid();
                *element_scale.m() = 0;
            } else if self.try_adjust_index::<T, U>(*offset, index.p(), index_op, *element_scale) {
                *element_scale.m() = 0;
                *offset.m() = 0;
                // This function cannot optimize the index further since at this point
                // it's just a word_ptr_constant.
                return index;
            } else {
                let shift_op = index_op.try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>();
                if !shift_op.is_null() {
                    if matches!(shift_op.kind, ShiftOpKind::ShiftLeft)
                        && self.try_adjust_element_scale(element_scale, shift_op.right().base)
                    {
                        index = shift_op.left::<Word>().base;
                        continue;
                    }
                } else {
                    let binary_op = index_op.try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>();
                    if !binary_op.is_null() {
                        // TODO(jkummerow): This doesn't trigger for wasm32 memory operations
                        // on 64-bit platforms, because `index_op` is a `change` (from uint32
                        // to uint64) in that case, and that Change's input is the addition
                        // we're looking for.
                        if matches!(binary_op.kind, WordBinopOpKind::Add)
                            && self.try_adjust_offset(
                                offset,
                                self.matcher.get(V::from_v(binary_op.right())),
                                *element_scale,
                            )
                        {
                            index = binary_op.left().base;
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
    pub unsafe fn is_float32_converted_to_float64(&self, value: V<Any>) -> bool {
        let mut input = V::<index::Float32>::new();
        if self.matcher.match_change(
            value,
            <ValueMatch<index::Float32>>::new(input.p()),
            OptionMatch::from_value(ChangeOpKind::FloatConversion),
            OptionMatch::new(),
            OptionMatch::from_value(RegisterRepresentation::float32()),
            OptionMatch::from_value(RegisterRepresentation::float64()),
        ) {
            return true;
        }
        let mut c = 0.0f64;
        if self.matcher.match_float64_constant(value, c.p()) && double_to_float32(c) as f64 == c {
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn undo_float32_to_float64_conversion<T: Copy, U: Copy>(
        &self,
        value: V<index::Float64>,
    ) -> V<index::Float32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<Float32>,
    {
        let mut input = V::<index::Float32>::new();
        if self.matcher.match_change(
            V::from_v_float64(value),
            <ValueMatch<index::Float32>>::new(input.p()),
            OptionMatch::from_value(ChangeOpKind::FloatConversion),
            OptionMatch::new(),
            OptionMatch::from_value(RegisterRepresentation::float32()),
            OptionMatch::from_value(RegisterRepresentation::float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if self.matcher.match_float64_constant(V::from_v_float64(value), c.p()) && double_to_float32(c) as f64 == c {
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .float32_constant_f32(double_to_float32(c));
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn is_bit(&self, value: V<Word>) -> bool {
        self.matcher.is::<{ OperationT::<ComparisonOp>::OPCODE as u8 }>(V::from_v(value))
    }

    #[inline]
    pub unsafe fn is_int8(&self, value: V<Word>) -> bool {
        let op = self.matcher.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            return eq_memory_representation(op.loaded_rep, MemoryRepresentation::int8());
        }
        false
    }

    #[inline]
    pub unsafe fn is_int16(&self, value: V<Word>) -> bool {
        let op = self.matcher.try_cast::<LoadOp, { OperationT::<LoadOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            return utils::eq(
                op.loaded_rep,
                any_of::<tuple_2<Ptr<MemoryRepresentation>, Ptr<MemoryRepresentation>>>::new(
                    Ptr::to(&mut MemoryRepresentation::int16()),
                    Ptr::to(&mut MemoryRepresentation::int8()),
                ),
            );
        }
        false
    }

    #[inline]
    pub unsafe fn is_word32_converted_to_word64(&self, value: V<Any>, sign_extended: Ptr<optional_2<bool>>) -> bool {
        let change_op = self
            .matcher
            .try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(value));
        if !change_op.is_null() {
            if eq(change_op.from.base, WordRepresentation::word32().base.base)
                && eq(change_op.to.base, WordRepresentation::word64().base.base)
            {
                if matches!(change_op.kind, ChangeOpKind::SignExtend) {
                    if !sign_extended.is_null() {
                        *sign_extended.m() = optional_2::from_value(true);
                    }
                    return true;
                } else if matches!(change_op.kind, ChangeOpKind::ZeroExtend) {
                    if !sign_extended.is_null() {
                        *sign_extended.m() = optional_2::from_value(false);
                    }
                    return true;
                }
            }
        }
        let mut c: isize = 0;
        if self.matcher.match_integral_word64_constant_isize(value, c.p()) && c >= i32::MIN as isize {
            if c < 0 {
                if !sign_extended.is_null() {
                    *sign_extended.m() = optional_2::from_value(true);
                }
                return true;
            } else if c <= i32::MAX as isize {
                // Sign- and zero-extension produce the same result.
                if !sign_extended.is_null() {
                    *sign_extended.m() = optional_2::new();
                }
                return true;
            } else if c <= u32::MAX as isize {
                if !sign_extended.is_null() {
                    *sign_extended.m() = optional_2::from_value(false);
                }
                return true;
            }
        }
        false
    }

    #[inline]
    pub unsafe fn undo_word32_to_word64_conversion<T: Copy, U: Copy>(&self, value: V<Word>) -> V<Word32>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
    {
        // DCHECK(is_word32_converted_to_word64(value));
        let op = self.matcher.try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            return V::cast(op.input::<Untagged>());
        }
        rt::base_after!(
            self.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .word32_constant((*self.matcher).cast::<ConstantOp>(V::from_v(value)).word32())
    }

    #[inline]
    pub unsafe fn try_remove_word32_to_word64_conversion(&self, value: V<Word>) -> V<Word> {
        let op = self.matcher.try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::from_v(value));
        if !op.is_null() {
            if eq(op.from.base, WordRepresentation::word32().base.base)
                && eq(op.to.base, WordRepresentation::word64().base.base)
                && utils::eq(
                    op.kind,
                    any_of::<tuple_2<Ptr<ChangeOpKind>, Ptr<ChangeOpKind>>>::new(
                        Ptr::to(&mut ChangeOpKind::ZeroExtend),
                        Ptr::to(&mut ChangeOpKind::SignExtend),
                    ),
                )
            {
                return V::from_v_word32_word_with_bits(V::cast(op.input::<Untagged>()));
            }
        }
        value
    }

    /// Reduce the given value under the assumption that only the bits set in
    /// `truncation_mask` will be observed.
    #[inline]
    pub unsafe fn reduce_with_truncation<T: Copy, U: Copy>(
        &self,
        value: V<Word>,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
            ReduceIfReachableConstant<usize> + ReduceIfReachableShift<Word, V<Word>>,
    {
        // Remove bitwise-and with a mask whose zero-bits are not observed.
        let mut input = V::<Word>::new();
        let mut mask = V::<Word>::new();
        let mut mask_value: usize = 0;
        if self.matcher.match_bitwise_and::<_, ValueMatchWord>(V::from_v(value), input.p(), mask.p(), rep)
            && self.matcher.match_integral_word_constant_usize(V::from_v(mask), rep, mask_value.p(), Ptr::null())
        {
            if (mask_value & truncation_mask) == truncation_mask {
                return self.reduce_with_truncation::<T, U>(input, truncation_mask, rep);
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V::<Word>::new();
        let mut right_shift_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
        let mut left_shift_input = V::<Word>::new();
        if self.matcher.match_constant_shift(
            V::from_v(value),
            left_shift.p(),
            right_shift_kind.p(),
            value_rep.p(),
            right_shift_amount.p(),
        ) && ShiftOp::is_right_shift(right_shift_kind)
            && self.matcher.match_constant_shift_shift_op_kind(
                V::from_v(left_shift),
                left_shift_input.p(),
                ShiftOpKind::ShiftLeft,
                value_rep,
                left_shift_amount.p(),
            )
            && (value_rep.max_unsigned_value().wrapping_shr(right_shift_amount as u32) & truncation_mask)
                == truncation_mask
        {
            if left_shift_amount == right_shift_amount {
                return left_shift_input;
            } else if left_shift_amount < right_shift_amount {
                let shift_amount = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_constant_i32(right_shift_amount.wrapping_sub(left_shift_amount));
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .shift(left_shift_input, ConstOrV::from_v(shift_amount), right_shift_kind, value_rep);
            } else if left_shift_amount > right_shift_amount {
                let shift_amount = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_constant_i32(left_shift_amount.wrapping_sub(right_shift_amount));
                return rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .shift(
                    left_shift_input,
                    ConstOrV::from_v(shift_amount),
                    ShiftOpKind::ShiftLeft,
                    value_rep,
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn reduce_signed_div<T: Copy, U: Copy>(
        &self,
        left: V<Word>,
        right: isize,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
            + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableWordBinop<Word, V<Word>>,
    {
        // left / -1 => 0 - left
        if right == -1 {
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_sub(
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word_constant(0, rep),
                left,
                rep,
            );
        }
        // left / 0 => 0
        if right == 0 {
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_constant(0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / min_signed_value  =>  left == min_signed_value
        if right == rep.min_signed_value() {
            let equal_op = rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .equal(
                V::from_v(left),
                V::from_v(
                    rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .word_constant(right as usize, rep),
                ),
                rep.base,
            );
            if eq(rep.base.base, WordRepresentation::word64().base.base) {
                return V::from_v_word64_word_with_bits(
                    rt::base_after!(
                        self.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .change_uint32_to_uint64(ConstOrV::from_v(equal_op)),
                );
            } else {
                return V::from_v_word32_word_with_bits(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            // DCHECK_NE(right, rep.min_signed_value());
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_sub(
                rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word_constant(0, rep),
                self.reduce_signed_div::<T, U>(left, abs_isize(right) as isize, rep),
                rep,
            );
        }
        let mut quotient = left;
        if is_power_of_two_isize(right) {
            let shift = which_power_of_two_isize(right) as u32;
            // DCHECK_GT(shift, 0);
            if shift > 1 {
                quotient = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .shift_right_arithmetic(
                    quotient,
                    <ConstOrV<Word32, u32>>::new((rep.bit_width() as u32).wrapping_sub(1)),
                    rep,
                );
            }
            quotient = rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_logical(
                quotient,
                <ConstOrV<Word32, u32>>::new((rep.bit_width() as u32).wrapping_sub(shift)),
                rep,
            );
            quotient = rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_add(quotient, left, rep);
            quotient = rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_arithmetic(quotient, <ConstOrV<Word32, u32>>::new(shift), rep);
            return quotient;
        }
        // DCHECK_GT(right, 0);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul = ReduceSignedDivClosure::<Next> { this_: self.p(), left };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            lower_to_mul.call::<T, U>(right as i32, WordRepresentation::word32())
        } else {
            lower_to_mul.call_isize::<T, U>(right, WordRepresentation::word64())
        }
    }

    #[inline]
    pub unsafe fn reduce_unsigned_div<T: Copy, U: Copy>(
        &self,
        mut left: V<Word>,
        mut right: usize,
        rep: WordRepresentation,
    ) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word, V<Word>>,
    {
        // left / 0 => 0
        if right == 0 {
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_constant(0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if is_power_of_two_usize(right) {
            return rt::base_after!(
                self.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_logical(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right) as u32), rep);
        }
        // DCHECK_GT(right, 0);
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = count_trailing_zeros(right);
        left = rt::base_after!(
            self.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .shift_right_logical(left, <ConstOrV<Word32, u32>>::new(shift), rep);
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul = ReduceUnsignedDivClosure::<Next> { this_: self.p(), left, shift };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            lower_to_mul.call::<T, U>(right as u32, WordRepresentation::word32())
        } else {
            lower_to_mul.call_usize::<T, U>(right, WordRepresentation::word64())
        }
    }

    #[inline]
    pub unsafe fn reduce_branch_condition<T: Copy, U: Copy>(
        &self,
        mut condition: V<Word32>,
        negated: Ptr<bool>,
    ) -> optional_3<V<Word32>>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<V<Word32>, WordRepresentation>
            + ReduceIfReachableConstant<usize>
            + ReduceIfReachableWordBinop<Word32, V<Word32>>,
    {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V::<Word32>::new();
            let mut right = V::<Word32>::new();
            if self.matcher.match_equal(V::from_v_word32_word_with_bits(condition), left.p(), right.p())
                && self.matcher.match_zero(V::from_v_word32_word_with_bits(right))
            {
                reduced = true;
                condition = left;
                *negated.m() = !*negated;
                continue;
            }
            // x >> k  =>  x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<Word32>::new();
            let mut k: u16 = 0;
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(
                V::from_v_word32_word_with_bits(condition),
                x.p(),
                WordRepresentation::word32(),
                k.p(),
            ) && self.matcher.get(V::from_v_word32_word_with_bits(condition)).saturated_use_count.is(0)
            {
                reduced = true;
                condition = x;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V::<Word32>::new();
            let mut right = V::<Word32>::new();
            if self.matcher.match_word_sub::<_, ValueMatch<Word32, u32>>(
                V::from_v_word32_word_with_bits(condition),
                left.p(),
                right.p(),
                WordRepresentation::word32(),
            ) {
                reduced = true;
                condition = rt::base_after!(
                    self.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word32_equal(ConstOrV::from_v(left), ConstOrV::from_v(right));
                *negated.m() = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V::<Word32>::new();
            let mut right = V::<Word32>::new();
            if self.matcher.match_equal(V::from_v_word32_word_with_bits(condition), left.p(), right.p()) {
                let mut x = V::<Word32>::new();
                let mut mask = V::<Word32>::new();
                let mut _1: u32 = 0;
                let mut _2: u32 = 0;
                if self.matcher.match_bitwise_and::<_, ValueMatch<Word32, u32>>(
                    V::from_v_word32_word_with_bits(left),
                    x.p(),
                    mask.p(),
                    WordRepresentation::word32(),
                ) && self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(mask), _1.p())
                    && self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(right), _2.p())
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
            if self.matcher.match_bitwise_and::<_, ValueMatch<Word32, u32>>(
                V::from_v_word32_word_with_bits(condition),
                shift.p(),
                _2_index.p(),
                WordRepresentation::word32(),
            ) && self.matcher.match_constant_right_shift(
                V::from_v_word32_word_with_bits(shift),
                x.p(),
                WordRepresentation::word32(),
                _1_int.p(),
            ) && self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(_2_index), _2.p())
            {
                _1 = _1_int as u32;
                if _1 <= count_leading_zeros_u32(_2) && (_2 as usize).wrapping_shl(_1) <= u32::MAX as usize {
                    return optional_3::from_value(
                        rt::base_after!(
                            self.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word32_bitwise_and(ConstOrV::from_v(x), <ConstOrV<Word32, u32>>::new(_2.wrapping_shl(_1))),
                    );
                }
            }
            // Select(x, true, false) => x
            let select = self.matcher.try_cast::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
                V::from_v_word32_word_with_bits(condition),
            );
            if !select.is_null() {
                let left_val = self.match_bool_constant(select.vtrue());
                let right_val = self.match_bool_constant(select.vfalse());
                if left_val.to_bool() && right_val.to_bool() {
                    if *left_val.deref_mut() == *right_val.deref_mut() {
                        // Select(x, v, v) => v
                        return optional_3::from_value(
                            rt::base_after!(
                                self.asm::<T>(),
                                AssemblerData,
                                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                            )
                            .word32_constant_i32(*left_val.deref_mut() as i32),
                        );
                    }
                    if *left_val.deref_mut() == false {
                        // Select(x, false, true) => !x
                        *negated.m() = !*negated;
                    }
                    condition = select.cond();
                    reduced = true;
                    continue;
                }
            }
            break;
        }
        if reduced { optional_3::from_value_2(condition) } else { optional_3::<V<Word32>>::from_nullopt_t(NULLOPT) }
    }

    #[inline]
    pub unsafe fn match_bool_constant(&self, condition: V<Any>) -> optional_2<bool> {
        let mut value: u32 = 0;
        if self.matcher.match_integral_word32_constant(condition, value.p()) {
            return optional_2::from_value(value != 0);
        }
        optional_2::from_nullopt_t(NULLOPT)
    }

    /// Returns true if loading the map of an object with map {map} can be constant
    /// folded and done at compile time or not. For instance, doing this for
    /// strings is not safe, since the map of a string could change during a GC,
    /// but doing this for a HeapNumber is always safe.
    #[inline]
    pub unsafe fn map_load_can_be_constant_folded(&self, map: OptionalMapRef) -> bool {
        if !map.has_value() {
            return false;
        }
        if Ptr::to(&mut map.arrow()).arrow().is_js_object_map() && Ptr::to(&mut map.arrow()).arrow().is_stable() {
            self.broker.dependencies().depend_on_stable_map(map.deref());
            // For JS objects, this is only safe is the map is stable.
            return true;
        }
        if eq_4(
            Ptr::to(&mut map.arrow()).arrow().instance_type(),
            any_of::<tuple<Ptr<InstanceType>, Ptr<InstanceType>, Ptr<InstanceType>>>::new(
                Ptr::to(&mut instance_types::BIG_INT_BASE_TYPE),
                Ptr::to(&mut instance_types::HEAP_NUMBER_TYPE),
                Ptr::to(&mut instance_types::ODDBALL_TYPE),
            ),
        ) {
            return true;
        }
        false
    }

    /// Arithmetic and conversions never return a signalling NaN: if an operand is
    /// one, the result is its quiet form. This isn't so for operations that only
    /// change the sign bit, and for those that can be the call of a C function.
    /// See also maglev::ValueNode::may_be_hole_or_undefined_nan.
    #[inline]
    pub unsafe fn is_never_signalling_nan(&self, value: V<Float>) -> bool {
        // Otherwise `x * 1`, `x / 1` and `x - 0` could still become `x`.
        let binop =
            self.matcher.try_cast::<FloatBinopOp, { OperationT::<FloatBinopOp>::OPCODE as u8 }>(V::from_v_float(value));
        if !binop.is_null() {
            return eq_3(
                binop.kind,
                AnyOfFloatBinopOpKind::new(
                    Ptr::to(&mut FloatBinopOpKind::Add),
                    Ptr::to(&mut FloatBinopOpKind::Sub),
                    Ptr::to(&mut FloatBinopOpKind::Mul),
                    Ptr::to(&mut FloatBinopOpKind::Div),
                ),
            );
        }
        let change =
            self.matcher.try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(V::from_v_float(value));
        if !change.is_null() {
            return eq_4(
                change.kind,
                any_of::<tuple<Ptr<ChangeOpKind>, Ptr<ChangeOpKind>, Ptr<ChangeOpKind>>>::new(
                    Ptr::to(&mut ChangeOpKind::SignedToFloat),
                    Ptr::to(&mut ChangeOpKind::UnsignedToFloat),
                    Ptr::to(&mut ChangeOpKind::FloatConversion),
                ),
            );
        }
        let unop =
            self.matcher.try_cast::<FloatUnaryOp, { OperationT::<FloatUnaryOp>::OPCODE as u8 }>(V::from_v_float(value));
        if !unop.is_null() {
            return utils::eq(
                unop.kind,
                any_of::<tuple_2<Ptr<FloatUnaryOpKind>, Ptr<FloatUnaryOpKind>>>::new(
                    Ptr::to(&mut FloatUnaryOpKind::Sqrt),
                    Ptr::to(&mut FloatUnaryOpKind::SilenceNaN),
                ),
            );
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
        count_leading_sign_bits(c).wrapping_sub((64 - rep.bit_width() as i32) as u32) as u16
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceSignedDivClosure<Next> {
    pub this_: Ptr<MachineOptimizationReducer<Next>>,
    pub left: V<Word>,
}

impl<Next: Copy> ReduceSignedDivClosure<Next> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(&self, right: i32, rep: WordRepresentation) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, V<Word>>
            + ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableConstant<usize>,
    {
        let magic = signed_division_by_constant_i32(right);
        let mut quotient = rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .int_mul_overflown_bits(
            self.left,
            rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_constant(magic.multiplier as usize, rep),
            rep,
        );
        if magic.multiplier < 0 {
            quotient = rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_add(quotient, self.left, rep);
        }
        let sign_bit = rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .shift_right_logical(
            self.left,
            <ConstOrV<Word32, u32>>::new((rep.bit_width() as u32).wrapping_sub(1)),
            rep,
        );
        rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .word_add(
            rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_arithmetic(quotient, <ConstOrV<Word32, u32>>::new(magic.shift), rep),
            sign_bit,
            rep,
        )
    }

    #[inline]
    pub unsafe fn call_isize<T: Copy, U: Copy>(&self, right: isize, rep: WordRepresentation) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, V<Word>>
            + ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableConstant<usize>,
    {
        let magic = signed_division_by_constant_isize(right);
        let mut quotient = rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .int_mul_overflown_bits(
            self.left,
            rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_constant(magic.multiplier as usize, rep),
            rep,
        );
        if magic.multiplier < 0 {
            quotient = rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_add(quotient, self.left, rep);
        }
        let sign_bit = rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .shift_right_logical(
            self.left,
            <ConstOrV<Word32, u32>>::new((rep.bit_width() as u32).wrapping_sub(1)),
            rep,
        );
        rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .word_add(
            rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_arithmetic(quotient, <ConstOrV<Word32, u32>>::new(magic.shift), rep),
            sign_bit,
            rep,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReduceUnsignedDivClosure<Next> {
    pub this_: Ptr<MachineOptimizationReducer<Next>>,
    pub left: V<Word>,
    pub shift: u32,
}

impl<Next: Copy> ReduceUnsignedDivClosure<Next> {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(&self, right: u32, rep: WordRepresentation) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, V<Word>>
            + ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableConstant<usize>,
    {
        let mag = unsigned_division_by_constant_u32(right, self.shift);
        let mut quotient = rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .uint_mul_overflown_bits(
            self.left,
            rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_constant(mag.multiplier as usize, rep),
            rep,
        );
        if mag.add {
            // DCHECK_GE(mag.shift, 1);
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_logical(
                rt::base_after!(
                    self.this_.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word_add(
                    rt::base_after!(
                        self.this_.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .shift_right_logical(
                        rt::base_after!(
                            self.this_.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word_sub(self.left, quotient, rep),
                        <ConstOrV<Word32, u32>>::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                <ConstOrV<Word32, u32>>::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_logical(quotient, <ConstOrV<Word32, u32>>::new(mag.shift), rep);
        }
        quotient
    }

    #[inline]
    pub unsafe fn call_usize<T: Copy, U: Copy>(&self, right: usize, rep: WordRepresentation) -> V<Word>
    where
        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWordBinop<Word, V<Word>>
            + ReduceIfReachableShift<Word, V<Word>>
            + ReduceIfReachableConstant<usize>,
    {
        let mag = unsigned_division_by_constant_usize(right, self.shift);
        let mut quotient = rt::base_after!(
            self.this_.asm::<T>(),
            AssemblerData,
            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
        )
        .uint_mul_overflown_bits(
            self.left,
            rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .word_constant(mag.multiplier, rep),
            rep,
        );
        if mag.add {
            // DCHECK_GE(mag.shift, 1);
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_logical(
                rt::base_after!(
                    self.this_.asm::<T>(),
                    AssemblerData,
                    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                )
                .word_add(
                    rt::base_after!(
                        self.this_.asm::<T>(),
                        AssemblerData,
                        AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                    )
                    .shift_right_logical(
                        rt::base_after!(
                            self.this_.asm::<T>(),
                            AssemblerData,
                            AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
                        )
                        .word_sub(self.left, quotient, rep),
                        <ConstOrV<Word32, u32>>::new(1),
                        rep,
                    ),
                    quotient,
                    rep,
                ),
                <ConstOrV<Word32, u32>>::new(mag.shift.wrapping_sub(1)),
                rep,
            );
        } else {
            quotient = rt::base_after!(
                self.this_.asm::<T>(),
                AssemblerData,
                AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>
            )
            .shift_right_logical(quotient, <ConstOrV<Word32, u32>>::new(mag.shift), rep);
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

impl<T: Copy, U: Copy> ReduceChange<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith5ArgsUntagged<
            ReduceChangeContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64> + ReduceIfReachableConstant<usize>,
{
    #[inline(always)]
    unsafe fn reduce_change(
        &self,
        input: V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V<Untagged> {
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
        >(self, input, kind, assumption, from, to)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceChange<(), ()>: reduce_change(&self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> ReduceChange<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith5ArgsUntagged<
            ReduceChangeContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64> + ReduceIfReachableConstant<usize>,
{
    #[inline(always)]
    unsafe fn reduce_change(
        &self,
        input: V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V<Untagged> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_change::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, input, kind, assumption, from, to)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceChange<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith5ArgsUntagged<
            ReduceChangeContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64> + ReduceIfReachableConstant<usize>,
{
    #[inline(always)]
    unsafe fn reduce_change(
        &self,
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
        >(self, input, kind, assumption, from, to)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceChange<(), ()>: reduce_change(&self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceChange<(), ()>: reduce_change(&self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceChange<(), ()>: reduce_change(&self, input: V<Untagged>, kind: ChangeOpKind, assumption: ChangeOpAssumption, from: RegisterRepresentation, to: RegisterRepresentation) -> V<Untagged> = Self::reduce_change_2);

impl<T: Copy, U: Copy> ReduceTaggedBitcast<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsRegisterRepresentation<
                V<Any>,
                ReduceTaggedBitcastContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, V<Word64>>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableConstant<TaggedSmi>
        + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>,
{
    #[inline(always)]
    unsafe fn reduce_tagged_bitcast(
        &self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_tagged_bitcast::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, input, from, to, kind)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceTaggedBitcast<(), ()>: reduce_tagged_bitcast(&self, input: V<Any>, from: RegisterRepresentation, to: RegisterRepresentation, kind: TaggedBitcastOpKind) -> V<Any> = Self::reduce_tagged_bitcast::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> ReduceTaggedBitcast<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsRegisterRepresentation<
                V<Any>,
                ReduceTaggedBitcastContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, V<Word64>>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableConstant<TaggedSmi>
        + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, V<Word32>>,
{
    #[inline(always)]
    unsafe fn reduce_tagged_bitcast(
        &self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_tagged_bitcast::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, input, from, to, kind)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceTaggedBitcast<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith4ArgsRegisterRepresentation<
                index::V<Any>,
                ReduceTaggedBitcastContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableChange<Word64, WordRepresentation, WordRepresentation, index::V<Word64>>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableConstant<TaggedSmi>
        + ReduceIfReachableChange<Word32, WordRepresentation, WordRepresentation, index::V<Word32>>,
{
    #[inline(always)]
    unsafe fn reduce_tagged_bitcast(
        &self,
        input: index::V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> index::V<Any> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_tagged_bitcast::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
        >(self, input, from, to, kind)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceTaggedBitcast<(), ()>: reduce_tagged_bitcast(&self, input: V<Any>, from: RegisterRepresentation, to: RegisterRepresentation, kind: TaggedBitcastOpKind) -> V<Any> = Self::reduce_tagged_bitcast::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceTaggedBitcast<(), ()>: reduce_tagged_bitcast(&self, input: V<Any>, from: RegisterRepresentation, to: RegisterRepresentation, kind: TaggedBitcastOpKind) -> V<Any> = Self::reduce_tagged_bitcast_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceTaggedBitcast<(), ()>: reduce_tagged_bitcast(&self, input: V<Any>, from: RegisterRepresentation, to: RegisterRepresentation, kind: TaggedBitcastOpKind) -> V<Any> = Self::reduce_tagged_bitcast_2);

impl<T: Copy, U: Copy> ReduceFloatUnary<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith3Args<
                V<Float>,
                ReduceFloatUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64>,
{
    #[inline(always)]
    unsafe fn reduce_float_unary(&self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> {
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
        >(self, input, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceFloatUnary<(), ()>: reduce_float_unary(&self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> ReduceFloatUnary<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith3Args<
                V<Float>,
                ReduceFloatUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64>,
{
    #[inline(always)]
    unsafe fn reduce_float_unary(&self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_float_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, input, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceFloatUnary<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith3Args<
                index::V<Float>,
                ReduceFloatUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<Float32> + ReduceIfReachableConstant<Float64>,
{
    #[inline(always)]
    unsafe fn reduce_float_unary(
        &self,
        input: index::V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_float_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
        >(self, input, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceFloatUnary<(), ()>: reduce_float_unary(&self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceFloatUnary<(), ()>: reduce_float_unary(&self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceFloatUnary<(), ()>: reduce_float_unary(&self, input: V<Float>, kind: FloatUnaryOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_unary_2);

impl<T: Copy, U: Copy> ReduceWordUnary<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith3ArgsWordUnaryOpKind<
                V<Word>,
                ReduceWordUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
{
    #[inline(always)]
    unsafe fn reduce_word_unary(&self, input: V<Word>, kind: WordUnaryOpKind, rep: WordRepresentation) -> V<Word> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_word_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, input, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceWordUnary<(), ()>: reduce_word_unary(&self, input: V<Word>, kind: WordUnaryOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_unary::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> ReduceWordUnary<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith3ArgsWordUnaryOpKind<
                V<Word>,
                ReduceWordUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>,
{
    #[inline(always)]
    unsafe fn reduce_word_unary(&self, input: V<Word>, kind: WordUnaryOpKind, rep: WordRepresentation) -> V<Word> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_word_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, input, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceWordUnary<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith3ArgsWordUnaryOpKind<
                index::V<Word>,
                ReduceWordUnaryContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<usize>,
{
    #[inline(always)]
    unsafe fn reduce_word_unary(
        &self,
        input: index::V<Word>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_word_unary::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
        >(self, input, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceWordUnary<(), ()>: reduce_word_unary(&self, input: V<Word>, kind: WordUnaryOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_unary::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceWordUnary<(), ()>: reduce_word_unary(&self, input: V<Word>, kind: WordUnaryOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_unary_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceWordUnary<(), ()>: reduce_word_unary(&self, input: V<Word>, kind: WordUnaryOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_unary_2);

impl<T: Copy, U: Copy, V: Copy> ReduceFloatBinop<V, (), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4Args<
                index::V<Float>,
                ReduceFloatBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<Float32>
        + ReduceIfReachableConstant<Float64>
        + ReduceIfReachableFloatBinopFloat
        + ReduceIfReachableFloatUnaryFloat
        + ControlFlowHelperBindIf<T, U>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ControlFlowHelperFinishIfBlock<T, U>
        + ControlFlowHelperBindElse<T, U>
        + ControlFlowHelperEndIf<T, U>,
    VariableReducer<V>: SetVariable,
{
    #[inline(always)]
    unsafe fn reduce_float_binop(
        &self,
        lhs: index::V<Float>,
        rhs: index::V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_float_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            V,
        >(self, lhs, rhs, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceFloatBinop<(), (), ()>: reduce_float_binop(&self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, WasmLoweringReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>>>>);

impl<T: Copy, U: Copy, V: Copy> ReduceFloatBinop<V, (), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4Args<
                index::V<Float>,
                ReduceFloatBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<Float32>
        + ReduceIfReachableConstant<Float64>
        + ReduceIfReachableFloatBinopFloat
        + ReduceIfReachableFloatUnaryFloat
        + ControlFlowHelperBindIf<T, U>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ControlFlowHelperFinishIfBlock<T, U>
        + ControlFlowHelperBindElse<T, U>
        + ControlFlowHelperEndIf<T, U>,
    VariableReducer<V>: SetVariable,
{
    #[inline(always)]
    unsafe fn reduce_float_binop(
        &self,
        lhs: index::V<Float>,
        rhs: index::V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_float_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
            V,
        >(self, lhs, rhs, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> ReduceFloatBinop<U, V, W>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith4Args<
                index::V<Float>,
                ReduceFloatBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<Float32>
        + ReduceIfReachableConstant<Float64>
        + ReduceIfReachableFloatBinopFloat
        + ReduceIfReachableFloatUnaryFloat
        + ControlFlowHelperBindIf<U, V>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ControlFlowHelperFinishIfBlock<U, V>
        + ControlFlowHelperBindElse<U, V>
        + ControlFlowHelperEndIf<U, V>,
    VariableReducer<W>: SetVariable,
{
    #[inline(always)]
    unsafe fn reduce_float_binop(
        &self,
        lhs: index::V<Float>,
        rhs: index::V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> index::V<Float> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_float_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
            W,
        >(self, lhs, rhs, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceFloatBinop<(), (), ()>: reduce_float_binop(&self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, RequiredOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceFloatBinop<(), (), ()>: reduce_float_binop(&self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceFloatBinop<(), (), ()>: reduce_float_binop(&self, lhs: V<Float>, rhs: V<Float>, kind: FloatBinopOpKind, rep: FloatRepresentation) -> V<Float> = Self::reduce_float_binop_2);
rt::forward!(MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);
rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as ReduceWordBinop: reduce_word_binop(&self, left: V<Word>, right: V<Word>, kind: WordBinopOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_word_binop);

impl<T: Copy, U: Copy> ReduceOverflowCheckedBinop<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsOverflowCheckedBinopOpKind<
                V<Word>,
                ReduceOverflowCheckedBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>
        + ReduceIfReachableOverflowCheckedBinop<Word, V<Word>>
        + ReduceIfReachableWordBinop<Word, V<Word>>
        + ReduceIfReachableMakeTuple,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        &self,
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
        >(self, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(&self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> ReduceOverflowCheckedBinop<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsOverflowCheckedBinopOpKind<
                V<Word>,
                ReduceOverflowCheckedBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>
        + ReduceIfReachableOverflowCheckedBinop<Word, V<Word>>
        + ReduceIfReachableWordBinop<Word, V<Word>>
        + ReduceIfReachableMakeTuple,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        &self,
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
        >(self, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceOverflowCheckedBinop<U, V>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith4ArgsOverflowCheckedBinopOpKind<
                index::V<Word>,
                ReduceOverflowCheckedBinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<usize>
        + ReduceIfReachableOverflowCheckedBinop<Word, index::V<Word>>
        + ReduceIfReachableWordBinop<Word, index::V<Word>>
        + ReduceIfReachableMakeTuple,
{
    #[inline(always)]
    unsafe fn reduce_overflow_checked_binop(
        &self,
        left: index::V<Word>,
        right: index::V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> index::V<Tuple<Word, Word32>> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_overflow_checked_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
        >(self, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(&self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(&self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceOverflowCheckedBinop<(), ()>: reduce_overflow_checked_binop(&self, left: V<Word>, right: V<Word>, kind: OverflowCheckedBinopOpKind, rep: WordRepresentation) -> V<Tuple<Word, Word32>> = Self::reduce_overflow_checked_binop_2);

impl<T: Copy, U: Copy> ReduceWord64AddSub128Binop<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith5ArgsOpIndex<
                V<Word64>,
                ReduceWord64AddSub128BinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWord64Add3,
{
    #[inline(always)]
    unsafe fn reduce_word64_add_sub128_binop(
        &self,
        al: V<Word64>,
        ah: V<Word64>,
        bl: V<Word64>,
        bh: V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> V<Word64Pair> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_word64_add_sub128_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, al, ah, bl, bh, kind)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceWord64AddSub128Binop<(), ()>: reduce_word64_add_sub128_binop(&self, al: V<Word64>, ah: V<Word64>, bl: V<Word64>, bh: V<Word64>, kind: Word64AddSub128BinopOpKind) -> V<Word64Pair> = Self::reduce_word64_add_sub128_binop::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> ReduceWord64AddSub128Binop<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith5ArgsOpIndex<
                V<Word64>,
                ReduceWord64AddSub128BinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableWord64Add3,
{
    #[inline(always)]
    unsafe fn reduce_word64_add_sub128_binop(
        &self,
        al: V<Word64>,
        ah: V<Word64>,
        bl: V<Word64>,
        bh: V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> V<Word64Pair> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_word64_add_sub128_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, al, ah, bl, bh, kind)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceWord64AddSub128Binop<U, V>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith5ArgsOpIndex<
                index::V<Word64>,
                ReduceWord64AddSub128BinopContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableWord64Add3,
{
    #[inline(always)]
    unsafe fn reduce_word64_add_sub128_binop(
        &self,
        al: index::V<Word64>,
        ah: index::V<Word64>,
        bl: index::V<Word64>,
        bh: index::V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> index::V<Word64Pair> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_word64_add_sub128_binop::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
        >(self, al, ah, bl, bh, kind)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceWord64AddSub128Binop<(), ()>: reduce_word64_add_sub128_binop(&self, al: V<Word64>, ah: V<Word64>, bl: V<Word64>, bh: V<Word64>, kind: Word64AddSub128BinopOpKind) -> V<Word64Pair> = Self::reduce_word64_add_sub128_binop_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceWord64AddSub128Binop<(), ()>: reduce_word64_add_sub128_binop(&self, al: V<Word64>, ah: V<Word64>, bl: V<Word64>, bh: V<Word64>, kind: Word64AddSub128BinopOpKind) -> V<Word64Pair> = Self::reduce_word64_add_sub128_binop_2);

impl<T: Copy, U: Copy> ReduceComparisonWithLeft<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsComparisonOpKind<
                V<Any>,
                RegisterRepresentation,
                ReduceComparisonContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>
        + ReduceIfReachableWordBinop<Word, V<Word>>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ReduceIfReachableConstant<Float32>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>:
        Find<ComparisonOp, T, U, false, { OperationT::<ComparisonOp>::OPCODE as u8 }>,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        &self,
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
        >::reduce_comparison::<T, U>(self, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy> ReduceComparisonWithLeft<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsComparisonOpKind<
                V<Any>,
                RegisterRepresentation,
                ReduceComparisonContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableConstant<usize>
        + ReduceIfReachableWordBinop<Word, V<Word>>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ReduceIfReachableConstant<Float32>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>:
        Find<ComparisonOp, T, U, false, { OperationT::<ComparisonOp>::OPCODE as u8 }>,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        &self,
        left: V<Any>,
        right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_comparison::<T, U>(self, left, right, kind, rep)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceComparisonWithLeft<U, V>
    for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith4ArgsComparisonOpKind<
                index::V<Any>,
                RegisterRepresentation,
                ReduceComparisonContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableConstant<usize>
        + ReduceIfReachableWordBinop<Word, index::V<Word>>
        + ReduceIfReachableComparison<OpIndex, RegisterRepresentation>
        + ReduceIfReachableConstant<Float32>,
    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>:
        Find<ComparisonOp, U, V, false, { OperationT::<ComparisonOp>::OPCODE as u8 }>,
{
    #[inline(always)]
    unsafe fn reduce_comparison(
        &self,
        left: index::V<Any>,
        right: index::V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> index::V<Word32> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_comparison::<U, V>(
            self, left, right, kind, rep,
        )
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceComparisonWithLeft<(), ()>: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceComparisonWithLeft<(), ()>: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceComparisonWithLeft<(), ()>: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison_2);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceComparisonWithLeft<(), ()>: reduce_comparison(&self, left: V<Any>, right: V<Any>, kind: ComparisonOpKind, rep: RegisterRepresentation) -> V<Word32> = Self::reduce_comparison_assembler);

impl<T: Copy, U: Copy> ReduceShift<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsShiftOpKind<
                V<Word>,
                V<Word32>,
                ReduceShiftContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableUnreachable
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableShift<Word, V<Word>>
        + ReduceIfReachableWordBinop<Word, V<Word>>,
{
    #[inline(always)]
    unsafe fn reduce_shift(
        &self,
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
        >::reduce_shift::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>, T, U>(
            self, left, right, kind, rep,
        )
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceShift<(), ()>: reduce_shift(&self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> ReduceShift<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsShiftOpKind<
                V<Word>,
                V<Word32>,
                ReduceShiftContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableUnreachable
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableShift<Word, V<Word>>
        + ReduceIfReachableWordBinop<Word, V<Word>>,
{
    #[inline(always)]
    unsafe fn reduce_shift(
        &self,
        left: V<Word>,
        right: V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_shift::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>, T, U>(
            self, left, right, kind, rep,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceShift<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith4ArgsShiftOpKind<
                index::V<Word>,
                index::V<Word32>,
                ReduceShiftContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: ReduceIfReachableUnreachable
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableShift<Word, index::V<Word>>
        + ReduceIfReachableWordBinop<Word, index::V<Word>>,
{
    #[inline(always)]
    unsafe fn reduce_shift(
        &self,
        left: index::V<Word>,
        right: index::V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> index::V<Word> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_shift::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            U,
            V,
        >(self, left, right, kind, rep)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceShift<(), ()>: reduce_shift(&self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceShift<(), ()>: reduce_shift(&self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceShift<(), ()>: reduce_shift(&self, left: V<Word>, right: V<Word32>, kind: ShiftOpKind, rep: WordRepresentation) -> V<Word> = Self::reduce_shift_2);

pub trait ReduceBranch: Sized {
    unsafe fn reduce_branch(
        &self,
        cond: V<Word32>,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
        hint: BranchHint,
    ) -> V<None_>;
}

impl<T: Copy, U: Copy> copying_phase::ReduceBranch
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<V<Word32>, WordRepresentation>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableWordBinop<Word32, V<Word32>>
        + ReduceIfReachableGoto,
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >: ReduceBranch,
{
    #[inline(always)]
    unsafe fn reduce_branch(
        &self,
        condition: OpIndex,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
        hint: BranchHint,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_branch_2::<
            T,
            U,
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >(self, condition, if_true, if_false, hint)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as copying_phase::ReduceBranch: reduce_branch(&self, condition: OpIndex, if_true: Ptr<Block>, if_false: Ptr<Block>, hint: BranchHint) -> V<None_> = Self::reduce_branch_2::<AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor, LateLoadEliminationReducer<WasmCodeCoverageReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as copying_phase::ReduceBranch: reduce_branch(&self, condition: OpIndex, if_true: Ptr<Block>, if_false: Ptr<Block>, hint: BranchHint) -> V<None_> = Self::reduce_branch_3);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as copying_phase::ReduceBranch: reduce_branch(&self, condition: OpIndex, if_true: Ptr<Block>, if_false: Ptr<Block>, hint: BranchHint) -> V<None_> = Self::reduce_branch::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>);

impl<T: Copy, U: Copy> copying_phase::ReduceBranch
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableComparison<V<Word32>, WordRepresentation>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableWordBinop<Word32, V<Word32>>
        + ReduceIfReachableGoto,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsBlock<
                OpIndex,
                ReduceBranchContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
{
    #[inline(always)]
    unsafe fn reduce_branch(
        &self,
        condition: OpIndex,
        if_true: Ptr<Block>,
        if_false: Ptr<Block>,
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
        >(self, condition, if_true, if_false, hint)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as copying_phase::ReduceBranch: reduce_branch(&self, condition: OpIndex, if_true: Ptr<Block>, if_false: Ptr<Block>, hint: BranchHint) -> V<None_> = Self::reduce_branch::<AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface, ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>);
rt::forward!(MachineOptimizationReducerGraphEmitter as copying_phase::ReduceBranch: reduce_branch(&self, condition: OpIndex, if_true: Ptr<Block>, if_false: Ptr<Block>, hint: BranchHint) -> V<None_> = Self::reduce_branch::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>);

pub trait ReduceDeoptimizeIf: Sized {
    unsafe fn reduce_deoptimize_if(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_>;
}

impl<T: Copy, U: Copy> copying_phase::ReduceDeoptimizeIf
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >: ReduceDeoptimizeIf,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableDeoptimize
        + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableWordBinop<Word32, V<Word32>>,
{
    #[inline(always)]
    unsafe fn reduce_deoptimize_if(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_deoptimize_if_word32::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
            T,
            U,
        >(self, condition, frame_state, negated, parameters)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as copying_phase::ReduceDeoptimizeIf: reduce_deoptimize_if(&self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: Ptr<DeoptimizeParameters>) -> V<None_> = Self::reduce_deoptimize_if_word32::<LateLoadEliminationReducer<WasmCodeCoverageReducer>, AssemblerLateEscapeAnalysisReducerMemoryOptimizationReducer, List1GraphVisitor>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as copying_phase::ReduceDeoptimizeIf: reduce_deoptimize_if(&self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: Ptr<DeoptimizeParameters>) -> V<None_> = Self::reduce_deoptimize_if_2);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as copying_phase::ReduceDeoptimizeIf: reduce_deoptimize_if(&self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: Ptr<DeoptimizeParameters>) -> V<None_> = Self::reduce_deoptimize_if::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer, AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase>);

impl<T: Copy, U: Copy> copying_phase::ReduceDeoptimizeIf
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith4ArgsBool<
                V<Word32>,
                V<EagerFrameState>,
                ReduceDeoptimizeIfContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: ReduceIfReachableDeoptimize
        + ReduceIfReachableComparison<V<Word32>, WordRepresentation>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableWordBinop<Word32, V<Word32>>,
{
    #[inline(always)]
    unsafe fn reduce_deoptimize_if(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_deoptimize_if::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            T,
            U,
        >(self, condition, frame_state, negated, parameters)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as copying_phase::ReduceDeoptimizeIf: reduce_deoptimize_if(&self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: Ptr<DeoptimizeParameters>) -> V<None_> = Self::reduce_deoptimize_if::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>, AssemblerMachineOptimizationReducerMemoryOptimizationReducer, List1AssemblerOpInterface>);
rt::forward!(MachineOptimizationReducerGraphEmitter as copying_phase::ReduceDeoptimizeIf: reduce_deoptimize_if(&self, condition: V<Word32>, frame_state: V<EagerFrameState>, negated: bool, parameters: Ptr<DeoptimizeParameters>) -> V<None_> = Self::reduce_deoptimize_if::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>, AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer>);

pub trait ReduceTrapIf: Sized {
    unsafe fn reduce_trap_if(
        &self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        negated: bool,
        trap_id: TrapId,
    ) -> V<None_>;
}

pub trait ReduceSelect: Sized {
    unsafe fn reduce_select(
        &self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any>;
}

impl<T: Copy, U: Copy> copying_phase::ReduceSelect
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    BranchEliminationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >: ReduceSelect,
{
    #[inline(always)]
    unsafe fn reduce_select(
        &self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_select_2::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >(self, cond, vtrue, vfalse, rep, hint, implem)
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as copying_phase::ReduceSelect: reduce_select(&self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select_2::<LateLoadEliminationReducer<WasmCodeCoverageReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as copying_phase::ReduceSelect: reduce_select(&self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select_3);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as copying_phase::ReduceSelect: reduce_select(&self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>);

impl<T: Copy, U: Copy> copying_phase::ReduceSelect
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith6Args<
                V<Word32>,
                V<Any>,
                V<Any>,
                ReduceSelectContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
                0,
            >,
{
    #[inline(always)]
    unsafe fn reduce_select(
        &self,
        cond: V<Word32>,
        vtrue: V<Any>,
        vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_select::<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>(
            self, cond, vtrue, vfalse, rep, hint, implem,
        )
    }
}

rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as copying_phase::ReduceSelect: reduce_select(&self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select::<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>);
rt::forward!(MachineOptimizationReducerGraphEmitter as copying_phase::ReduceSelect: reduce_select(&self, cond: V<Word32>, vtrue: V<Any>, vfalse: V<Any>, rep: RegisterRepresentation, hint: BranchHint, implem: SelectOpImplementation) -> V<Any> = Self::reduce_select::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>);

impl<T: Copy, U: Copy> ReduceStaticAssert<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith2ArgsStr<
                V<Word32>,
                ReduceStaticAssertContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
{
    #[inline(always)]
    unsafe fn reduce_static_assert(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> {
        MachineOptimizationReducer::<
            BranchEliminationReducer<
                EmitProjectionReducer<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
        >::reduce_static_assert::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >(self, condition, source)
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceStaticAssert<(), ()>: reduce_static_assert(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> = Self::reduce_static_assert::<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>);

impl<T: Copy, U: Copy> ReduceStaticAssert<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith2ArgsStr<
                V<Word32>,
                ReduceStaticAssertContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
                >,
            >,
{
    #[inline(always)]
    unsafe fn reduce_static_assert(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_static_assert::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >(self, condition, source)
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceStaticAssert<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith2ArgsStr<
                index::V<Word32>,
                ReduceStaticAssertContinuation<
                    ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
                >,
            >,
{
    #[inline(always)]
    unsafe fn reduce_static_assert(&self, condition: index::V<Word32>, source: Ptr<i8>) -> index::V<None_> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_static_assert::<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >(self, condition, source)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceStaticAssert<(), ()>: reduce_static_assert(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> = Self::reduce_static_assert::<ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceStaticAssert<(), ()>: reduce_static_assert(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> = Self::reduce_static_assert_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceStaticAssert<(), ()>: reduce_static_assert(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> = Self::reduce_static_assert_2);

pub trait ReduceSwitch: Sized {
    unsafe fn reduce_switch(
        &self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: Ptr<Block>,
        default_hint: BranchHint,
    ) -> V<None_>;
}

impl<T: Copy, U: Copy> ReduceStore<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableShift<Word, V<Word>> + ReduceIfReachableStore,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith11Args<
            ReduceStoreContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_store(
        &self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_2<u8>,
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
        >::reduce_store::<T, U, ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>(
            self,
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

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceStore<(), ()>: reduce_store(&self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>);

impl<T: Copy, U: Copy> ReduceStore<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableShift<Word, V<Word>> + ReduceIfReachableStore,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith11Args<
            ReduceStoreContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_store(
        &self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_2<u8>,
        offset: i32,
        element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> V<None_> {
        MachineOptimizationReducer::<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >::reduce_store::<T, U, ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>(
            self,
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

impl<T: Copy, U: Copy, V: Copy> ReduceStore<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>:
        ReduceIfReachableConstant<usize> + ReduceIfReachableShift<Word, index::V<Word>> + ReduceIfReachableStore,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith11Args<
            ReduceStoreContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_store(
        &self,
        base_idx: OpIndex,
        index: OptionalOpIndex,
        value: OpIndex,
        kind: LoadOpKind,
        stored_rep: MemoryRepresentation,
        write_barrier: WriteBarrierKind,
        memory_order: optional_2<u8>,
        offset: i32,
        element_scale: u8,
        maybe_initializing_or_transitioning: bool,
        maybe_trusted_pointer_tag: TrustedPointerTag,
    ) -> index::V<None_> {
        MachineOptimizationReducer::<MemoryOptimizationReducer<T>>::reduce_store::<
            U,
            V,
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
        >(
            self,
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

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceStore<(), ()>: reduce_store(&self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceStore<(), ()>: reduce_store(&self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceStore<(), ()>: reduce_store(&self, base_idx: OpIndex, index: OptionalOpIndex, value: OpIndex, kind: LoadOpKind, stored_rep: MemoryRepresentation, write_barrier: WriteBarrierKind, memory_order: optional_2<u8>, offset: i32, element_scale: u8, maybe_initializing_or_transitioning: bool, maybe_trusted_pointer_tag: TrustedPointerTag) -> V<None_> = Self::reduce_store_2);

impl<T: Copy, U: Copy> ReduceLoad<(), ()>
    for MachineOptimizationReducer<
        BranchEliminationReducer<
            EmitProjectionReducer<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: CanonicalizeEmbeddedBuiltinsConstantIfNeeded
        + ReduceIfReachableConstant<ConstantOpStorage>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableLoad,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith7Args<
            ReduceLoadContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_load(
        &self,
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
        >::reduce_load::<T, U, ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>(
            self,
            base_idx,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_scale,
        )
    }
}

rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceLoad<(), ()>: reduce_load(&self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load::<AssemblerWasmLoweringReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>);

impl<T: Copy, U: Copy> ReduceLoad<(), ()>
    for MachineOptimizationReducer<
        EmitProjectionReducer<
            ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
        >,
    >
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>: CanonicalizeEmbeddedBuiltinsConstantIfNeeded
        + ReduceIfReachableConstant<ConstantOpStorage>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableLoad,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>:
        ReduceOperationWith7Args<
            ReduceLoadContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_load(
        &self,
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
        >::reduce_load::<T, U, ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<T, U>>>>>>(
            self,
            base_idx,
            index,
            kind,
            loaded_rep,
            result_rep,
            offset,
            element_scale,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> ReduceLoad<U, V> for MachineOptimizationReducer<MemoryOptimizationReducer<T>>
where
    AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>: CanonicalizeEmbeddedBuiltinsConstantIfNeeded
        + ReduceIfReachableConstant<ConstantOpStorage>
        + ReduceIfReachableConstant<usize>
        + ReduceIfReachableLoad,
    EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>>:
        ReduceOperationWith7Args<
            ReduceLoadContinuation<
                ValueNumberingReducer<AssemblerOpInterface<ReducerBase<GraphEmitter<StackBottom<U, V>>>>>,
            >,
        >,
{
    #[inline(always)]
    unsafe fn reduce_load(
        &self,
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
        >(self, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale)
    }
}

rt::forward!(MachineOptimizationReducerGraphEmitter as ReduceLoad<(), ()>: reduce_load(&self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load::<AssemblerTurbolevEarlyLoweringReducer, List1RequiredOptimizationReducer, ValueNumberingReducer<AssemblerOpInterfaceTurbolevEarlyLoweringReducer>>);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceLoad<(), ()>: reduce_load(&self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load_2);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceLoad<(), ()>: reduce_load(&self, base_idx: OpIndex, index: OptionalOpIndex, kind: LoadOpKind, loaded_rep: MemoryRepresentation, result_rep: RegisterRepresentation, offset: i32, element_scale: u8) -> OpIndex = Self::reduce_load_2);
rt::forward!(MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLateLoadEliminationReducer>>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<BranchEliminationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerBranchEliminationReducer>>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
#[cfg(feature = "unittests")]
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceWasmLoweringReducerMachineOptimizationReducer>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceIfElseCascadeToSwitchReducer>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateEscapeAnalysisReducerValueNumberingReducer>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLateLoadEliminationReducerMachineOptimizationReducer>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopPeelingReducerMachineOptimizationReducer>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceLoopStackCheckElisionReducerLoopUnrollingReducer>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerValueNumberingReducer>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceWasmLoweringReducerStringEscapeAnalysisReducer>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<BranchEliminationReducer<LateLoadEliminationReducer<WasmCodeCoverageReducer>>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);
rt::forward!(MachineOptimizationReducer<MemoryOptimizationReducer<EmitProjectionReducer<ValueNumberingReducer<AssemblerOpInterfaceMachineOptimizationReducerMemoryOptimizationReducer>>>> as ReduceSimd256Extract128Lane: reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> = Self::reduce_simd256_extract128_lane);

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
