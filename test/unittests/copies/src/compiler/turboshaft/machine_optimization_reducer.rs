// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-optimization-reducer.h

use crate::lib::array::array;
use crate::lib::math::{
    abs, abs_f64, ceil_2, floor, isfinite, isfinite_f64, isnan, isnan_f64, isnormal, isnormal_f64, nearbyint, sqrt,
    trunc,
};
use crate::lib::optional::{NULLOPT, OptionalMoveBaseBitfieldCheck_2, OptionalWord32, optional, optional_2};
use crate::lib::utility::swap_ref;
use crate::src::base::bits::{
    count_trailing_zeros, count_trailing_zeros64, is_power_of_two_usize, rotate_left32, rotate_left64, rotate_right32,
    rotate_right64, signed_add_overflow32, signed_add_overflow64, signed_div32, signed_div64, signed_mod32,
    signed_mod64, signed_mul_high32, signed_mul_high64, signed_mul_overflow32, signed_mul_overflow64,
    signed_sub_overflow32, signed_sub_overflow64, unsigned_div32, unsigned_div64, unsigned_mod32, unsigned_mod64,
    unsigned_mul_high32, unsigned_mul_high64, which_power_of_two,
};
use crate::src::base::division_by_constant::{unsigned_division_by_constant_u32, unsigned_division_by_constant_usize};
use crate::src::base::flags::FlagsFooEnum;
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::Double;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{BranchHint, SIMD256_SIZE, has_smi_tag};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId, negate_branch_hint};
use crate::src::compiler::globals::MAX_DOUBLE_REPRESENTABLE_INT64;
use crate::src::compiler::heap_refs::{ArrowOperatorHelper, HeapObjectRef, MapRef, ObjectRef, StringRef};
use crate::src::compiler::js_heap_broker::{UnparkedScopeIfNeeded, try_make_ref, try_make_ref_handle_heap_object};
use crate::src::compiler::turboshaft::utils;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterface, ConditionWithHint, ControlFlowHelperIfState,
    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
    EmitProjectionReducerMachineOptimizationReducer, GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
    GraphEmitterMachineOptimizationReducerGraphVisitor, ReducerBase,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, ConstOrVWord32, ConstOrVWord64, EagerFrameState, FloatWithBits, None_, OpIndex, OptionalOpIndex, OptionalV,
    TupleWord, TupleWord64Word64, UntaggedUnion, UntaggedUnionFloat32, UntaggedUnionWord32, V, VAnyOrNone, VUntagged,
    WordWithBits,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    BitfieldCheck, MachineOptimizationReducer, MachineOptimizationReducerReduceComparisonClosure,
    MachineOptimizationReducerReduceSignedDivClosure, MachineOptimizationReducerReduceUnsignedDivClosure,
    SIGNALLING_NAN_POSSIBLE,
};
use crate::src::compiler::turboshaft::operation_matcher::{
    OperationMatcher, OptionMatch, ValueMatch, ValueMatchWord, ValueMatchWord32, ValueMatchWord64,
};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOpAssumption, ChangeOpKind, ComparisonOpKind, ConstantOp, ConstantOpKind, FloatBinopOp,
    FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind, LoadOp, LoadOpKind, OPERATION_T_OPCODE,
    OP_MASK_T_MASK_1095216660735, OP_MASK_T_MASK_281470681743615, OpMaskT1099511627840, OpMaskT17179869266, Operation,
    OperationT, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind, SelectOp, SelectOpImplementation, ShiftOp,
    ShiftOpKind, Simd256ConstantOp, SupportedOperations, SwitchOpCase, TaggedBitcastOp, TaggedBitcastOpKind,
    Word64AddSub128BinopOp, Word64AddSub128BinopOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::phase::PipelineData;
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MultiSwitch, RegisterRepresentation, RegisterRepresentationEnum,
    WordRepresentation, WordRepresentationEnum, eq, eq_memory_representation, ne,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::{
    UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
    UniformReducerAdapterMachineOptimizationReducer,
};
use crate::src::compiler::turboshaft::utils::{
    MultiSwitchIntegral, all_of, any_of, any_of_2, any_of_3, eq_3, eq_4, eq_register_representation, multi,
    should_skip_optimization_step,
};
use crate::src::compiler::turboshaft::variable_reducer::{
    VariableReducer,
    VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer,
};
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::{
    count_leading_zeros_u32, count_leading_zeros_usize, count_population_u32, count_population_usize,
    count_trailing_zeros_isize, count_trailing_zeros_u32, is_power_of_two_isize, is_power_of_two_u32,
    reverse_bytes_u32, reverse_bytes_usize, unsigned, which_power_of_two_isize,
};
use crate::src::copies::base::division_by_constant::{signed_division_by_constant_i32, signed_division_by_constant_isize};
use crate::src::copies::lib::optional::{eq_bool, ne_v_bool};
use crate::src::handles::handles::Handle;
use crate::src::numbers::conversions::{double_to_float32, double_to_float32_no_inline, double_to_int32_no_inline};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::heap_object::{HeapObject, is_string_heap_object};
use crate::src::objects::map::Map;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{abs_isize, js_max_f32, js_max_f64, js_min_f32, js_min_f64, modulo};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducerMachineOptimizationReducer, AssemblerMachineOptimizationReducer,
};
use rt::offset_of;

impl MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer::construct::<(), ()>(
            this as *mut EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
        );
        (*this).broker =
            PipelineData::broker(AssemblerBranchEliminationReducerMachineOptimizationReducer::data(Self::asm(this)));
        (*this).matcher = AssemblerOpInterface::<
            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
        >::matcher(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *const AssemblerOpInterface<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >,
        );
        (*this).ensure_deterministic_nan =
            PipelineData::is_wasm(AssemblerBranchEliminationReducerMachineOptimizationReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerBranchEliminationReducerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>())
            as *mut AssemblerBranchEliminationReducerMachineOptimizationReducer
    }

    // TODO(mslekova): Implement ReduceSelect and ReducePhi,
    // by reducing `(f > 0) ? f : -f` to `fabs(f)`.

    #[inline]
    pub unsafe fn reduce_change(
        this: *mut Self,
        mut input: VUntagged,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> VUntagged {
        if should_skip_optimization_step() {
            return VUntagged::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_change_3::<
                    VUntagged,
                    RegisterRepresentation,
                    RegisterRepresentation,
                    { OperationT::<ChangeOp>::OPCODE as u8 },
                >(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    input,
                    kind,
                    assumption,
                    from,
                    to,
                ),
            );
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input = VUntagged::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<
                    UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
                >(input)),
            ));
        }
        let mut value: usize = 0;
        if from.base.is_word()
            && (*(*this).matcher).match_integral_word_constant_usize(
                V::<Any>::from_v_untagged(input),
                WordRepresentation::with_rep(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi::<
                ChangeOpKind,
                RegisterRepresentation,
                RegisterRepresentation,
                MultiSwitch<RegisterRepresentation>,
                { MultiSwitchIntegral::<ChangeOpKind, 16>::MAX_VALUE },
                MultiSwitchIntegral<ChangeOpKind, 16>,
            >(kind, from, to)
            {
                139 => {
                    return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word64_constant_isize(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        value as i32 as isize,
                    ));
                }
                138 => {
                    return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word64_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        value as u32 as usize,
                    ));
                }
                269 => {
                    return VUntagged::from_v_float32(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        Float32::from_bits(value as u32),
                    ));
                }
                413 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float64_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        Float64::from_bits(value),
                    ));
                }
                390 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        value as i32 as f64,
                    ));
                }
                406 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        value as isize as f64,
                    ));
                }
                391 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        value as u32 as f64,
                    ));
                }
                28 => {
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        value as u32,
                    ));
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v_untagged(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return VUntagged::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    Float32::get_scalar(&raw const value) as f64,
                ));
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word32_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    value.get_bits(),
                ));
            }
        }
        let mut value = Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && (*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v_untagged(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return VUntagged::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    double_to_float32_no_inline(Float64::get_scalar(&raw const value)),
                ));
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word64_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    bit_cast::<Float64, usize>(&raw const value),
                ));
            }
            if matches!(kind, ChangeOpKind::SignedFloatTruncateOverflowToMin) {
                let truncated: f64 = rt::math::trunc(Float64::get_scalar(&raw const value));
                if eq(to.base, WordRepresentation::word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= MAX_DOUBLE_REPRESENTABLE_INT64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word64_constant_isize(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        result,
                    ));
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        result,
                    ));
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    double_to_int32_no_inline(Float64::get_scalar(&raw const value)),
                ));
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word32_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    (value.get_bits() >> 32) as u32,
                ));
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word32_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    value.get_bits() as u32,
                ));
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_untagged(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return VUntagged::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    value as f64,
                ));
            }
        }
        let input_op = (*(*this).matcher).get(VAnyOrNone::from_v_untagged(input));
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(input_op);
        if !change_op.is_null() {
            if eq((*change_op).from.base, to.base)
                && eq((*change_op).to.base, from.base)
                && ChangeOp::is_reversible_by(change_op, kind, SIGNALLING_NAN_POSSIBLE)
            {
                return ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change_op);
            }
        }
        VUntagged::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_change_3::<
                VUntagged,
                RegisterRepresentation,
                RegisterRepresentation,
                { OperationT::<ChangeOp>::OPCODE as u8 },
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                input,
                kind,
                assumption,
                from,
                to,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64(
        this: *mut Self,
        hi_word32: V<WordWithBits<32>>,
        lo_word32: V<WordWithBits<32>>,
    ) -> V<FloatWithBits<64>> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_bitcast_word32_pair_to_float64_word32(this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, hi_word32, lo_word32));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher)
            .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(hi_word32), &raw mut hi)
            && (*(*this).matcher)
                .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, bit_cast::<usize, f64>(&(((hi as usize) << 32) | lo as usize)));
        }
        V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_bitcast_word32_pair_to_float64_word32(this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast(
        this: *mut Self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_tagged_bitcast_any(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    input,
                    from,
                    to,
                    kind,
                ),
            );
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = (*(*this).matcher)
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(
                input,
            ));
        if !input_bitcast.is_null() {
            if eq_register_representation(
                all_of::new(&raw const (*input_bitcast).to, &raw const from),
                RegisterRepresentation::word_ptr(),
            ) && eq_register_representation(
                all_of::new(&raw const (*input_bitcast).from, &raw const to),
                RegisterRepresentation::tagged(),
            ) {
                return V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast = (*(*this).matcher)
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(
                input,
            ));
        if !input_bitcast.is_null()
            && to.base.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!((*input_bitcast).kind, TaggedBitcastOpKind::Smi))
        {
            if eq((*input_bitcast).from.base, to.base) {
                return V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
            if eq((*input_bitcast).from.base, RegisterRepresentation::word32().base) {
                return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::change_uint32_to_uint64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_op_index(TaggedBitcastOp::input(input_bitcast)),
                ));
            }
            return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::truncate_word64_to_word32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                ConstOrVWord64::from_op_index(TaggedBitcastOp::input(input_bitcast)),
            ));
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.base.is_word() {
            let cst =
                (*(*this).matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(input));
            if !cst.is_null() {
                if matches!((*cst).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            ConstantOp::integral(cst),
                        ));
                    } else {
                        return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word32_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            ConstantOp::integral(cst) as u32,
                        ));
                    }
                }
            }
        }
        let cst =
            (*(*this).matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::is_integral(cst) && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(ConstantOp::integral(cst) as u32) {
                    return V::from_v_smi(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::smi_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        TaggedSmi::with_ptr(ConstantOp::integral(cst)),
                    ));
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!((*cst).kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        ConstantOp::smi(cst).base.ptr() as u32,
                    ));
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word64_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        ConstantOp::smi(cst).base.ptr(),
                    ));
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_tagged_bitcast_any(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                input,
                from,
                to,
                kind,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        this: *mut Self,
        input: V<UntaggedUnionFloat32>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<UntaggedUnionFloat32> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_float_unary_2::<
                    V<UntaggedUnionFloat32>,
                >(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    input,
                    kind,
                    rep,
                ),
            );
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(input), &raw mut f32_k)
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
            if !isnan(result) {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    f32::NAN,
                ));
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(input), &raw mut f64_k)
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
                if !isnan_f64(result) {
                    return V::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        result,
                    ));
                }
                if !(*this).ensure_deterministic_nan {
                    return V::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        f64::NAN,
                    ));
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_float_unary_2::<
                V<UntaggedUnionFloat32>,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, input, kind, rep
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_unary(
        this: *mut Self,
        mut input: V<UntaggedUnionWord32>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_word_unary_2::<
                    V<UntaggedUnionWord32>,
                >(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    input,
                    kind,
                    rep,
                ),
            );
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = Self::try_remove_word32_to_word64_conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v(input), &raw mut w32_k)
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        reverse_bytes_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::CountLeadingZeros => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        count_leading_zeros_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::CountTrailingZeros => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        count_trailing_zeros_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::PopCount => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        count_population_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::SignExtend8 => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        w32_k as i8 as i32,
                    ));
                }
                WordUnaryOpKind::SignExtend16 => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        w32_k as i16 as i32,
                    ));
                }
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && (*(*this).matcher).match_integral_word64_constant(V::<Any>::from_v(input), &raw mut w64_k)
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            reverse_bytes_usize(w64_k),
                        ));
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            count_leading_zeros_usize(w64_k) as usize,
                        ));
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            count_trailing_zeros(w64_k) as usize,
                        ));
                    }
                    WordUnaryOpKind::PopCount => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            count_population_usize(w64_k) as usize,
                        ));
                    }
                    WordUnaryOpKind::SignExtend8 => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word64_constant_isize(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            w64_k as i8 as isize,
                        ));
                    }
                    WordUnaryOpKind::SignExtend16 => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word64_constant_isize(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            w64_k as i16 as isize,
                        ));
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_word_unary_2::<
                V<UntaggedUnionWord32>,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, input, kind, rep
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<UntaggedUnionFloat32>,
        rhs: V<UntaggedUnionFloat32>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<UntaggedUnionFloat32> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_float_binop_2::<
                    V<UntaggedUnionFloat32>,
                >(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    lhs,
                    rhs,
                    kind,
                    rep,
                ),
            );
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_float(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_float(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(rhs), &raw mut _2)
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
            if !isnan(result) {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    f32::NAN,
                ));
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(rhs), &raw mut _2)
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
            if !isnan_f64(result) {
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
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
            if ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v_float(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v_float(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    f32::NAN,
                ));
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v_float(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v_float(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    f64::NAN,
                ));
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_float(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 2.0) {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float_add(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -1.0) {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float_negate(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -1.0) {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float_negate(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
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
                    if (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::float_mul(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                lhs,
                                V::<UntaggedUnionFloat32>::from_op_index(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::float_constant(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    recip as f64,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                } else {
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::float_mul(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                lhs,
                                V::<UntaggedUnionFloat32>::from_op_index(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::float_constant(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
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
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.0) {
                    return V::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        f64::NAN,
                        rep,
                    ));
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        1.0,
                        rep,
                    ));
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::float_mul(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::new_loop_invariant_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer, rep.base.base);
                    {
                        let mut state = rt::room!(
                            ControlFlowHelperIfState<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >
                        );
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::control_flow_helper_end_if_branch_elimination_reducer(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::control_flow_helper_bind_if(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, ConditionWithHint::new_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float_less_than_or_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, lhs.base, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::set_variable::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer, result, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, f64::INFINITY, rep));
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::control_flow_helper_bind_else(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::set_variable::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer, result, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float_sqrt(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, lhs, V::<UntaggedUnionFloat32>::from_op_index(AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0.0, rep)), rep), rep).base);
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::control_flow_helper_finish_if_block_branch_elimination_reducer(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    &raw mut state,
                                );
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::from_op_index(VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer::get_variable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut VariableReducerStackBottomGraphEmitterReducerBaseAssemblerOpInterfaceEmitProjectionReducerMachineOptimizationReducerBranchEliminationReducer, result));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<UntaggedUnionFloat32>::new();
            let mut b = V::<UntaggedUnionFloat32>::new();
            let mut c = V::<UntaggedUnionFloat32>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::<Any>::from_v_float(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::<Any>::from_v_float(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(b), -0.0)
            {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::float_round_up(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float_negate(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, rhs, rep);
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_float_binop_2::<
                V<UntaggedUnionFloat32>,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                lhs,
                rhs,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_word_binop_3::<
                    V<UntaggedUnionWord32>,
                >(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    left,
                    right,
                    kind,
                    rep,
                ),
            );
        }
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(right))
        {
            return Self::reduce_word_binop(this, right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(left),
            rep,
            &raw mut _1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(right),
            rep,
            &raw mut _2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                WordBinopOpKind::Add => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        _1.wrapping_add(_2),
                        rep,
                    );
                }
                WordBinopOpKind::Mul => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        _1.wrapping_mul(_2),
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseAnd => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        _1 & _2,
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseOr => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        _1 | _2,
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseXor => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        _1 ^ _2,
                        rep,
                    );
                }
                WordBinopOpKind::Sub => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        _1.wrapping_sub(_2),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut right_bitfield = BitfieldCheck::detect(
                (*this).matcher,
                AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm(this)),
                right,
            );
            if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::to_bool_4(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::detect(
                    (*this).matcher,
                    AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm(this)),
                    left,
                );
                if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::to_bool_4(&raw const left_bitfield) {
                    let mut combined_bitfield = BitfieldCheck::try_combine(
                        optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                            &raw mut left_bitfield,
                        ),
                        *optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::deref_mut_4(
                            &raw mut right_bitfield,
                        ),
                    );
                    if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::to_bool_4(
                        &raw const combined_bitfield,
                    ) {
                        let mut source = (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                            &raw mut combined_bitfield,
                        ))
                        .source;
                        if (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                            &raw mut combined_bitfield,
                        ))
                        .truncate_from_64_bit
                        {
                            source = V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::truncate_word64_to_word32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                ConstOrVWord64::from_v(V::<WordWithBits<64>>::cast::<UntaggedUnionWord32>(source)),
                            ));
                        }
                        return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_bitwise_and(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(source)),
                                ConstOrVWord32::new(
                                    (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                                        &raw mut combined_bitfield,
                                    ))
                                    .mask,
                                ),
                            )),
                            ConstOrVWord32::new(
                                (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                                    &raw mut combined_bitfield,
                                ))
                                .masked_value,
                            ),
                        ));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<UntaggedUnionWord32>::new();
            let mut _1 = V::<UntaggedUnionWord32>::new();
            if WordBinopOp::is_associative(kind)
                && OperationMatcher::match_word_binop::<ValueMatchWord>(
                    (*this).matcher,
                    V::<Any>::from_v(left),
                    ValueMatchWord::new(&raw mut a),
                    ValueMatchWord::new(&raw mut _1),
                    OptionMatch::<WordBinopOpKind>::from_value(kind),
                    OptionMatch::<WordRepresentation>::from_value(rep),
                )
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher).get(VAnyOrNone::from_v(left))).saturated_use_count.is(0) {
                    return Self::reduce_word_binop(
                        this,
                        a,
                        Self::reduce_word_binop(this, _1, _2, kind, rep),
                        kind,
                        rep,
                    );
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return Self::reduce_word_binop(
                        this,
                        left,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            right_value.wrapping_neg(),
                            rep,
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
                        return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(left)),
                            ConstOrVWord32::new(0),
                        ));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<UntaggedUnionWord32>::new();
                    let mut y = V::<UntaggedUnionWord32>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::match_bitwise_xor(
                            (*this).matcher,
                            V::<Any>::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v(y), rep, &raw mut k)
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
                    let mut x = V::<UntaggedUnionWord32>::new();
                    let mut y = V::<UntaggedUnionWord32>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if OperationMatcher::match_bitwise_and::<UntaggedUnionWord32, ValueMatchWord>(
                        (*this).matcher,
                        V::<Any>::from_v(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher).match_integral_word_constant_usize(
                        V::<Any>::from_v(y),
                        rep,
                        &raw mut _1,
                        std::ptr::null_mut::<isize>(),
                    ) && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_bitwise_or(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            x,
                            right,
                            rep,
                        );
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            0,
                            rep,
                        );
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_sub(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                0,
                                rep,
                            ),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::shift_left(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            left,
                            ConstOrVWord32::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<UntaggedUnionWord32> = if Self::is_word32_converted_to_word64(
                            this,
                            V::<Any>::from_v(left),
                            std::ptr::null_mut::<optional<bool>>(),
                        ) {
                            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(
                                Self::undo_word32_to_word64_conversion(this, left),
                            )
                        } else {
                            left
                        };
                        let mut a = V::<UntaggedUnionWord32>::new();
                        let mut b = V::<UntaggedUnionWord32>::new();
                        if OperationMatcher::match_word_add::<UntaggedUnionWord32, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::word32(),
                        ) && a.base.eq(b.base)
                        {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                0,
                                rep,
                            );
                        }
                        // CMP & 1  =>  CMP
                        if Self::is_bit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::try_match_heap_object(this, V::<Any>::from_v(left), 0) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                1,
                                rep,
                            );
                        } else if Operation::is_op_mask_t::<
                            { OP_MASK_T_MASK_1095216660735 },
                            { OpMaskT17179869266::VALUE },
                        >(
                            AssemblerBranchEliminationReducerMachineOptimizationReducer::get(
                                Self::asm(this),
                                left.base,
                            ),
                        ) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                0,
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
                        let mut x = V::<UntaggedUnionWord32>::new();
                        let mut y = V::<UntaggedUnionWord32>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher).match_constant_left_shift(
                            V::<Any>::from_v(left),
                            &raw mut x,
                            rep,
                            &raw mut l,
                        ) && l >= k_2
                        {
                            return left;
                        }
                        if OperationMatcher::match_word_add::<UntaggedUnionWord32, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(y),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word_constant(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        l,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<UntaggedUnionWord32>::new();
                            let mut x2 = V::<UntaggedUnionWord32>::new();
                            let mut y1 = V::<UntaggedUnionWord32>::new();
                            let mut y2 = V::<UntaggedUnionWord32>::new();
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                V::<Any>::from_v(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(x2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    x,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        y,
                                        right,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                V::<Any>::from_v(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(y2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if (*(*this).matcher).match_constant_left_shift(
                                V::<Any>::from_v(x),
                                &raw mut x1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    x,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        y,
                                        right,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if (*(*this).matcher).match_constant_left_shift(
                                V::<Any>::from_v(y),
                                &raw mut y1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    y,
                                    rep,
                                );
                            }
                        } else if OperationMatcher::match_word_mul(
                            (*this).matcher,
                            V::<Any>::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(y),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return Self::reduce_signed_div(this, left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return Self::reduce_unsigned_div(this, left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4::<isize, i32>(right_value_signed, any_of_3::<i32>::new(&0, &1, &-1)) {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            0,
                            rep,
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
                        let m = AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::shift_right_logical(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::shift_right_arithmetic(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                left,
                                ConstOrVWord32::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            ConstOrVWord32::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_sub(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_bitwise_and(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    left,
                                    m,
                                    rep,
                                ),
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word_constant(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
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
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_sub(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        left,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_mul(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::int_div(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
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
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            0,
                            rep,
                        );
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_bitwise_and(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            left,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                right_value.wrapping_sub(1),
                                rep,
                            ),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_sub(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        left,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_mul(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            right,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::uint_div(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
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
            let mut x = V::<UntaggedUnionWord32>::new();
            let mut y = V::<UntaggedUnionWord32>::new();
            let mut zero = V::<UntaggedUnionWord32>::new();
            // (0 - x) + y => y - x
            if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v(zero))
            {
                y = right;
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word_sub(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    y,
                    x,
                    rep,
                );
            }
            // x + (0 - y) => x - y
            if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v(zero))
            {
                x = left;
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word_sub(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    x,
                    y,
                    rep,
                );
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher).match_zero(V::<Any>::from_v(left))
            && eq_3::<WordBinopOpKind>(
                kind,
                any_of_2::<WordBinopOpKind>::new(
                    &WordBinopOpKind::SignedDiv,
                    &WordBinopOpKind::UnsignedDiv,
                    &WordBinopOpKind::UnsignedMod,
                    &WordBinopOpKind::SignedMod,
                ),
            )
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0, rep);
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
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        0,
                        rep,
                    );
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        0,
                        rep,
                    );
                    let result = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        ConstOrVWord32::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            V::<Any>::from_v(left),
                            V::<Any>::from_v(zero),
                            rep.base,
                        )),
                        ConstOrVWord32::new(0),
                    );
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::zero_extend_word32_to_rep(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        result,
                        rep,
                    );
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let mut ror = Self::try_reduce_to_ror(this, left, right, kind, rep);
        if ror.to_bool() {
            return *optional::<V<UntaggedUnionWord32>>::deref_mut(&raw mut ror);
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_word_binop_3::<
                V<UntaggedUnionWord32>,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_reduce_ror_in_tree(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional<V<UntaggedUnionWord32>> {
        // Traces tree of XOR or OR operations to find pairs of shifts that form
        // a rotation, and reduces them.
        //
        // Examples for 32-bit with another operand 'z':
        //   ((x << y) ^ z) ^ (x >>> (32 - y))  =>  (x ror (32 - y)) ^ z
        //   ((x << y) | z) | (x >>> (32 - y))  =>  (x ror (32 - y)) | z

        let max_operands: usize = 8;
        rt::object!(SmallVector<OpIndex, 8>, operands = <SmallVector<OpIndex, 8>>::construct_3());
        rt::object!(SmallVector<OpIndex, 8>, worklist = <SmallVector<OpIndex, 8>>::construct_3());
        <SmallVector<OpIndex, 8>>::push_back(worklist, left.base);
        <SmallVector<OpIndex, 8>>::push_back(worklist, right.base);
        let mut has_shl = false;
        let mut has_shr = false;
        // Searching for a tree of XORs (or ORs).
        while !<SmallVector<OpIndex, 8>>::empty(worklist) && <SmallVector<OpIndex, 8>>::size(operands) < max_operands {
            let current_op = *<SmallVector<OpIndex, 8>>::back(worklist);
            <SmallVector<OpIndex, 8>>::pop_back(worklist, 1);
            let binop = (*(*this).matcher).try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(
                VAnyOrNone::from_op_index(current_op),
            );
            if !binop.is_null() && (*binop).kind == kind {
                <SmallVector<OpIndex, 8>>::push_back(worklist, WordBinopOp::right(binop).base);
                <SmallVector<OpIndex, 8>>::push_back(worklist, WordBinopOp::left(binop).base);
            } else {
                <SmallVector<OpIndex, 8>>::push_back(operands, current_op);
                let shift = (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(
                    VAnyOrNone::from_op_index(current_op),
                );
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
        if <SmallVector<OpIndex, 8>>::size(operands) <= 2 {
            return optional::new();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < <SmallVector<OpIndex, 8>>::size(operands) {
            'next: {
                let op1 = *<SmallVector<OpIndex, 8>>::index(operands, i);
                let s1 = (*(*this).matcher)
                    .try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_op_index(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j = i + 1;
                while j < <SmallVector<OpIndex, 8>>::size(operands) {
                    'next2: {
                        let op2 = *<SmallVector<OpIndex, 8>>::index(operands, j);
                        let s2 = (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(
                            VAnyOrNone::from_op_index(op2),
                        );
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
                        if ShiftOp::left::<UntaggedUnionWord32>(shl_node)
                            .base
                            .ne(ShiftOp::left::<UntaggedUnionWord32>(shr_node).base)
                        {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if (*(*this).matcher).match_integral_word32_constant(
                            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(shl_node)),
                            &raw mut l,
                        ) && (*(*this).matcher).match_integral_word32_constant(
                            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(shr_node)),
                            &raw mut r,
                        ) {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.base.base.bit_width() as u32).wrapping_sub(1);
                            if (l & mask).wrapping_add(r & mask) == rep.base.base.bit_width() as u32 {
                                let ror = AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::rotate_right(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    ShiftOp::left::<UntaggedUnionWord32>(shl_node),
                                    ConstOrVWord32::from_v(ShiftOp::right(shr_node)),
                                    rep,
                                );
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < <SmallVector<OpIndex, 8>>::size(operands) {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >::word_binop(
                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<
                                                        GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                    >,
                                                >,
                                            result,
                                            V::<UntaggedUnionWord32>::from_op_index(*<SmallVector<OpIndex, 8>>::index(
                                                operands, k,
                                            )),
                                            kind,
                                            rep,
                                        );
                                    }
                                    k += 1;
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !<SmallVector<OpIndex, 8>>::empty(worklist) {
                                    result = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word_binop(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        result,
                                        V::<UntaggedUnionWord32>::from_op_index(*<SmallVector<OpIndex, 8>>::back(
                                            worklist,
                                        )),
                                        kind,
                                        rep,
                                    );
                                    <SmallVector<OpIndex, 8>>::pop_back(worklist, 1);
                                }
                                return optional::from_v(result);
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
    pub unsafe fn try_reduce_to_ror(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional<V<UntaggedUnionWord32>> {
        // Recognize rotation, we are matcher.Matching and transforming as follows
        // (assuming kWord32, kWord64 is handled correspondingly):
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if 1 <= y < 32
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if 1 <= y < 32
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // an effective rotation amount of 0.

        if !utils::eq::<WordBinopOpKind>(
            kind,
            any_of::<WordBinopOpKind>::new(&WordBinopOpKind::BitwiseOr, &WordBinopOpKind::BitwiseXor),
        ) {
            return optional::new();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = Self::try_reduce_ror_in_tree(this, left, right, kind, rep);
        if ror.to_bool() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high =
            (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v(left));
        if high.is_null() {
            return optional::new();
        }
        let mut low =
            (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v(right));
        if low.is_null() {
            return optional::new();
        }
        if matches!((*low).kind, ShiftOpKind::ShiftLeft) {
            swap_ref::<*const ShiftOp>(&raw mut low, &raw mut high);
        }
        if !matches!((*high).kind, ShiftOpKind::ShiftLeft) || !matches!((*low).kind, ShiftOpKind::ShiftRightLogical) {
            return optional::new();
        }
        let x = ShiftOp::left::<UntaggedUnionWord32>(high);
        if ShiftOp::left::<UntaggedUnionWord32>(low).base.ne(x.base) {
            return optional::new();
        }
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(high)),
            rep,
            &raw mut _1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(low)),
            rep,
            &raw mut _2,
            std::ptr::null_mut::<isize>(),
        ) && _1.wrapping_add(_2) == rep.base.base.bit_width() as usize
            && _1 >= 0
            && _2 >= 0
        {
            if _1 == 0 || _2 == 0 {
                if matches!(kind, WordBinopOpKind::BitwiseXor) {
                    return optional::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        0,
                        rep,
                    ));
                } else {
                    return optional::from_v(x);
                }
            }
            return optional::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::rotate_right(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                x,
                ConstOrVWord32::from_v(ShiftOp::right(low)),
                rep,
            ));
        }
        if matches!(kind, WordBinopOpKind::BitwiseXor) {
            // Can't guarantee that rotation amount is not 0.
            return optional::new();
        }
        let mut a = V::<UntaggedUnionWord32>::new();
        let mut b = V::<UntaggedUnionWord32>::new();
        let mut k: usize = 0;
        if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
            (*this).matcher,
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(high)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.eq(ShiftOp::right(low).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::rotate_right(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                x,
                ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(b)),
                rep,
            ));
        } else if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
            (*this).matcher,
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(low)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.eq(ShiftOp::right(high).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::rotate_right(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                x,
                ConstOrVWord32::from_v(ShiftOp::right(low)),
                rep,
            ));
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: V<UntaggedUnionWord32>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<TupleWord> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_overflow_checked_binop_2::<V<UntaggedUnionWord32>>(this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, left, right, kind, rep));
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(right))
        {
            return Self::reduce_overflow_checked_binop(this, right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut _2)
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, &raw mut res),
                };
                return V::from_v_word32_pair(AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::make_tuple_indices::<WordWithBits<32>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, res), AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, overflow as i32)));
            }
        } else {
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v(right), &raw mut _2)
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, &raw mut res),
                };
                return V::from_v_word64_tuple(AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::make_tuple_indices::<WordWithBits<64>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word64_constant_isize(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, res), AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, overflow as i32)));
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if utils::eq::<OverflowCheckedBinopOpKind>(
            kind,
            any_of::<OverflowCheckedBinopOpKind>::new(
                &OverflowCheckedBinopOpKind::SignedAdd,
                &OverflowCheckedBinopOpKind::SignedSub,
            ),
        ) && (*(*this).matcher).match_zero(V::<Any>::from_v(right))
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::make_tuple_indices::<UntaggedUnionWord32>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, left, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0));
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::make_tuple_indices::<UntaggedUnionWord32>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            0,
                            rep,
                        ),
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            false as i32,
                        ),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::make_tuple_indices::<UntaggedUnionWord32>(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        left,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            false as i32,
                        ),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::int_sub_check_overflow(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            0,
                            rep,
                        ),
                        left,
                        rep,
                    );
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::int_add_check_overflow(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        left,
                        left,
                        rep,
                    );
                }
            }
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedAdd) && left.base.eq(right.base) {
            let mut amount: u16 = 0;
            // untag_smi(x) + untag_smi(x)  =>  (x, false)
            // (where untag_smi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V::<WordWithBits<32>>::new();
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<WordWithBits<32>>(
                V::<Any>::from_v(left),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V::from_v_word32_pair(AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::make_tuple_indices::<WordWithBits<32>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, x, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0)));
            }
            // t1 = untag_smi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where untag_smi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind = WordBinopOpKind::Add;
            let mut t1 = V::<WordWithBits<32>>::new();
            let mut tk = V::<WordWithBits<32>>::new();
            if OperationMatcher::match_word_binop::<ValueMatchWord32>(
                (*this).matcher,
                V::<Any>::from_v(left),
                ValueMatchWord32::new(&raw mut t1),
                ValueMatchWord32::new(&raw mut tk),
                OptionMatch::<WordBinopOpKind>::from_ptr(&raw mut bitwise_op_kind),
                OptionMatch::<WordRepresentation>::from_value(WordRepresentation::word32()),
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<WordWithBits<32>>(
                    V::<Any>::from_v_word32_word_with_bits(t1),
                    &raw mut x,
                    WordRepresentation::word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher)
                        .match_integral_word32_constant_i32(V::<Any>::from_v_word32_word_with_bits(tk), &raw mut k)
                    {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::make_tuple_indices::<UntaggedUnionWord32>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_binop(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(x), V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, k << 1)), bitwise_op_kind, WordRepresentation::word32()), AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_overflow_checked_binop_2::<
                V<UntaggedUnionWord32>,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop(
        this: *mut Self,
        al: V<WordWithBits<64>>,
        ah: V<WordWithBits<64>>,
        bl: V<WordWithBits<64>>,
        bh: V<WordWithBits<64>>,
        kind: Word64AddSub128BinopOpKind,
    ) -> V<TupleWord64Word64> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_word64_add_sub128_binop_2::<V<WordWithBits<64>>>(this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, al, ah, bl, bh, kind));
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, al, ah, bh);
            if !nested.is_null() {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word64_add3(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                    bl,
                );
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word64_add3(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    al,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                );
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_word64_add_sub128_binop_2::<
                V<WordWithBits<64>>,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                al,
                ah,
                bl,
                bh,
                kind,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_comparison_3::<
                    V<Any>,
                    RegisterRepresentation,
                >(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    left,
                    right,
                    kind,
                    rep,
                ),
            );
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return Self::reduce_compare_equal(this, left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(left),
            ));
            right = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(right),
            ));
        }
        if left.base.eq(right.base)
            && !utils::eq::<RegisterRepresentation>(
                rep,
                any_of::<RegisterRepresentation>::new(
                    &RegisterRepresentation::float32(),
                    &RegisterRepresentation::float64(),
                ),
            )
            && eq_3::<ComparisonOpKind>(
                kind,
                any_of_2::<ComparisonOpKind>::new(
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
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        1,
                    );
                }
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        0,
                    );
                }
            }
        }
        // constant folding
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(right))
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq::<ComparisonOpKind>(
                        kind,
                        any_of::<ComparisonOpKind>::new(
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
                                ComparisonOpKind::SignedLessThan => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        (_1 < _2) as i32,
                                    );
                                }
                                ComparisonOpKind::SignedLessThanOrEqual => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        (_1 <= _2) as i32,
                                    );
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
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        (_1 < _2) as i32,
                                    );
                                }
                                ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        (_1 <= _2) as i32,
                                    );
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
                    if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    (_1 < _2) as i32,
                                );
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    (_1 <= _2) as i32,
                                );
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
                    if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    (_1 < _2) as i32,
                                );
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    (_1 <= _2) as i32,
                                );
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
            && Self::is_float32_converted_to_float64(this, left)
            && Self::is_float32_converted_to_float64(this, right)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::comparison(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, Self::undo_float32_to_float64_conversion(this, V::<FloatWithBits<64>>::cast::<Any>(left)).base, Self::undo_float32_to_float64_conversion(this, V::<FloatWithBits<64>>::cast::<Any>(right)).base, kind, RegisterRepresentation::float32());
        }
        if rep.base.is_word() {
            let rep_w = WordRepresentation::with_rep(rep);
            if matches!(kind, ComparisonOpKind::UnsignedLessThanOrEqual) {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        1,
                    );
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.max_unsigned_value()
                {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        1,
                    );
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        left,
                        V::<Any>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            0,
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
            }
            if matches!(kind, ComparisonOpKind::UnsignedLessThan) {
                // x < 0  =>  false
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        0,
                    );
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.max_unsigned_value()
                {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        0,
                    );
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<UntaggedUnionWord32>::new();
            let mut y = V::<UntaggedUnionWord32>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                right,
                &raw mut y,
                rep_w,
                &raw mut _2,
            ) && _1 == _2
            {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::comparison(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    x.base,
                    y.base,
                    kind,
                    rep_w.base,
                );
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<UntaggedUnionWord32>::new();
            let mut _1: u16 = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(VAnyOrNone::from_v_any(left))).saturated_use_count.is(0) {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::comparison(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        x.base,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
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
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                right,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(left, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(VAnyOrNone::from_v_any(right))).saturated_use_count.is(0) {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::comparison(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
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
                    if ne_v_bool(&raw const left_sign_extended, &true)
                        && ne_v_bool(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let set_signed = MachineOptimizationReducerReduceComparisonClosure::<
                            EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                        > {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::comparison(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<
                                    Any,
                                >(
                                    left
                                )),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<
                                    Any,
                                >(
                                    right
                                )),
                            )
                            .base,
                            MachineOptimizationReducerReduceComparisonClosure::<
                                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                            >::call(&raw const set_signed, kind, false),
                            WordRepresentation::word32().base,
                        );
                    } else if ne_v_bool(&raw const left_sign_extended, &false)
                        && ne_v_bool(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::comparison(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<
                                    Any,
                                >(
                                    left
                                )),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<
                                    Any,
                                >(
                                    right
                                )),
                            )
                            .base,
                            kind,
                            WordRepresentation::word32().base,
                        );
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_comparison_3::<
                V<Any>,
                RegisterRepresentation,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_shift(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        right: V<WordWithBits<32>>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_shift_3::<
                    V<UntaggedUnionWord32>,
                    V<WordWithBits<32>>,
                >(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    left,
                    right,
                    kind,
                    rep,
                ),
            );
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher)
                .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(right), &raw mut amount)
            {
                amount = amount & (rep.base.base.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::unreachable(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                );
                                return V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => {
                                return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    (c_signed as i32).wrapping_shr(amount),
                                ));
                            }
                            WordRepresentationEnum::Word64 => {
                                return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word64_constant_isize(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    c_signed.wrapping_shr(amount),
                                ));
                            }
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                (c_unsigned as u32).wrapping_shr(amount),
                            ));
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word64_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                c_unsigned.wrapping_shr(amount),
                            ));
                        }
                    },
                    ShiftOpKind::ShiftLeft => {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            c_unsigned.wrapping_shl(amount),
                            rep,
                        );
                    }
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                rotate_right32(c_unsigned as u32, amount),
                            ));
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word64_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                rotate_right64(c_unsigned, amount as usize),
                            ));
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                rotate_left32(c_unsigned as u32, amount),
                            ));
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word64_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                rotate_left64(c_unsigned, amount as usize),
                            ));
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if (*(*this).matcher)
            .match_integral_word32_constant_i32(V::<Any>::from_v_word32_word_with_bits(right), &raw mut amount)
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
                let mut x = V::<UntaggedUnionWord32>::new();
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v(left),
                    &raw mut x,
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::shift_right_arithmetic_shift_out_zeros(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            x,
                            ConstOrVWord32::new(k.wrapping_sub(l) as u32),
                            rep,
                        );
                    } else if k < l {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::shift_left(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            x,
                            ConstOrVWord32::new(l.wrapping_sub(k) as u32),
                            rep,
                        );
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher).match_constant_right_shift::<UntaggedUnionWord32>(
                    V::<Any>::from_v(left),
                    &raw mut x,
                    rep,
                    &raw mut k,
                ) && k == amount
                {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word_bitwise_and(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        x,
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            rep.max_unsigned_value().wrapping_shl(k as u32),
                            rep,
                        ),
                        rep,
                    );
                }
            }
            if utils::eq::<ShiftOpKind>(
                kind,
                any_of::<ShiftOpKind>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v(left),
                    &raw mut x,
                    ShiftOpKind::ShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.base.base.bit_width() as i32 - 1 && Self::is_bit(this, x) {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_sub(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                0,
                                rep,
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
            if eq_4::<ShiftOpKind, ShiftOpKind>(
                kind,
                any_of_3::<ShiftOpKind>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    &ShiftOpKind::ShiftRightLogical,
                ),
            ) {
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher).match_constant_shift(
                    V::<Any>::from_v(left),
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
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::shift(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            x,
                            ConstOrVWord32::new(inner_amount.wrapping_add(amount) as u32),
                            combined_kind,
                            rep,
                        );
                    }
                    if matches!(inner_kind, ShiftOpKind::ShiftRightLogical)
                        && matches!(kind, ShiftOpKind::ShiftRightLogical)
                    {
                        return AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::shift(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            x,
                            ConstOrVWord32::new(inner_amount.wrapping_add(amount) as u32),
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
            let mut amount = V::<WordWithBits<32>>::new();
            let mut mask: usize = 0;
            if OperationMatcher::match_bitwise_and_with_constant::<32, u32>(
                (*this).matcher,
                V::<Any>::from_v_word32_word_with_bits(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::shift(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    left,
                    ConstOrVWord32::from_v(amount),
                    kind,
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_shift_3::<
            V<UntaggedUnionWord32>,
            V<WordWithBits<32>>,
        >(
            this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
            left,
            right,
            kind,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_op_index(condition));
            if decision.to_bool() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, if *optional::<bool>::deref_mut(&raw mut decision) { if_true } else { if_false });
                return V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            {
                rt::local!(
                    new_condition =
                        optional::<OpIndex>::construct_from_optional_move(&mut Self::reduce_branch_condition(
                            this,
                            V::<WordWithBits<32>>::from_op_index(condition),
                            &raw mut negated
                        ))
                );
                if (*new_condition).to_bool() {
                    if negated {
                        swap_ref::<*mut Block>(&raw mut if_true, &raw mut if_false);
                        hint = negate_branch_hint(hint);
                    }
                    return BranchEliminationReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                        >,
                    >::reduce_branch(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut BranchEliminationReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        V::<WordWithBits<32>>::from_op_index(*optional::<OpIndex>::value_mut(new_condition)),
                        if_true,
                        if_false,
                        hint,
                    );
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_branch_op_index(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                condition,
                if_true,
                if_false,
                hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_deoptimize_if_word32(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    condition,
                    frame_state,
                    negated,
                    parameters,
                ),
            );
        }
        let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(condition));
        if decision.to_bool() {
            if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::deoptimize(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, frame_state, parameters);
            }
            // `deoptimize_if` doesn't produce a value.
            return V::invalid();
        }
        let mut new_condition = Self::reduce_branch_condition(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            BranchEliminationReducer::<
                MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>,
            >::reduce_deoptimize_if(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                        >,
                    >,
                *OptionalWord32::value_mut(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V::<None_>::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_deoptimize_if_word32(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                    condition,
                    frame_state,
                    negated,
                    parameters,
                ),
            )
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::wasm_trap_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, frame_state, trap_id);
                }
                // `trap_if` doesn't produce a value.
                return V::invalid();
            }
            let mut new_condition = Self::reduce_branch_condition(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return BranchEliminationReducer::<
                    MachineOptimizationReducer<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>,
                >::reduce_trap_if(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    *OptionalWord32::value_mut(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_trap_if_word32(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                condition,
                frame_state,
                negated,
                trap_id,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_select_3(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        mut vtrue: V<Any>,
        mut vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(cond));
            if decision.to_bool() {
                return *if *optional::<bool>::deref_mut(&raw mut decision) { &raw mut vtrue } else { &raw mut vfalse };
            }
        }
        V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_select_3::<
            V<WordWithBits<32>>,
            V<Any>,
            { OperationT::<SelectOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn reduce_static_assert_2(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        source: *const i8,
    ) -> V<None_> {
        'no_change: {
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *optional::<bool>::deref_mut(&raw mut decision) {
                    // Drop the assert, the condition holds true.
                    return V::invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_static_assert_word32(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                condition,
                source,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_switch(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher)
                .match_integral_word32_constant_i32(V::<Any>::from_v_word32_word_with_bits(input), &raw mut value)
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::goto(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            (*if_value).destination,
                        );
                        return V::new();
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::goto(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, default_case);
                return V::new();
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_switch_word32_2(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                input,
                cases,
                default_case,
                default_hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_store(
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
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if stored_rep.size_in_bytes() <= 4 {
                value =
                    Self::try_remove_word32_to_word64_conversion(this, V::<UntaggedUnionWord32>::from_op_index(value))
                        .base;
            }
            index = OptionalOpIndex::from_op_index(Self::reduce_memory_index(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = Self::reduce_with_truncation(
                        this,
                        V::<UntaggedUnionWord32>::from_op_index(value),
                        u8::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::reduce_with_truncation(
                        this,
                        V::<UntaggedUnionWord32>::from_op_index(value),
                        u16::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::reduce_with_truncation(
                        this,
                        V::<UntaggedUnionWord32>::from_op_index(value),
                        u32::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid()
                && (*(*this).matcher)
                    .is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT1099511627840::VALUE }>(
                        VAnyOrNone::from_op_index(base_idx),
                    )
            {
                let base = (*(*this).matcher).cast::<WordBinopOp>(VAnyOrNone::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::invalid();
            }
            return V::from_op_index(
                UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_store_4(
                    this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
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
                ),
            );
        }
        V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_store_4(
            this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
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
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_scale: u8,
    ) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            loop {
                index = OptionalOpIndex::from_op_index(Self::reduce_memory_index(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base_bit() && !index.base.valid() {
                    let mut left = V::<WordWithBits<64>>::new();
                    let mut right = V::<WordWithBits<64>>::new();
                    if OperationMatcher::match_word_add::<WordWithBits<64>, ValueMatchWord64>(
                        (*this).matcher,
                        V::<Any>::from_op_index(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::word_ptr(),
                    ) && Self::try_adjust_offset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher).get(VAnyOrNone::from_v_word64_word_with_bits(right)),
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
                    .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(base_idx));
                if !base.is_null()
                    && utils::eq::<ConstantOpKind>(
                        (*base).kind,
                        any_of::<ConstantOpKind>::new(
                            &ConstantOpKind::HeapObject,
                            &ConstantOpKind::CompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map)
                        && utils::eq::<MemoryRepresentation>(
                            loaded_rep,
                            any_of::<MemoryRepresentation>::new(
                                &MemoryRepresentation::tagged_pointer(),
                                &MemoryRepresentation::any_tagged(),
                            ),
                        )
                    {
                        // Only few loads should be loading the map from a ConstantOp
                        // HeapObject, so unparking the JSHeapBroker here rather than before
                        // the optimization pass itself it probably more efficient.

                        if !(*this).broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            let map = try_make_ref::<Map, MapRef>(
                                (*this).broker,
                                HeapObject::map(ConstantOp::handle(base).arrow_heap_object().arrow()),
                                FlagsFooEnum::new(),
                            );
                            if Self::map_load_can_be_constant_folded(this, map) {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::heap_constant::<Map, (), (), ()>(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    MapRef::object(ArrowOperatorHelper::<MapRef>::arrow(&mut map.arrow())),
                                )
                                .base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String, length)
                        && eq_memory_representation(loaded_rep, MemoryRepresentation::uint32())
                    {
                        if !(*this).broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            let ref_ = try_make_ref_handle_heap_object(
                                (*this).broker,
                                ConstantOp::handle(base),
                                FlagsFooEnum::new(),
                            );
                            if ref_.has_value()
                                && ObjectRef::is_string(
                                    ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut ref_.arrow()) as *const ObjectRef
                                )
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >::word32_constant(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                        >,
                                    StringRef::length(&ObjectRef::as_string(
                                        ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut ref_.arrow())
                                            as *const ObjectRef,
                                    )),
                                )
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
            if !index.base.valid()
                && (*(*this).matcher)
                    .is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT1099511627840::VALUE }>(
                        VAnyOrNone::from_op_index(base_idx),
                    )
            {
                let base = (*(*this).matcher).cast::<WordBinopOp>(VAnyOrNone::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::load_optional_op_index_register_representation(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    base_idx,
                    index,
                    kind,
                    loaded_rep,
                    result_rep,
                    offset,
                    element_scale,
                );
            }
            return UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_load_4::<
                { OperationT::<LoadOp>::OPCODE as u8 },
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_load_4::<
            { OperationT::<LoadOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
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
    pub unsafe fn reduce_simd256_extract128_lane(
        this: *mut Self,
        input: V<WordWithBits<256>>,
        lane: u8,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input =
                Operation::try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>(
                    AssemblerBranchEliminationReducerMachineOptimizationReducer::get(Self::asm(this), input.base),
                );
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::simd128_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        array::<u8, 32>::data_const(&raw const (*constant_input).value),
                    );
                }
                1 => {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::simd128_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        array::<u8, 32>::index_const(&raw const (*constant_input).value, (SIMD256_SIZE / 2) as usize),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_simd256_extract128_lane_simd256(this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer, input, lane))
    }

    #[inline]
    pub unsafe fn reduce_compare_equal(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if left.base.eq(right.base) && !rep.base.is_float() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 1);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(left),
            ));
            right = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(right),
            ));
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(right))
        {
            return Self::reduce_compare_equal(this, right, left, rep);
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(right)) {
            if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(left)) {
                // k1 == k2  =>  k
                match rep.value() {
                    RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                        let mut _1: usize = 0;
                        let mut _2: usize = 0;
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                (_1 == _2) as i32,
                            );
                        }
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                    }
                    RegisterRepresentationEnum::Float32 => {
                        let mut _1 = 0.0f32;
                        let mut _2 = 0.0f32;
                        if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                        {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                (_1 == _2) as i32,
                            );
                        }
                    }
                    RegisterRepresentationEnum::Float64 => {
                        let mut _1 = 0.0f64;
                        let mut _2 = 0.0f64;
                        if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                        {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                (_1 == _2) as i32,
                            );
                        }
                    }
                    RegisterRepresentationEnum::Tagged => 'switch: {
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            if is_string_heap_object(o1.deref_heap_object())
                                && is_string_heap_object(o2.deref_heap_object())
                            {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<
                                                    GraphEmitterBranchEliminationReducerMachineOptimizationReducer,
                                                >,
                                            >,
                                        1,
                                    );
                                }
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                        if (Self::try_match_heap_object(this, left, 0)
                            && (*(*this).matcher)
                                .is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT17179869266::VALUE }>(
                                    VAnyOrNone::from_v_any(right),
                                ))
                            || (Self::try_match_heap_object(this, right, 0)
                                && (*(*this).matcher)
                                    .is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT17179869266::VALUE }>(
                                        VAnyOrNone::from_v_any(left),
                                    ))
                        {
                            // Comparing a HeapObject with a Smi always returns false.
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                0,
                            );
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
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut y = V::<UntaggedUnionWord32>::new();
                if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut x,
                    &raw mut y,
                    rep_w,
                ) && (*(*this).matcher).match_zero(right)
                {
                    return Self::reduce_compare_equal(this, V::<Any>::from_v(x), V::<Any>::from_v(y), rep);
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = V::<UntaggedUnionWord32>::new();
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut mask_op = V::<UntaggedUnionWord32>::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::match_bitwise_and::<UntaggedUnionWord32, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher).match_constant_right_shift::<UntaggedUnionWord32>(
                    V::<Any>::from_v(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher).match_integral_word_constant_usize(
                    V::<Any>::from_v(mask_op),
                    rep_w,
                    &raw mut mask,
                    std::ptr::null_mut::<isize>(),
                ) && (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && mask <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                    && k <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                {
                    return Self::reduce_compare_equal(
                        this,
                        V::<Any>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_bitwise_and(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            x,
                            AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                mask.wrapping_shl(shift_amount as u32),
                                rep_w,
                            ),
                            rep_w,
                        )),
                        V::<Any>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            k.wrapping_shl(shift_amount as u32),
                            rep_w,
                        )),
                        rep_w.base,
                    );
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut _1: u16 = 0;
                let mut _2: isize = 0;
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut _1,
                ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                    && Self::count_leading_sign_bits(_2, rep_w) > _1
                    && (*(*(*this).matcher).get(VAnyOrNone::from_v_any(left))).saturated_use_count.is(0)
                {
                    return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::equal(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        V::<Any>::from_v(x),
                        V::<Any>::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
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
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >::equal(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                    >,
                                V::<Any>::from_v_word32_word_with_bits(Self::undo_word32_to_word64_conversion(
                                    this,
                                    V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(
                                        V::<WordWithBits<64>>::cast::<Any>(left),
                                    ),
                                )),
                                V::<Any>::from_v_word32_word_with_bits(Self::undo_word32_to_word64_conversion(
                                    this,
                                    V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(
                                        V::<WordWithBits<64>>::cast::<Any>(right),
                                    ),
                                )),
                                WordRepresentation::word32().base,
                            );
                        }
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer::reduce_comparison_3::<
                V<Any>,
                RegisterRepresentation,
            >(
                this as *mut UniformReducerAdapterBranchEliminationReducerMachineOptimizationReducer,
                left,
                right,
                ComparisonOpKind::Equal,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_adjust_index(
        this: *mut Self,
        offset: i32,
        index: *mut OpIndex,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::is::<{ OPERATION_T_OPCODE as u8 }>(maybe_constant) {
            return false;
        }
        let constant = Operation::cast_const::<ConstantOp>(maybe_constant);
        if ne((*constant).rep.base, WordRepresentation::word_ptr().base.base) || !ConstantOp::is_integral(constant) {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = ConstantOp::signed_integral(constant);
        let mut new_index: isize = 0;
        if !signed_add_overflow64(offset as isize, diff.wrapping_shl(element_scale as u32), &raw mut new_index) {
            *index = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, new_index).base;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn undo_float32_to_float64_conversion(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
    ) -> V<FloatWithBits<32>> {
        let mut input = V::<FloatWithBits<32>>::new();
        if OperationMatcher::match_change::<FloatWithBits<32>, f32>(
            (*this).matcher,
            V::<Any>::from_v_float64(value),
            <ValueMatch<FloatWithBits<32>>>::new(&raw mut input),
            OptionMatch::<ChangeOpKind>::from_value(ChangeOpKind::FloatConversion),
            OptionMatch::<ChangeOpAssumption>::new(),
            OptionMatch::<RegisterRepresentation>::from_value(RegisterRepresentation::float32()),
            OptionMatch::<RegisterRepresentation>::from_value(RegisterRepresentation::float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float64(value), &raw mut c)
            && double_to_float32(c) as f64 == c
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::float32_constant_f32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, double_to_float32(c));
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn undo_word32_to_word64_conversion(
        this: *mut Self,
        value: V<UntaggedUnionWord32>,
    ) -> V<WordWithBits<32>> {
        let op = (*(*this).matcher)
            .try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(VAnyOrNone::from_v(value));
        if !op.is_null() {
            return V::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(ChangeOp::input::<
                UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
            >(op));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word32_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, ConstantOp::word32((*(*this).matcher).cast::<ConstantOp>(VAnyOrNone::from_v(value))))
    }

    /// Reduce the given value under the assumption that only the bits set in
    /// `truncation_mask` will be observed.
    #[inline]
    pub unsafe fn reduce_with_truncation(
        this: *mut Self,
        value: V<UntaggedUnionWord32>,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // Remove bitwise-and with a mask whose zero-bits are not observed.
        let mut input = V::<UntaggedUnionWord32>::new();
        let mut mask = V::<UntaggedUnionWord32>::new();
        let mut mask_value: usize = 0;
        if OperationMatcher::match_bitwise_and::<UntaggedUnionWord32, ValueMatchWord>(
            (*this).matcher,
            V::<Any>::from_v(value),
            &raw mut input,
            &raw mut mask,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(mask),
            rep,
            &raw mut mask_value,
            std::ptr::null_mut::<isize>(),
        ) {
            if (mask_value & truncation_mask) == truncation_mask {
                return Self::reduce_with_truncation(this, input, truncation_mask, rep);
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V::<UntaggedUnionWord32>::new();
        let mut right_shift_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
        let mut left_shift_input = V::<UntaggedUnionWord32>::new();
        if (*(*this).matcher).match_constant_shift(
            V::<Any>::from_v(value),
            &raw mut left_shift,
            &raw mut right_shift_kind,
            &raw mut value_rep,
            &raw mut right_shift_amount,
        ) && ShiftOp::is_right_shift(right_shift_kind)
            && (*(*this).matcher).match_constant_shift_shift_op_kind(
                V::<Any>::from_v(left_shift),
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
                let shift_amount = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    right_shift_amount.wrapping_sub(left_shift_amount),
                );
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::shift(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    left_shift_input,
                    ConstOrVWord32::from_v(shift_amount),
                    right_shift_kind,
                    value_rep,
                );
            } else if left_shift_amount > right_shift_amount {
                let shift_amount = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    left_shift_amount.wrapping_sub(right_shift_amount),
                );
                return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::shift(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    left_shift_input,
                    ConstOrVWord32::from_v(shift_amount),
                    ShiftOpKind::ShiftLeft,
                    value_rep,
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn reduce_signed_div(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: isize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // left / -1 => 0 - left
        if right == -1 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0, rep), left, rep);
        }
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / min_signed_value  =>  left == min_signed_value
        if right == rep.min_signed_value() {
            let equal_op = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::equal(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                V::<Any>::from_v(left),
                V::<Any>::from_v(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    right as usize,
                    rep,
                )),
                rep.base,
            );
            if eq(rep.base.base, WordRepresentation::word64().base.base) {
                return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::change_uint32_to_uint64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_v(equal_op),
                ));
            } else {
                return V::from_v_word32_word_with_bits(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0, rep), Self::reduce_signed_div(this, left, abs_isize(right) as isize, rep), rep);
        }
        let mut quotient = left;
        if is_power_of_two_isize(right) {
            let shift = which_power_of_two_isize(right) as u32;
            if shift > 1 {
                quotient = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::shift_right_arithmetic(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    quotient,
                    ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)),
                    rep,
                );
            }
            quotient = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::shift_right_logical(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                quotient,
                ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(shift)),
                rep,
            );
            quotient = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::word_add(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                quotient,
                left,
                rep,
            );
            quotient = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::shift_right_arithmetic(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                quotient,
                ConstOrVWord32::new(shift),
                rep,
            );
            return quotient;
        }
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul = MachineOptimizationReducerReduceSignedDivClosure::<
            EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
        > {
            this_: this,
            left,
        };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            MachineOptimizationReducerReduceSignedDivClosure::<
                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
            >::call_reducer_base_i32(&raw const lower_to_mul, right as i32, WordRepresentation::word32())
        } else {
            MachineOptimizationReducerReduceSignedDivClosure::<
                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
            >::call_reducer_base_isize(&raw const lower_to_mul, right, WordRepresentation::word64())
        }
    }

    #[inline]
    pub unsafe fn reduce_unsigned_div(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: usize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if is_power_of_two_usize(right) {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, left, ConstOrVWord32::new(which_power_of_two(right) as u32), rep);
        }
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = count_trailing_zeros(right);
        left = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, left, ConstOrVWord32::new(shift), rep);
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul = MachineOptimizationReducerReduceUnsignedDivClosure::<
            EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
        > {
            this_: this,
            left,
            shift,
        };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            MachineOptimizationReducerReduceUnsignedDivClosure::<
                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
            >::call_reducer_base_u32(&raw const lower_to_mul, right as u32, WordRepresentation::word32())
        } else {
            MachineOptimizationReducerReduceUnsignedDivClosure::<
                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
            >::call_reducer_base_usize(&raw const lower_to_mul, right, WordRepresentation::word64())
        }
    }

    #[inline]
    pub unsafe fn reduce_branch_condition(
        this: *mut Self,
        mut condition: V<WordWithBits<32>>,
        negated: *mut bool,
    ) -> OptionalWord32 {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher).match_equal(
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut left,
                &raw mut right,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v_word32_word_with_bits(right))
            {
                reduced = true;
                condition = left;
                *negated = !*negated;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if OperationMatcher::match_word_sub::<WordWithBits<32>, ValueMatchWord32>(
                (*this).matcher,
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut left,
                &raw mut right,
                WordRepresentation::word32(),
            ) {
                reduced = true;
                condition = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >::word32_equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >,
                    ConstOrVWord32::from_v(left),
                    ConstOrVWord32::from_v(right),
                );
                *negated = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher).match_equal(
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut left,
                &raw mut right,
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                let mut mask = V::<WordWithBits<32>>::new();
                let mut _1: u32 = 0;
                let mut _2: u32 = 0;
                if OperationMatcher::match_bitwise_and::<WordWithBits<32>, ValueMatchWord32>(
                    (*this).matcher,
                    V::<Any>::from_v_word32_word_with_bits(left),
                    &raw mut x,
                    &raw mut mask,
                    WordRepresentation::word32(),
                ) && (*(*this).matcher)
                    .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(mask), &raw mut _1)
                    && (*(*this).matcher)
                        .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(right), &raw mut _2)
                    && _1 == _2
                    && is_power_of_two_u32(_1)
                {
                    reduced = true;
                    condition = left;
                    continue;
                }
            }
            // (x >> k1) & k2   =>   x & (k2 << k1)
            let mut shift = V::<WordWithBits<32>>::new();
            let mut _2_index = V::<WordWithBits<32>>::new();
            let mut x = V::<WordWithBits<32>>::new();
            let mut _1_int: i32 = 0;
            let mut _1: u32 = 0;
            let mut _2: u32 = 0;
            if OperationMatcher::match_bitwise_and::<WordWithBits<32>, ValueMatchWord32>(
                (*this).matcher,
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut shift,
                &raw mut _2_index,
                WordRepresentation::word32(),
            ) && (*(*this).matcher).match_constant_right_shift::<WordWithBits<32>>(
                V::<Any>::from_v_word32_word_with_bits(shift),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut _1_int,
            ) && (*(*this).matcher)
                .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(_2_index), &raw mut _2)
            {
                _1 = _1_int as u32;
                if _1 <= count_leading_zeros_u32(_2) && (_2 as usize).wrapping_shl(_1) <= u32::MAX as usize {
                    return OptionalWord32::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >::word32_bitwise_and(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                            >,
                        ConstOrVWord32::from_v(x),
                        ConstOrVWord32::new(_2.wrapping_shl(_1)),
                    ));
                }
            }
            // Select(x, true, false) => x
            let select = (*(*this).matcher).try_cast::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
                VAnyOrNone::from_v_word32_word_with_bits(condition),
            );
            if !select.is_null() {
                let mut left_val = Self::match_bool_constant(this, SelectOp::vtrue(select));
                let mut right_val = Self::match_bool_constant(this, SelectOp::vfalse(select));
                if left_val.to_bool() && right_val.to_bool() {
                    if *optional::<bool>::deref_mut(&raw mut left_val)
                        == *optional::<bool>::deref_mut(&raw mut right_val)
                    {
                        // Select(x, v, v) => v
                        return OptionalWord32::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                                >,
                            *optional::<bool>::deref_mut(&raw mut left_val) as i32,
                        ));
                    }
                    if *optional::<bool>::deref_mut(&raw mut left_val) == false {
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
        if reduced { OptionalWord32::from_v_ref(condition) } else { OptionalWord32::from_nullopt_t(NULLOPT) }
    }
}

impl MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        EmitProjectionReducerMachineOptimizationReducer::construct::<(), ()>(
            this as *mut EmitProjectionReducerMachineOptimizationReducer,
        );
        (*this).broker = PipelineData::broker(AssemblerMachineOptimizationReducer::data(Self::asm(this)));
        (*this).matcher =
            AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::matcher(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *const AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
            );
        (*this).ensure_deterministic_nan =
            PipelineData::is_wasm(AssemblerMachineOptimizationReducer::data(Self::asm(this)));
    }

    #[inline]
    pub unsafe fn asm(this: *mut Self) -> *mut AssemblerMachineOptimizationReducer {
        (this as *mut u8).sub(size_of::<AssemblerData>()) as *mut AssemblerMachineOptimizationReducer
    }

    #[inline]
    pub unsafe fn reduce_change(
        this: *mut Self,
        mut input: VUntagged,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> VUntagged {
        if should_skip_optimization_step() {
            return VUntagged::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_change_3::<
                VUntagged,
                RegisterRepresentation,
                RegisterRepresentation,
                { OperationT::<ChangeOp>::OPCODE as u8 },
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                input,
                kind,
                assumption,
                from,
                to,
            ));
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input = VUntagged::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<
                    UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
                >(input)),
            ));
        }
        let mut value: usize = 0;
        if from.base.is_word()
            && (*(*this).matcher).match_integral_word_constant_usize(
                V::<Any>::from_v_untagged(input),
                WordRepresentation::with_rep(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi::<
                ChangeOpKind,
                RegisterRepresentation,
                RegisterRepresentation,
                MultiSwitch<RegisterRepresentation>,
                { MultiSwitchIntegral::<ChangeOpKind, 16>::MAX_VALUE },
                MultiSwitchIntegral<ChangeOpKind, 16>,
            >(kind, from, to)
            {
                139 => {
                    return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word64_constant_isize(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        value as i32 as isize,
                    ));
                }
                138 => {
                    return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word64_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        value as u32 as usize,
                    ));
                }
                269 => {
                    return VUntagged::from_v_float32(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        Float32::from_bits(value as u32),
                    ));
                }
                413 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float64_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        Float64::from_bits(value),
                    ));
                }
                390 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        value as i32 as f64,
                    ));
                }
                406 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        value as isize as f64,
                    ));
                }
                391 => {
                    return VUntagged::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        value as u32 as f64,
                    ));
                }
                28 => {
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        value as u32,
                    ));
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v_untagged(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return VUntagged::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    Float32::get_scalar(&raw const value) as f64,
                ));
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word32_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    value.get_bits(),
                ));
            }
        }
        let mut value = Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && (*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v_untagged(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return VUntagged::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    double_to_float32_no_inline(Float64::get_scalar(&raw const value)),
                ));
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word64_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    bit_cast::<Float64, usize>(&raw const value),
                ));
            }
            if matches!(kind, ChangeOpKind::SignedFloatTruncateOverflowToMin) {
                let truncated: f64 = rt::math::trunc(Float64::get_scalar(&raw const value));
                if eq(to.base, WordRepresentation::word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= MAX_DOUBLE_REPRESENTABLE_INT64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return VUntagged::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word64_constant_isize(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        result,
                    ));
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        result,
                    ));
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    double_to_int32_no_inline(Float64::get_scalar(&raw const value)),
                ));
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word32_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    (value.get_bits() >> 32) as u32,
                ));
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                return VUntagged::from_v_word32_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word32_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    value.get_bits() as u32,
                ));
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_untagged(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return VUntagged::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    value as f64,
                ));
            }
        }
        let input_op = (*(*this).matcher).get(VAnyOrNone::from_v_untagged(input));
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(input_op);
        if !change_op.is_null() {
            if eq((*change_op).from.base, to.base)
                && eq((*change_op).to.base, from.base)
                && ChangeOp::is_reversible_by(change_op, kind, SIGNALLING_NAN_POSSIBLE)
            {
                return ChangeOp::input::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(change_op);
            }
        }
        VUntagged::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_change_3::<
            VUntagged,
            RegisterRepresentation,
            RegisterRepresentation,
            { OperationT::<ChangeOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            input,
            kind,
            assumption,
            from,
            to,
        ))
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64(
        this: *mut Self,
        hi_word32: V<WordWithBits<32>>,
        lo_word32: V<WordWithBits<32>>,
    ) -> V<FloatWithBits<64>> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterMachineOptimizationReducer::reduce_bitcast_word32_pair_to_float64_word32(
                    this as *mut UniformReducerAdapterMachineOptimizationReducer,
                    hi_word32,
                    lo_word32,
                ),
            );
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher)
            .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(hi_word32), &raw mut hi)
            && (*(*this).matcher)
                .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float64_constant_f64(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, bit_cast::<usize, f64>(&(((hi as usize) << 32) | lo as usize)));
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_bitcast_word32_pair_to_float64_word32(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            hi_word32,
            lo_word32,
        ))
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast(
        this: *mut Self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_tagged_bitcast_any(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                input,
                from,
                to,
                kind,
            ));
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = (*(*this).matcher)
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(
                input,
            ));
        if !input_bitcast.is_null() {
            if eq_register_representation(
                all_of::new(&raw const (*input_bitcast).to, &raw const from),
                RegisterRepresentation::word_ptr(),
            ) && eq_register_representation(
                all_of::new(&raw const (*input_bitcast).from, &raw const to),
                RegisterRepresentation::tagged(),
            ) {
                return V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast = (*(*this).matcher)
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(VAnyOrNone::from_v_any(
                input,
            ));
        if !input_bitcast.is_null()
            && to.base.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!((*input_bitcast).kind, TaggedBitcastOpKind::Smi))
        {
            if eq((*input_bitcast).from.base, to.base) {
                return V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
            if eq((*input_bitcast).from.base, RegisterRepresentation::word32().base) {
                return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::change_uint32_to_uint64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    ConstOrVWord32::from_op_index(TaggedBitcastOp::input(input_bitcast)),
                ));
            }
            return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
            >::truncate_word64_to_word32(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                ConstOrVWord64::from_op_index(TaggedBitcastOp::input(input_bitcast)),
            ));
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.base.is_word() {
            let cst =
                (*(*this).matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(input));
            if !cst.is_null() {
                if matches!((*cst).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            ConstantOp::integral(cst),
                        ));
                    } else {
                        return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word32_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            ConstantOp::integral(cst) as u32,
                        ));
                    }
                }
            }
        }
        let cst =
            (*(*this).matcher).try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::is_integral(cst) && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(ConstantOp::integral(cst) as u32) {
                    return V::from_v_smi(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::smi_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        TaggedSmi::with_ptr(ConstantOp::integral(cst)),
                    ));
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!((*cst).kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        ConstantOp::smi(cst).base.ptr() as u32,
                    ));
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word64_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        ConstantOp::smi(cst).base.ptr(),
                    ));
                }
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_tagged_bitcast_any(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            input,
            from,
            to,
            kind,
        ))
    }

    #[inline]
    pub unsafe fn reduce_float_unary(
        this: *mut Self,
        input: V<UntaggedUnionFloat32>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<UntaggedUnionFloat32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_float_unary_2::<
                V<UntaggedUnionFloat32>,
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer, input, kind, rep
            ));
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(input), &raw mut f32_k)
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
            if !isnan(result) {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    f32::NAN,
                ));
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(input), &raw mut f64_k)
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
                if !isnan_f64(result) {
                    return V::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        result,
                    ));
                }
                if !(*this).ensure_deterministic_nan {
                    return V::from_v_float64(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float64_constant_f64(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        f64::NAN,
                    ));
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterMachineOptimizationReducer::reduce_float_unary_2::<V<UntaggedUnionFloat32>>(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                input,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_unary(
        this: *mut Self,
        mut input: V<UntaggedUnionWord32>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_word_unary_2::<
                V<UntaggedUnionWord32>,
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer, input, kind, rep
            ));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = Self::try_remove_word32_to_word64_conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v(input), &raw mut w32_k)
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        reverse_bytes_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::CountLeadingZeros => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        count_leading_zeros_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::CountTrailingZeros => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        count_trailing_zeros_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::PopCount => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        count_population_u32(w32_k),
                    ));
                }
                WordUnaryOpKind::SignExtend8 => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        w32_k as i8 as i32,
                    ));
                }
                WordUnaryOpKind::SignExtend16 => {
                    return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_constant_i32(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        w32_k as i16 as i32,
                    ));
                }
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && (*(*this).matcher).match_integral_word64_constant(V::<Any>::from_v(input), &raw mut w64_k)
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            reverse_bytes_usize(w64_k),
                        ));
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            count_leading_zeros_usize(w64_k) as usize,
                        ));
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            count_trailing_zeros(w64_k) as usize,
                        ));
                    }
                    WordUnaryOpKind::PopCount => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word64_constant(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            count_population_usize(w64_k) as usize,
                        ));
                    }
                    WordUnaryOpKind::SignExtend8 => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word64_constant_isize(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            w64_k as i8 as isize,
                        ));
                    }
                    WordUnaryOpKind::SignExtend16 => {
                        return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word64_constant_isize(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            w64_k as i16 as isize,
                        ));
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapterMachineOptimizationReducer::reduce_word_unary_2::<V<UntaggedUnionWord32>>(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                input,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_float_binop(
        this: *mut Self,
        lhs: V<UntaggedUnionFloat32>,
        rhs: V<UntaggedUnionFloat32>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<UntaggedUnionFloat32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_float_binop_2::<
                V<UntaggedUnionFloat32>,
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_float(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_float(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(rhs), &raw mut _2)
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
            if !isnan(result) {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    f32::NAN,
                ));
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(rhs), &raw mut _2)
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
            if !isnan_f64(result) {
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    result,
                ));
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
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
            if ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v_float(lhs), &raw mut nan)
                && Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v_float(rhs), &raw mut nan)
                    && Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float32(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float32_constant_f32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    f32::NAN,
                ));
            }
            // Same for float64.
            let mut nan = Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v_float(lhs), &raw mut nan)
                && Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v_float(rhs), &raw mut nan)
                    && Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float64(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::float64_constant_f64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    f64::NAN,
                ));
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_float(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 2.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, lhs, lhs, rep);
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -1.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float_negate(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, lhs, rep);
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -1.0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float_negate(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, lhs, rep);
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if (*(*this).matcher).match_float32_constant(V::<Any>::from_v_float(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::float_mul(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                lhs,
                                V::<UntaggedUnionFloat32>::from_op_index(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::float_constant(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    recip as f64,
                                    rep,
                                )),
                                rep,
                            );
                        }
                    }
                } else {
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::float_mul(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                lhs,
                                V::<UntaggedUnionFloat32>::from_op_index(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::float_constant(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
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
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.0) {
                    return V::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        f64::NAN,
                        rep,
                    ));
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::float_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        1.0,
                        rep,
                    ));
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float_mul(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, lhs, lhs, rep);
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<
                        MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                    >::new_loop_invariant_variable(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut VariableReducer<
                                MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                            >,
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(
                            ControlFlowHelperIfState<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>
                        );
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::control_flow_helper_end_if_machine_optimization_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, &raw mut state);
                            } else if iteration == 0 && {
                                bound = AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::control_flow_helper_bind_if(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    ConditionWithHint::new_op_index(
                                        AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >::float_less_than_or_equal(
                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                >,
                                            lhs.base,
                                            AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >::float_constant(
                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                    >,
                                                -f64::INFINITY,
                                                rep,
                                            ),
                                            rep.base,
                                        ),
                                        BranchHint::False,
                                    ),
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer::<
                                    MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                                >::set_variable::<AssemblerMachineOptimizationReducer>(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut VariableReducer<
                                            MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                                        >,
                                    result,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::float_constant(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        f64::INFINITY,
                                        rep,
                                    ),
                                );
                            } else if iteration == 1 && {
                                bound = AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::control_flow_helper_bind_else(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    &raw mut state,
                                ) as i32;
                                bound
                            } != 0
                            {
                                VariableReducer::<
                                    MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                                >::set_variable::<AssemblerMachineOptimizationReducer>(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut VariableReducer<
                                            MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                                        >,
                                    result,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::float_sqrt(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >::float_add(
                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                >,
                                            lhs,
                                            V::<UntaggedUnionFloat32>::from_op_index(AssemblerOpInterface::<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >::float_constant(
                                                &raw mut (*Self::asm(this)).base_reducer_stack
                                                    as *mut AssemblerOpInterface<
                                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                    >,
                                                0.0,
                                                rep,
                                            )),
                                            rep,
                                        ),
                                        rep,
                                    )
                                    .base,
                                );
                            }
                            if bound != 0 {
                                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::control_flow_helper_finish_if_block_machine_optimization_reducer(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::from_op_index(VariableReducer::<
                        MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                    >::get_variable(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut VariableReducer<
                                MachineOptimizationReducer<EmitProjectionReducerMachineOptimizationReducer>,
                            >,
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<UntaggedUnionFloat32>::new();
            let mut b = V::<UntaggedUnionFloat32>::new();
            let mut c = V::<UntaggedUnionFloat32>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::<Any>::from_v_float(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::<Any>::from_v_float(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::<Any>::from_v_float(b), -0.0)
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float_round_up(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, c, rep);
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float_negate(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, rhs, rep);
        }
        V::from_op_index(
            UniformReducerAdapterMachineOptimizationReducer::reduce_float_binop_2::<V<UntaggedUnionFloat32>>(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                lhs,
                rhs,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_binop(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_word_binop_3::<
                V<UntaggedUnionWord32>,
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                left,
                right,
                kind,
                rep,
            ));
        }
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(right))
        {
            return Self::reduce_word_binop(this, right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(left),
            rep,
            &raw mut _1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(right),
            rep,
            &raw mut _2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                WordBinopOpKind::Add => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    _1.wrapping_add(_2),
                    rep,
                ),
                WordBinopOpKind::Mul => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    _1.wrapping_mul(_2),
                    rep,
                ),
                WordBinopOpKind::BitwiseAnd => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    _1 & _2,
                    rep,
                ),
                WordBinopOpKind::BitwiseOr => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    _1 | _2,
                    rep,
                ),
                WordBinopOpKind::BitwiseXor => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    _1 ^ _2,
                    rep,
                ),
                WordBinopOpKind::Sub => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    _1.wrapping_sub(_2),
                    rep,
                ),
                WordBinopOpKind::SignedMulOverflownBits => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    if is_64 {
                        signed_mul_high64(_1 as isize, _2 as isize)
                    } else {
                        signed_mul_high32(_1 as i32, _2 as i32) as isize
                    } as usize,
                    rep,
                ),
                WordBinopOpKind::UnsignedMulOverflownBits => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    if is_64 {
                        unsigned_mul_high64(_1, _2)
                    } else {
                        unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                    },
                    rep,
                ),
                WordBinopOpKind::SignedDiv => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    if is_64 {
                        signed_div64(_1 as isize, _2 as isize)
                    } else {
                        signed_div32(_1 as i32, _2 as i32) as isize
                    } as usize,
                    rep,
                ),
                WordBinopOpKind::UnsignedDiv => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                    rep,
                ),
                WordBinopOpKind::SignedMod => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    if is_64 {
                        signed_mod64(_1 as isize, _2 as isize)
                    } else {
                        signed_mod32(_1 as i32, _2 as i32) as isize
                    } as usize,
                    rep,
                ),
                WordBinopOpKind::UnsignedMod => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                    rep,
                ),
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut right_bitfield = BitfieldCheck::detect(
                (*this).matcher,
                AssemblerMachineOptimizationReducer::output_graph(Self::asm(this)),
                right,
            );
            if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::to_bool_4(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::detect(
                    (*this).matcher,
                    AssemblerMachineOptimizationReducer::output_graph(Self::asm(this)),
                    left,
                );
                if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::to_bool_4(&raw const left_bitfield) {
                    let mut combined_bitfield = BitfieldCheck::try_combine(
                        optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                            &raw mut left_bitfield,
                        ),
                        *optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::deref_mut_4(
                            &raw mut right_bitfield,
                        ),
                    );
                    if optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::to_bool_4(
                        &raw const combined_bitfield,
                    ) {
                        let mut source = (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                            &raw mut combined_bitfield,
                        ))
                        .source;
                        if (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                            &raw mut combined_bitfield,
                        ))
                        .truncate_from_64_bit
                        {
                            source = V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::truncate_word64_to_word32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                ConstOrVWord64::from_v(V::<WordWithBits<64>>::cast::<UntaggedUnionWord32>(source)),
                            ));
                        }
                        return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            ConstOrVWord32::from_v(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_bitwise_and(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(source)),
                                ConstOrVWord32::new(
                                    (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                                        &raw mut combined_bitfield,
                                    ))
                                    .mask,
                                ),
                            )),
                            ConstOrVWord32::new(
                                (*optional_2::<BitfieldCheck, OptionalMoveBaseBitfieldCheck_2>::arrow_mut_4(
                                    &raw mut combined_bitfield,
                                ))
                                .masked_value,
                            ),
                        ));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<UntaggedUnionWord32>::new();
            let mut _1 = V::<UntaggedUnionWord32>::new();
            if WordBinopOp::is_associative(kind)
                && OperationMatcher::match_word_binop::<ValueMatchWord>(
                    (*this).matcher,
                    V::<Any>::from_v(left),
                    ValueMatchWord::new(&raw mut a),
                    ValueMatchWord::new(&raw mut _1),
                    OptionMatch::<WordBinopOpKind>::from_value(kind),
                    OptionMatch::<WordRepresentation>::from_value(rep),
                )
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher).get(VAnyOrNone::from_v(left))).saturated_use_count.is(0) {
                    return Self::reduce_word_binop(
                        this,
                        a,
                        Self::reduce_word_binop(this, _1, _2, kind, rep),
                        kind,
                        rep,
                    );
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return Self::reduce_word_binop(this, left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                        return V::from_v_word32_word_with_bits(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word32_equal(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(left)),
                            ConstOrVWord32::new(0),
                        ));
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<UntaggedUnionWord32>::new();
                    let mut y = V::<UntaggedUnionWord32>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::match_bitwise_xor(
                            (*this).matcher,
                            V::<Any>::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v(y), rep, &raw mut k)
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
                    let mut x = V::<UntaggedUnionWord32>::new();
                    let mut y = V::<UntaggedUnionWord32>::new();
                    let mut _1: usize = 0;
                    let mut _2 = right_value;
                    if OperationMatcher::match_bitwise_and::<UntaggedUnionWord32, ValueMatchWord>(
                        (*this).matcher,
                        V::<Any>::from_v(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher).match_integral_word_constant_usize(
                        V::<Any>::from_v(y),
                        rep,
                        &raw mut _1,
                        std::ptr::null_mut::<isize>(),
                    ) && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_bitwise_or(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, ConstOrVWord32::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<UntaggedUnionWord32> = if Self::is_word32_converted_to_word64(
                            this,
                            V::<Any>::from_v(left),
                            std::ptr::null_mut::<optional<bool>>(),
                        ) {
                            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(
                                Self::undo_word32_to_word64_conversion(this, left),
                            )
                        } else {
                            left
                        };
                        let mut a = V::<UntaggedUnionWord32>::new();
                        let mut b = V::<UntaggedUnionWord32>::new();
                        if OperationMatcher::match_word_add::<UntaggedUnionWord32, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::word32(),
                        ) && a.base.eq(b.base)
                        {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                0,
                                rep,
                            );
                        }
                        // CMP & 1  =>  CMP
                        if Self::is_bit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::try_match_heap_object(this, V::<Any>::from_v(left), 0) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                1,
                                rep,
                            );
                        } else if Operation::is_op_mask_t::<
                            { OP_MASK_T_MASK_1095216660735 },
                            { OpMaskT17179869266::VALUE },
                        >(AssemblerMachineOptimizationReducer::get(
                            Self::asm(this),
                            left.base,
                        )) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                0,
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
                        let mut x = V::<UntaggedUnionWord32>::new();
                        let mut y = V::<UntaggedUnionWord32>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher).match_constant_left_shift(
                            V::<Any>::from_v(left),
                            &raw mut x,
                            rep,
                            &raw mut l,
                        ) && l >= k_2
                        {
                            return left;
                        }
                        if OperationMatcher::match_word_add::<UntaggedUnionWord32, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(y),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word_constant(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        l,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<UntaggedUnionWord32>::new();
                            let mut x2 = V::<UntaggedUnionWord32>::new();
                            let mut y1 = V::<UntaggedUnionWord32>::new();
                            let mut y2 = V::<UntaggedUnionWord32>::new();
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                V::<Any>::from_v(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(x2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    x,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        y,
                                        right,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                V::<Any>::from_v(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(y2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    y,
                                    rep,
                                );
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if (*(*this).matcher).match_constant_left_shift(
                                V::<Any>::from_v(x),
                                &raw mut x1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    x,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        y,
                                        right,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if (*(*this).matcher).match_constant_left_shift(
                                V::<Any>::from_v(y),
                                &raw mut y1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word_add(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word_bitwise_and(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        x,
                                        right,
                                        rep,
                                    ),
                                    y,
                                    rep,
                                );
                            }
                        } else if OperationMatcher::match_word_mul(
                            (*this).matcher,
                            V::<Any>::from_v(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v(y),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return left;
                            }
                        }
                    }
                }
                WordBinopOpKind::SignedDiv => return Self::reduce_signed_div(this, left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return Self::reduce_unsigned_div(this, left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4::<isize, i32>(right_value_signed, any_of_3::<i32>::new(&0, &1, &-1)) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep);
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
                        let m = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_arithmetic(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, ConstOrVWord32::new(bits.wrapping_sub(1)), rep), ConstOrVWord32::new(bits.wrapping_sub(n)), rep);
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, m, rep), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_mul(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::int_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_mul(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, right, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::uint_div(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, right, rep), rep), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        if matches!(kind, WordBinopOpKind::Add) {
            let mut x = V::<UntaggedUnionWord32>::new();
            let mut y = V::<UntaggedUnionWord32>::new();
            let mut zero = V::<UntaggedUnionWord32>::new();
            // (0 - x) + y => y - x
            if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v(zero))
            {
                y = right;
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, y, x, rep);
            }
            // x + (0 - y) => x - y
            if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v(zero))
            {
                x = left;
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, y, rep);
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher).match_zero(V::<Any>::from_v(left))
            && eq_3::<WordBinopOpKind>(
                kind,
                any_of_2::<WordBinopOpKind>::new(
                    &WordBinopOpKind::SignedDiv,
                    &WordBinopOpKind::UnsignedDiv,
                    &WordBinopOpKind::UnsignedMod,
                    &WordBinopOpKind::SignedMod,
                ),
            )
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep);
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
                | WordBinopOpKind::UnsignedMod => return AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    0,
                    rep,
                ),
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        0,
                        rep,
                    );
                    let result = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, ConstOrVWord32::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, V::<Any>::from_v(left), V::<Any>::from_v(zero), rep.base)), ConstOrVWord32::new(0));
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::zero_extend_word32_to_rep(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let mut ror = Self::try_reduce_to_ror(this, left, right, kind, rep);
        if ror.to_bool() {
            return *optional::<V<UntaggedUnionWord32>>::deref_mut(&raw mut ror);
        }
        V::from_op_index(
            UniformReducerAdapterMachineOptimizationReducer::reduce_word_binop_3::<V<UntaggedUnionWord32>>(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_reduce_ror_in_tree(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional<V<UntaggedUnionWord32>> {
        // Traces tree of XOR or OR operations to find pairs of shifts that form
        // a rotation, and reduces them.
        //
        // Examples for 32-bit with another operand 'z':
        //   ((x << y) ^ z) ^ (x >>> (32 - y))  =>  (x ror (32 - y)) ^ z
        //   ((x << y) | z) | (x >>> (32 - y))  =>  (x ror (32 - y)) | z

        let max_operands: usize = 8;
        rt::object!(SmallVector<OpIndex, 8>, operands = <SmallVector<OpIndex, 8>>::construct_3());
        rt::object!(SmallVector<OpIndex, 8>, worklist = <SmallVector<OpIndex, 8>>::construct_3());
        <SmallVector<OpIndex, 8>>::push_back(worklist, left.base);
        <SmallVector<OpIndex, 8>>::push_back(worklist, right.base);
        let mut has_shl = false;
        let mut has_shr = false;
        // Searching for a tree of XORs (or ORs).
        while !<SmallVector<OpIndex, 8>>::empty(worklist) && <SmallVector<OpIndex, 8>>::size(operands) < max_operands {
            let current_op = *<SmallVector<OpIndex, 8>>::back(worklist);
            <SmallVector<OpIndex, 8>>::pop_back(worklist, 1);
            let binop = (*(*this).matcher).try_cast::<WordBinopOp, { OperationT::<WordBinopOp>::OPCODE as u8 }>(
                VAnyOrNone::from_op_index(current_op),
            );
            if !binop.is_null() && (*binop).kind == kind {
                <SmallVector<OpIndex, 8>>::push_back(worklist, WordBinopOp::right(binop).base);
                <SmallVector<OpIndex, 8>>::push_back(worklist, WordBinopOp::left(binop).base);
            } else {
                <SmallVector<OpIndex, 8>>::push_back(operands, current_op);
                let shift = (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(
                    VAnyOrNone::from_op_index(current_op),
                );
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
        if <SmallVector<OpIndex, 8>>::size(operands) <= 2 {
            return optional::new();
        }
        // Find a rotation pair and combine it with the remaining operands. We
        // reduce at most one pair at a time, as the rest will be caught when
        // reducing the combined result.
        let mut i: usize = 0;
        while i < <SmallVector<OpIndex, 8>>::size(operands) {
            'next: {
                let op1 = *<SmallVector<OpIndex, 8>>::index(operands, i);
                let s1 = (*(*this).matcher)
                    .try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_op_index(op1));
                if s1.is_null() {
                    break 'next;
                }
                let mut j = i + 1;
                while j < <SmallVector<OpIndex, 8>>::size(operands) {
                    'next2: {
                        let op2 = *<SmallVector<OpIndex, 8>>::index(operands, j);
                        let s2 = (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(
                            VAnyOrNone::from_op_index(op2),
                        );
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
                        if ShiftOp::left::<UntaggedUnionWord32>(shl_node)
                            .base
                            .ne(ShiftOp::left::<UntaggedUnionWord32>(shr_node).base)
                        {
                            break 'next2;
                        }
                        let mut l: u32 = 0;
                        let mut r: u32 = 0;
                        if (*(*this).matcher).match_integral_word32_constant(
                            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(shl_node)),
                            &raw mut l,
                        ) && (*(*this).matcher).match_integral_word32_constant(
                            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(shr_node)),
                            &raw mut r,
                        ) {
                            // Rotation requires that the effective shift amounts (masked by
                            // bit_width - 1) sum to the bit_width. This ensures that they are
                            // complementary and non-zero.
                            let mask = (rep.base.base.bit_width() as u32).wrapping_sub(1);
                            if (l & mask).wrapping_add(r & mask) == rep.base.base.bit_width() as u32 {
                                let ror = AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::rotate_right(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    ShiftOp::left::<UntaggedUnionWord32>(shl_node),
                                    ConstOrVWord32::from_v(ShiftOp::right(shr_node)),
                                    rep,
                                );
                                let mut result = ror;
                                let mut k: usize = 0;
                                while k < <SmallVector<OpIndex, 8>>::size(operands) {
                                    'next3: {
                                        if k == i || k == j {
                                            break 'next3;
                                        }
                                        result = AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >::word_binop(
                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                >,
                                            result,
                                            V::<UntaggedUnionWord32>::from_op_index(*<SmallVector<OpIndex, 8>>::index(
                                                operands, k,
                                            )),
                                            kind,
                                            rep,
                                        );
                                    }
                                    k += 1;
                                }
                                // Combine remaining worklist items to preserve expression.
                                while !<SmallVector<OpIndex, 8>>::empty(worklist) {
                                    result = AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word_binop(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        result,
                                        V::<UntaggedUnionWord32>::from_op_index(*<SmallVector<OpIndex, 8>>::back(
                                            worklist,
                                        )),
                                        kind,
                                        rep,
                                    );
                                    <SmallVector<OpIndex, 8>>::pop_back(worklist, 1);
                                }
                                return optional::from_v(result);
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
    pub unsafe fn try_reduce_to_ror(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: V<UntaggedUnionWord32>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> optional<V<UntaggedUnionWord32>> {
        // Recognize rotation, we are matcher.Matching and transforming as follows
        // (assuming kWord32, kWord64 is handled correspondingly):
        //   x << y         |  x >>> (32 - y)    =>  x ror (32 - y)
        //   x << (32 - y)  |  x >>> y           =>  x ror y
        //   x << y         ^  x >>> (32 - y)    =>  x ror (32 - y)   if 1 <= y < 32
        //   x << (32 - y)  ^  x >>> y           =>  x ror y          if 1 <= y < 32
        // (As well as the commuted forms.)
        // Note the side condition for XOR: the optimization doesn't hold for
        // an effective rotation amount of 0.

        if !utils::eq::<WordBinopOpKind>(
            kind,
            any_of::<WordBinopOpKind>::new(&WordBinopOpKind::BitwiseOr, &WordBinopOpKind::BitwiseXor),
        ) {
            return optional::new();
        }
        // Try chain optimization if we detect a potential chain.
        let ror = Self::try_reduce_ror_in_tree(this, left, right, kind, rep);
        if ror.to_bool() {
            return ror;
        }
        // Direct pair reduction otherwise.
        let mut high =
            (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v(left));
        if high.is_null() {
            return optional::new();
        }
        let mut low =
            (*(*this).matcher).try_cast::<ShiftOp, { OperationT::<ShiftOp>::OPCODE as u8 }>(VAnyOrNone::from_v(right));
        if low.is_null() {
            return optional::new();
        }
        if matches!((*low).kind, ShiftOpKind::ShiftLeft) {
            swap_ref::<*const ShiftOp>(&raw mut low, &raw mut high);
        }
        if !matches!((*high).kind, ShiftOpKind::ShiftLeft) || !matches!((*low).kind, ShiftOpKind::ShiftRightLogical) {
            return optional::new();
        }
        let x = ShiftOp::left::<UntaggedUnionWord32>(high);
        if ShiftOp::left::<UntaggedUnionWord32>(low).base.ne(x.base) {
            return optional::new();
        }
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(high)),
            rep,
            &raw mut _1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(low)),
            rep,
            &raw mut _2,
            std::ptr::null_mut::<isize>(),
        ) && _1.wrapping_add(_2) == rep.base.base.bit_width() as usize
            && _1 >= 0
            && _2 >= 0
        {
            if _1 == 0 || _2 == 0 {
                if matches!(kind, WordBinopOpKind::BitwiseXor) {
                    return optional::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        0,
                        rep,
                    ));
                } else {
                    return optional::from_v(x);
                }
            }
            return optional::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
            >::rotate_right(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                x,
                ConstOrVWord32::from_v(ShiftOp::right(low)),
                rep,
            ));
        }
        if matches!(kind, WordBinopOpKind::BitwiseXor) {
            // Can't guarantee that rotation amount is not 0.
            return optional::new();
        }
        let mut a = V::<UntaggedUnionWord32>::new();
        let mut b = V::<UntaggedUnionWord32>::new();
        let mut k: usize = 0;
        if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
            (*this).matcher,
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(high)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.eq(ShiftOp::right(low).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
            >::rotate_right(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                x,
                ConstOrVWord32::from_v(V::<WordWithBits<32>>::cast::<UntaggedUnionWord32>(b)),
                rep,
            ));
        } else if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
            (*this).matcher,
            V::<Any>::from_v_word32_word_with_bits(ShiftOp::right(low)),
            &raw mut a,
            &raw mut b,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(a),
            rep,
            &raw mut k,
            std::ptr::null_mut::<isize>(),
        ) && b.base.eq(ShiftOp::right(high).base)
            && k == rep.base.base.bit_width() as usize
        {
            return optional::from_v(AssemblerOpInterface::<
                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
            >::rotate_right(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                x,
                ConstOrVWord32::from_v(ShiftOp::right(low)),
                rep,
            ));
        }
        optional::new()
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: V<UntaggedUnionWord32>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<TupleWord> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterMachineOptimizationReducer::reduce_overflow_checked_binop_2::<
                    V<UntaggedUnionWord32>,
                >(this as *mut UniformReducerAdapterMachineOptimizationReducer, left, right, kind, rep),
            );
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v(right))
        {
            return Self::reduce_overflow_checked_binop(this, right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v(right), &raw mut _2)
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, &raw mut res),
                };
                return V::from_v_word32_pair(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::make_tuple_indices::<WordWithBits<32>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, res), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, overflow as i32)));
            }
        } else {
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v(right), &raw mut _2)
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, &raw mut res),
                };
                return V::from_v_word64_tuple(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::make_tuple_indices::<WordWithBits<64>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word64_constant_isize(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, res), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, overflow as i32)));
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if utils::eq::<OverflowCheckedBinopOpKind>(
            kind,
            any_of::<OverflowCheckedBinopOpKind>::new(
                &OverflowCheckedBinopOpKind::SignedAdd,
                &OverflowCheckedBinopOpKind::SignedSub,
            ),
        ) && (*(*this).matcher).match_zero(V::<Any>::from_v(right))
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::make_tuple_indices::<UntaggedUnionWord32>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0));
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::make_tuple_indices::<UntaggedUnionWord32>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep), AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, false as i32));
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::make_tuple_indices::<UntaggedUnionWord32>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, false as i32));
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::int_sub_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep), left, rep);
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::int_add_check_overflow(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, left, rep);
                }
            }
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedAdd) && left.base.eq(right.base) {
            let mut amount: u16 = 0;
            // untag_smi(x) + untag_smi(x)  =>  (x, false)
            // (where untag_smi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V::<WordWithBits<32>>::new();
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<WordWithBits<32>>(
                V::<Any>::from_v(left),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V::from_v_word32_pair(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::make_tuple_indices::<WordWithBits<32>>(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0)));
            }
            // t1 = untag_smi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where untag_smi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind = WordBinopOpKind::Add;
            let mut t1 = V::<WordWithBits<32>>::new();
            let mut tk = V::<WordWithBits<32>>::new();
            if OperationMatcher::match_word_binop::<ValueMatchWord32>(
                (*this).matcher,
                V::<Any>::from_v(left),
                ValueMatchWord32::new(&raw mut t1),
                ValueMatchWord32::new(&raw mut tk),
                OptionMatch::<WordBinopOpKind>::from_ptr(&raw mut bitwise_op_kind),
                OptionMatch::<WordRepresentation>::from_value(WordRepresentation::word32()),
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<WordWithBits<32>>(
                    V::<Any>::from_v_word32_word_with_bits(t1),
                    &raw mut x,
                    WordRepresentation::word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher)
                        .match_integral_word32_constant_i32(V::<Any>::from_v_word32_word_with_bits(tk), &raw mut k)
                    {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::make_tuple_indices::<UntaggedUnionWord32>(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >::word_binop(
                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                >,
                                            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(x),
                                            V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(
                                                AssemblerOpInterface::<
                                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                >::word32_constant_i32(
                                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                                        as *mut AssemblerOpInterface<
                                                            ReducerBase<
                                                                GraphEmitterMachineOptimizationReducerGraphVisitor,
                                                            >,
                                                        >,
                                                    k << 1,
                                                ),
                                            ),
                                            bitwise_op_kind,
                                            WordRepresentation::word32(),
                                        ),
                                        AssemblerOpInterface::<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >::word32_constant_i32(
                                            &raw mut (*Self::asm(this)).base_reducer_stack
                                                as *mut AssemblerOpInterface<
                                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                                >,
                                            0,
                                        ),
                                    );
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_overflow_checked_binop_2::<
            V<UntaggedUnionWord32>,
        >(this as *mut UniformReducerAdapterMachineOptimizationReducer, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop(
        this: *mut Self,
        al: V<WordWithBits<64>>,
        ah: V<WordWithBits<64>>,
        bl: V<WordWithBits<64>>,
        bh: V<WordWithBits<64>>,
        kind: Word64AddSub128BinopOpKind,
    ) -> V<TupleWord64Word64> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapterMachineOptimizationReducer::reduce_word64_add_sub128_binop_2::<V<WordWithBits<64>>>(
                    this as *mut UniformReducerAdapterMachineOptimizationReducer,
                    al,
                    ah,
                    bl,
                    bh,
                    kind,
                ),
            );
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, al, ah, bh);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word64_add3(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, Word64AddSub128BinopOp::left_low(nested), Word64AddSub128BinopOp::right_low(nested), bl);
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word64_add3(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, al, Word64AddSub128BinopOp::left_low(nested), Word64AddSub128BinopOp::right_low(nested));
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_word64_add_sub128_binop_2::<
            V<WordWithBits<64>>,
        >(this as *mut UniformReducerAdapterMachineOptimizationReducer, al, ah, bl, bh, kind))
    }

    #[inline]
    pub unsafe fn reduce_comparison(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_comparison_3::<
                V<Any>,
                RegisterRepresentation,
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                left,
                right,
                kind,
                rep,
            ));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return Self::reduce_compare_equal(this, left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(left),
            ));
            right = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(right),
            ));
        }
        if left.base.eq(right.base)
            && !utils::eq::<RegisterRepresentation>(
                rep,
                any_of::<RegisterRepresentation>::new(
                    &RegisterRepresentation::float32(),
                    &RegisterRepresentation::float64(),
                ),
            )
            && eq_3::<ComparisonOpKind>(
                kind,
                any_of_2::<ComparisonOpKind>::new(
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
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 1),
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0),
            }
        }
        // constant folding
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(right))
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq::<ComparisonOpKind>(
                        kind,
                        any_of::<ComparisonOpKind>::new(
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
                                ComparisonOpKind::SignedLessThan => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        (_1 < _2) as i32,
                                    );
                                }
                                ComparisonOpKind::SignedLessThanOrEqual => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        (_1 <= _2) as i32,
                                    );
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
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        (_1 < _2) as i32,
                                    );
                                }
                                ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        (_1 <= _2) as i32,
                                    );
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
                    if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    (_1 < _2) as i32,
                                );
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    (_1 <= _2) as i32,
                                );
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
                    if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                        && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                    {
                        match kind {
                            ComparisonOpKind::SignedLessThan => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    (_1 < _2) as i32,
                                );
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    (_1 <= _2) as i32,
                                );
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
            && Self::is_float32_converted_to_float64(this, left)
            && Self::is_float32_converted_to_float64(this, right)
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::comparison(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                Self::undo_float32_to_float64_conversion(this, V::<FloatWithBits<64>>::cast::<Any>(left)).base,
                Self::undo_float32_to_float64_conversion(this, V::<FloatWithBits<64>>::cast::<Any>(right)).base,
                kind,
                RegisterRepresentation::float32(),
            );
        }
        if rep.base.is_word() {
            let rep_w = WordRepresentation::with_rep(rep);
            if matches!(kind, ComparisonOpKind::UnsignedLessThanOrEqual) {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 1);
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.max_unsigned_value()
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 1);
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, V::<Any>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep_w)), rep_w.base);
                }
            }
            if matches!(kind, ComparisonOpKind::UnsignedLessThan) {
                // x < 0  =>  false
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0);
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if (*(*this).matcher).match_integral_word_constant_usize(
                    left,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == rep.base.max_unsigned_value()
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0);
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<UntaggedUnionWord32>::new();
            let mut y = V::<UntaggedUnionWord32>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                right,
                &raw mut y,
                rep_w,
                &raw mut _2,
            ) && _1 == _2
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::comparison(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x.base, y.base, kind, rep_w.base);
            }
            // (x >> k1) </<= k2  =>  x </<= (k2 << k1)  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            let mut x = V::<UntaggedUnionWord32>::new();
            let mut _1: u16 = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(VAnyOrNone::from_v_any(left))).saturated_use_count.is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::comparison(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x.base, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, unsigned(_2).wrapping_shl(_1 as u32), rep_w).base, kind, rep_w.base);
                }
            }
            // k2 </<= (x >> k1)  =>  (k2 << k1) </<= x  if shifts reversible
            // Only perform the transformation if the shift is not used yet, to
            // avoid keeping both the shift and x alive.
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                right,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(left, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(VAnyOrNone::from_v_any(right))).saturated_use_count.is(0) {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::comparison(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, unsigned(_2).wrapping_shl(_1 as u32), rep_w).base, x.base, kind, rep_w.base);
                }
            }
            // Map 64bit to 32bit comparisons.
            if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                let mut left_sign_extended = optional::<bool>::new_bool();
                let mut right_sign_extended = optional::<bool>::new_bool();
                if Self::is_word32_converted_to_word64(this, left, &raw mut left_sign_extended)
                    && Self::is_word32_converted_to_word64(this, right, &raw mut right_sign_extended)
                {
                    if ne_v_bool(&raw const left_sign_extended, &true)
                        && ne_v_bool(&raw const right_sign_extended, &true)
                    {
                        // Both sides were zero-extended, so the resulting comparison always
                        // behaves unsigned even if it was a signed 64bit comparison.
                        let set_signed = MachineOptimizationReducerReduceComparisonClosure::<
                            EmitProjectionReducerMachineOptimizationReducer,
                        > {
                            _empty: 0,
                            _of: std::marker::PhantomData,
                        };
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::comparison(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, Self::undo_word32_to_word64_conversion(this, V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<Any>(left))).base, Self::undo_word32_to_word64_conversion(this, V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<Any>(right))).base, MachineOptimizationReducerReduceComparisonClosure::<EmitProjectionReducerMachineOptimizationReducer>::call(&raw const set_signed, kind, false), WordRepresentation::word32().base);
                    } else if ne_v_bool(&raw const left_sign_extended, &false)
                        && ne_v_bool(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::comparison(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, Self::undo_word32_to_word64_conversion(this, V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<Any>(left))).base, Self::undo_word32_to_word64_conversion(this, V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(V::<WordWithBits<64>>::cast::<Any>(right))).base, kind, WordRepresentation::word32().base);
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_comparison_3::<
            V<Any>,
            RegisterRepresentation,
        >(this as *mut UniformReducerAdapterMachineOptimizationReducer, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_shift(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        right: V<WordWithBits<32>>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_shift_3::<
                V<UntaggedUnionWord32>,
                V<WordWithBits<32>>,
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                left,
                right,
                kind,
                rep,
            ));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher)
                .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(right), &raw mut amount)
            {
                amount = amount & (rep.base.base.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::unreachable(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>);
                                return V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => {
                                return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word32_constant_i32(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    (c_signed as i32).wrapping_shr(amount),
                                ));
                            }
                            WordRepresentationEnum::Word64 => {
                                return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word64_constant_isize(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    c_signed.wrapping_shr(amount),
                                ));
                            }
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                (c_unsigned as u32).wrapping_shr(amount),
                            ));
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word64_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                c_unsigned.wrapping_shr(amount),
                            ));
                        }
                    },
                    ShiftOpKind::ShiftLeft => return AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        c_unsigned.wrapping_shl(amount),
                        rep,
                    ),
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                rotate_right32(c_unsigned as u32, amount),
                            ));
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word64_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                rotate_right64(c_unsigned, amount as usize),
                            ));
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<UntaggedUnionWord32>::from_v_word32_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                rotate_left32(c_unsigned as u32, amount),
                            ));
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word64_constant(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                rotate_left64(c_unsigned, amount as usize),
                            ));
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if (*(*this).matcher)
            .match_integral_word32_constant_i32(V::<Any>::from_v_word32_word_with_bits(right), &raw mut amount)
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
                let mut x = V::<UntaggedUnionWord32>::new();
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v(left),
                    &raw mut x,
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_arithmetic_shift_out_zeros(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, ConstOrVWord32::new(k.wrapping_sub(l) as u32), rep);
                    } else if k < l {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_left(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, ConstOrVWord32::new(l.wrapping_sub(k) as u32), rep);
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher).match_constant_right_shift::<UntaggedUnionWord32>(
                    V::<Any>::from_v(left),
                    &raw mut x,
                    rep,
                    &raw mut k,
                ) && k == amount
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, rep.max_unsigned_value().wrapping_shl(k as u32), rep), rep);
                }
            }
            if utils::eq::<ShiftOpKind>(
                kind,
                any_of::<ShiftOpKind>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v(left),
                    &raw mut x,
                    ShiftOpKind::ShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.base.base.bit_width() as i32 - 1 && Self::is_bit(this, x) {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep), x, rep);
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
            if eq_4::<ShiftOpKind, ShiftOpKind>(
                kind,
                any_of_3::<ShiftOpKind>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    &ShiftOpKind::ShiftRightLogical,
                ),
            ) {
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher).match_constant_shift(
                    V::<Any>::from_v(left),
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
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, ConstOrVWord32::new(inner_amount.wrapping_add(amount) as u32), combined_kind, rep);
                    }
                    if matches!(inner_kind, ShiftOpKind::ShiftRightLogical)
                        && matches!(kind, ShiftOpKind::ShiftRightLogical)
                    {
                        return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, ConstOrVWord32::new(inner_amount.wrapping_add(amount) as u32), ShiftOpKind::ShiftRightLogical, rep);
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
            let mut amount = V::<WordWithBits<32>>::new();
            let mut mask: usize = 0;
            if OperationMatcher::match_bitwise_and_with_constant::<32, u32>(
                (*this).matcher,
                V::<Any>::from_v_word32_word_with_bits(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    left,
                    ConstOrVWord32::from_v(amount),
                    kind,
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_shift_3::<
            V<UntaggedUnionWord32>,
            V<WordWithBits<32>>,
        >(this as *mut UniformReducerAdapterMachineOptimizationReducer, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_branch(
        this: *mut Self,
        condition: OpIndex,
        mut if_true: *mut Block,
        mut if_false: *mut Block,
        mut hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_op_index(condition));
            if decision.to_bool() {
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::goto(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    if *optional::<bool>::deref_mut(&raw mut decision) { if_true } else { if_false },
                );
                return V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            {
                rt::local!(
                    new_condition =
                        optional::<OpIndex>::construct_from_optional_move(&mut Self::reduce_branch_condition(
                            this,
                            V::<WordWithBits<32>>::from_op_index(condition),
                            &raw mut negated
                        ))
                );
                if (*new_condition).to_bool() {
                    if negated {
                        swap_ref::<*mut Block>(&raw mut if_true, &raw mut if_false);
                        hint = negate_branch_hint(hint);
                    }
                    return Self::reduce_branch(
                        &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                        *optional::<OpIndex>::value_mut(new_condition),
                        if_true,
                        if_false,
                        hint,
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_branch_op_index(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            condition,
            if_true,
            if_false,
            hint,
        ))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_deoptimize_if_word32(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(condition));
        if decision.to_bool() {
            if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::deoptimize(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    frame_state,
                    parameters,
                );
            }
            // `deoptimize_if` doesn't produce a value.
            return V::invalid();
        }
        let mut new_condition = Self::reduce_branch_condition(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            Self::reduce_deoptimize_if(
                &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                *OptionalWord32::value_mut(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V::<None_>::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_deoptimize_if_word32(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                    AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::wasm_trap_eager_frame_state(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, frame_state, trap_id);
                }
                // `trap_if` doesn't produce a value.
                return V::invalid();
            }
            let mut new_condition = Self::reduce_branch_condition(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return Self::reduce_trap_if(
                    &raw mut (*Self::asm(this)).base_reducer_stack as *mut Self,
                    *OptionalWord32::value_mut(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_trap_if_word32(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            condition,
            frame_state,
            negated,
            trap_id,
        ))
    }

    #[inline]
    pub unsafe fn reduce_select_3(
        this: *mut Self,
        cond: V<WordWithBits<32>>,
        mut vtrue: V<Any>,
        mut vfalse: V<Any>,
        rep: RegisterRepresentation,
        hint: BranchHint,
        implem: SelectOpImplementation,
    ) -> V<Any> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to remove the Select.
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(cond));
            if decision.to_bool() {
                return *if *optional::<bool>::deref_mut(&raw mut decision) { &raw mut vtrue } else { &raw mut vfalse };
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_select_3::<
            V<WordWithBits<32>>,
            V<Any>,
            { OperationT::<SelectOp>::OPCODE as u8 },
        >(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            cond,
            vtrue,
            vfalse,
            rep,
            hint,
            implem,
        ))
    }

    #[inline]
    pub unsafe fn reduce_static_assert_2(
        this: *mut Self,
        condition: V<WordWithBits<32>>,
        source: *const i8,
    ) -> V<None_> {
        'no_change: {
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *optional::<bool>::deref_mut(&raw mut decision) {
                    // Drop the assert, the condition holds true.
                    return V::invalid();
                } else {
                    // Leave the assert, as the condition is not true.
                    break 'no_change;
                }
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_static_assert_word32(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            condition,
            source,
        ))
    }

    #[inline]
    pub unsafe fn reduce_switch(
        this: *mut Self,
        input: V<WordWithBits<32>>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher)
                .match_integral_word32_constant_i32(V::<Any>::from_v_word32_word_with_bits(input), &raw mut value)
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::goto(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            (*if_value).destination,
                        );
                        return V::new();
                    }
                }
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::goto(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    default_case,
                );
                return V::new();
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_switch_word32_2(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            input,
            cases,
            default_case,
            default_hint,
        ))
    }

    #[inline]
    pub unsafe fn reduce_store(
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
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if stored_rep.size_in_bytes() <= 4 {
                value =
                    Self::try_remove_word32_to_word64_conversion(this, V::<UntaggedUnionWord32>::from_op_index(value))
                        .base;
            }
            index = OptionalOpIndex::from_op_index(Self::reduce_memory_index(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = Self::reduce_with_truncation(
                        this,
                        V::<UntaggedUnionWord32>::from_op_index(value),
                        u8::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::reduce_with_truncation(
                        this,
                        V::<UntaggedUnionWord32>::from_op_index(value),
                        u16::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::reduce_with_truncation(
                        this,
                        V::<UntaggedUnionWord32>::from_op_index(value),
                        u32::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid()
                && (*(*this).matcher)
                    .is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT1099511627840::VALUE }>(
                        VAnyOrNone::from_op_index(base_idx),
                    )
            {
                let base = (*(*this).matcher).cast::<WordBinopOp>(VAnyOrNone::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::store_optional_op_index_atomic_memory_order(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::invalid();
            }
            return V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_store_4(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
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
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_store_4(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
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
    pub unsafe fn reduce_load(
        this: *mut Self,
        mut base_idx: OpIndex,
        mut index: OptionalOpIndex,
        kind: LoadOpKind,
        loaded_rep: MemoryRepresentation,
        result_rep: RegisterRepresentation,
        mut offset: i32,
        mut element_scale: u8,
    ) -> OpIndex {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            loop {
                index = OptionalOpIndex::from_op_index(Self::reduce_memory_index(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base_bit() && !index.base.valid() {
                    let mut left = V::<WordWithBits<64>>::new();
                    let mut right = V::<WordWithBits<64>>::new();
                    if OperationMatcher::match_word_add::<WordWithBits<64>, ValueMatchWord64>(
                        (*this).matcher,
                        V::<Any>::from_op_index(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::word_ptr(),
                    ) && Self::try_adjust_offset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher).get(VAnyOrNone::from_v_word64_word_with_bits(right)),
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
                    .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_op_index(base_idx));
                if !base.is_null()
                    && utils::eq::<ConstantOpKind>(
                        (*base).kind,
                        any_of::<ConstantOpKind>::new(
                            &ConstantOpKind::HeapObject,
                            &ConstantOpKind::CompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map)
                        && utils::eq::<MemoryRepresentation>(
                            loaded_rep,
                            any_of::<MemoryRepresentation>::new(
                                &MemoryRepresentation::tagged_pointer(),
                                &MemoryRepresentation::any_tagged(),
                            ),
                        )
                    {
                        // Only few loads should be loading the map from a ConstantOp
                        // HeapObject, so unparking the JSHeapBroker here rather than before
                        // the optimization pass itself it probably more efficient.

                        if !(*this).broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            let map = try_make_ref::<Map, MapRef>(
                                (*this).broker,
                                HeapObject::map(ConstantOp::handle(base).arrow_heap_object().arrow()),
                                FlagsFooEnum::new(),
                            );
                            if Self::map_load_can_be_constant_folded(this, map) {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::heap_constant::<Map, (), (), ()>(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    MapRef::object(ArrowOperatorHelper::<MapRef>::arrow(&mut map.arrow())),
                                )
                                .base;
                            }
                        }
                    }
                    if offset as usize == offset_of!(String, length)
                        && eq_memory_representation(loaded_rep, MemoryRepresentation::uint32())
                    {
                        if !(*this).broker.is_null() {
                            rt::object!(scope = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            let ref_ = try_make_ref_handle_heap_object(
                                (*this).broker,
                                ConstantOp::handle(base),
                                FlagsFooEnum::new(),
                            );
                            if ref_.has_value()
                                && ObjectRef::is_string(
                                    ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut ref_.arrow()) as *const ObjectRef
                                )
                            {
                                return AssemblerOpInterface::<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >::word32_constant(
                                    &raw mut (*Self::asm(this)).base_reducer_stack
                                        as *mut AssemblerOpInterface<
                                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                        >,
                                    StringRef::length(&ObjectRef::as_string(
                                        ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut ref_.arrow())
                                            as *const ObjectRef,
                                    )),
                                )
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
            if !index.base.valid()
                && (*(*this).matcher)
                    .is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT1099511627840::VALUE }>(
                        VAnyOrNone::from_op_index(base_idx),
                    )
            {
                let base = (*(*this).matcher).cast::<WordBinopOp>(VAnyOrNone::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::load_optional_op_index_register_representation(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapterMachineOptimizationReducer::reduce_load_4::<
                { OperationT::<LoadOp>::OPCODE as u8 },
            >(
                this as *mut UniformReducerAdapterMachineOptimizationReducer,
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        UniformReducerAdapterMachineOptimizationReducer::reduce_load_4::<{ OperationT::<LoadOp>::OPCODE as u8 }>(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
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
    pub unsafe fn reduce_simd256_extract128_lane(
        this: *mut Self,
        input: V<WordWithBits<256>>,
        lane: u8,
    ) -> V<WordWithBits<128>> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = Operation::try_cast::<
                Simd256ConstantOp,
                { OperationT::<Simd256ConstantOp>::OPCODE as u8 },
            >(AssemblerMachineOptimizationReducer::get(Self::asm(this), input.base));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::simd128_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, array::<u8, 32>::data_const(&raw const (*constant_input).value)),
                1 => return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::simd128_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, array::<u8, 32>::index_const(&raw const (*constant_input).value, (SIMD256_SIZE / 2) as usize)),
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_simd256_extract128_lane_simd256(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            input,
            lane,
        ))
    }

    #[inline]
    pub unsafe fn reduce_compare_equal(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        rep: RegisterRepresentation,
    ) -> V<WordWithBits<32>> {
        if left.base.eq(right.base) && !rep.base.is_float() {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant_i32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 1);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(left),
            ));
            right = V::<Any>::from_v(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<UntaggedUnionWord32>::cast::<Any>(right),
            ));
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(right))
        {
            return Self::reduce_compare_equal(this, right, left, rep);
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(right)) {
            if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(VAnyOrNone::from_v_any(left)) {
                // k1 == k2  =>  k
                match rep.value() {
                    RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                        let mut _1: usize = 0;
                        let mut _2: usize = 0;
                        if (*(*this).matcher).match_integral_word_constant_usize(
                            left,
                            WordRepresentation::with_rep(rep),
                            &raw mut _1,
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                (_1 == _2) as i32,
                            );
                        }
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                    }
                    RegisterRepresentationEnum::Float32 => {
                        let mut _1 = 0.0f32;
                        let mut _2 = 0.0f32;
                        if (*(*this).matcher).match_float32_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float32_constant(right, &raw mut _2)
                        {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                (_1 == _2) as i32,
                            );
                        }
                    }
                    RegisterRepresentationEnum::Float64 => {
                        let mut _1 = 0.0f64;
                        let mut _2 = 0.0f64;
                        if (*(*this).matcher).match_float64_constant(left, &raw mut _1)
                            && (*(*this).matcher).match_float64_constant(right, &raw mut _2)
                        {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                (_1 == _2) as i32,
                            );
                        }
                    }
                    RegisterRepresentationEnum::Tagged => 'switch: {
                        let mut o1 = Handle::<HeapObject>::new();
                        let mut o2 = Handle::<HeapObject>::new();
                        if (*(*this).matcher).match_heap_constant(left, &raw mut o1)
                            && (*(*this).matcher).match_heap_constant(right, &raw mut o2)
                        {
                            rt::object!(unparked = UnparkedScopeIfNeeded::construct((*this).broker, true));
                            if is_string_heap_object(o1.deref_heap_object())
                                && is_string_heap_object(o2.deref_heap_object())
                            {
                                // If handles refer to the same object, we can eliminate the
                                // check.
                                if o1.base.address() == o2.base.address() {
                                    return AssemblerOpInterface::<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >::word32_constant_i32(
                                        &raw mut (*Self::asm(this)).base_reducer_stack
                                            as *mut AssemblerOpInterface<
                                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                            >,
                                        1,
                                    );
                                }
                                // But if they are different, we cannot eliminate the
                                // comparison, because the objects might be different now, but
                                // if they contain the same content, they might be internalized
                                // to the same object eventually.
                                break 'switch;
                            }
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                (o1.base.address() == o2.base.address()) as i32,
                            );
                        }
                        if (Self::try_match_heap_object(this, left, 0)
                            && (*(*this).matcher)
                                .is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT17179869266::VALUE }>(
                                    VAnyOrNone::from_v_any(right),
                                ))
                            || (Self::try_match_heap_object(this, right, 0)
                                && (*(*this).matcher)
                                    .is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT17179869266::VALUE }>(
                                        VAnyOrNone::from_v_any(left),
                                    ))
                        {
                            // Comparing a HeapObject with a Smi always returns false.
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::word32_constant_i32(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                0,
                            );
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
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut y = V::<UntaggedUnionWord32>::new();
                if OperationMatcher::match_word_sub::<UntaggedUnionWord32, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut x,
                    &raw mut y,
                    rep_w,
                ) && (*(*this).matcher).match_zero(right)
                {
                    return Self::reduce_compare_equal(this, V::<Any>::from_v(x), V::<Any>::from_v(y), rep);
                }
                //     ((x >> shift_amount) & mask) == k
                // =>  (x & (mask << shift_amount)) == (k << shift_amount)
                let mut shift = V::<UntaggedUnionWord32>::new();
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut mask_op = V::<UntaggedUnionWord32>::new();
                let mut shift_amount: i32 = 0;
                let mut mask: usize = 0;
                let mut k: usize = 0;
                if OperationMatcher::match_bitwise_and::<UntaggedUnionWord32, ValueMatchWord>(
                    (*this).matcher,
                    left,
                    &raw mut shift,
                    &raw mut mask_op,
                    rep_w,
                ) && (*(*this).matcher).match_constant_right_shift::<UntaggedUnionWord32>(
                    V::<Any>::from_v(shift),
                    &raw mut x,
                    rep_w,
                    &raw mut shift_amount,
                ) && (*(*this).matcher).match_integral_word_constant_usize(
                    V::<Any>::from_v(mask_op),
                    rep_w,
                    &raw mut mask,
                    std::ptr::null_mut::<isize>(),
                ) && (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && mask <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                    && k <= rep.base.max_unsigned_value().wrapping_shr(shift_amount as u32)
                {
                    return Self::reduce_compare_equal(this, V::<Any>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_bitwise_and(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, x, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, mask.wrapping_shl(shift_amount as u32), rep_w), rep_w)), V::<Any>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, k.wrapping_shl(shift_amount as u32), rep_w)), rep_w.base);
                }
                // (x >> k1) == k2  =>  x == (k2 << k1)  if shifts reversible
                // Only perform the transformation if the shift is not used yet, to
                // avoid keeping both the shift and x alive.
                let mut x = V::<UntaggedUnionWord32>::new();
                let mut _1: u16 = 0;
                let mut _2: isize = 0;
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<UntaggedUnionWord32>(
                    left,
                    &raw mut x,
                    rep_w,
                    &raw mut _1,
                ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                    && Self::count_leading_sign_bits(_2, rep_w) > _1
                    && (*(*(*this).matcher).get(VAnyOrNone::from_v_any(left))).saturated_use_count.is(0)
                {
                    return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, V::<Any>::from_v(x), V::<Any>::from_v(AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, unsigned(_2).wrapping_shl(_1 as u32), rep_w)), rep_w.base);
                }
                // Map 64bit to 32bit equals.
                if eq(rep_w.base.base, WordRepresentation::word64().base.base) {
                    let mut left_sign_extended = optional::<bool>::new_bool();
                    let mut right_sign_extended = optional::<bool>::new_bool();
                    if Self::is_word32_converted_to_word64(this, left, &raw mut left_sign_extended)
                        && Self::is_word32_converted_to_word64(this, right, &raw mut right_sign_extended)
                    {
                        if eq_bool(&raw const left_sign_extended, &raw const right_sign_extended) {
                            return AssemblerOpInterface::<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >::equal(
                                &raw mut (*Self::asm(this)).base_reducer_stack
                                    as *mut AssemblerOpInterface<
                                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                    >,
                                V::<Any>::from_v_word32_word_with_bits(Self::undo_word32_to_word64_conversion(
                                    this,
                                    V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(
                                        V::<WordWithBits<64>>::cast::<Any>(left),
                                    ),
                                )),
                                V::<Any>::from_v_word32_word_with_bits(Self::undo_word32_to_word64_conversion(
                                    this,
                                    V::<UntaggedUnionWord32>::from_v_word64_word_with_bits(
                                        V::<WordWithBits<64>>::cast::<Any>(right),
                                    ),
                                )),
                                WordRepresentation::word32().base,
                            );
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapterMachineOptimizationReducer::reduce_comparison_3::<
            V<Any>,
            RegisterRepresentation,
        >(
            this as *mut UniformReducerAdapterMachineOptimizationReducer,
            left,
            right,
            ComparisonOpKind::Equal,
            rep,
        ))
    }

    #[inline]
    pub unsafe fn try_adjust_index(
        this: *mut Self,
        offset: i32,
        index: *mut OpIndex,
        maybe_constant: *const Operation,
        element_scale: u8,
    ) -> bool {
        if !Operation::is::<{ OPERATION_T_OPCODE as u8 }>(maybe_constant) {
            return false;
        }
        let constant = Operation::cast_const::<ConstantOp>(maybe_constant);
        if ne((*constant).rep.base, WordRepresentation::word_ptr().base.base) || !ConstantOp::is_integral(constant) {
            // This can only happen in unreachable code. Ideally, we identify this
            // situation and use `__ Unreachable()`. However, this is difficult to
            // do from within this helper, so we just don't perform the reduction.
            return false;
        }
        let diff = ConstantOp::signed_integral(constant);
        let mut new_index: isize = 0;
        if !signed_add_overflow64(offset as isize, diff.wrapping_shl(element_scale as u32), &raw mut new_index) {
            *index = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::int_ptr_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, new_index).base;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn undo_float32_to_float64_conversion(
        this: *mut Self,
        value: V<FloatWithBits<64>>,
    ) -> V<FloatWithBits<32>> {
        let mut input = V::<FloatWithBits<32>>::new();
        if OperationMatcher::match_change::<FloatWithBits<32>, f32>(
            (*this).matcher,
            V::<Any>::from_v_float64(value),
            <ValueMatch<FloatWithBits<32>>>::new(&raw mut input),
            OptionMatch::<ChangeOpKind>::from_value(ChangeOpKind::FloatConversion),
            OptionMatch::<ChangeOpAssumption>::new(),
            OptionMatch::<RegisterRepresentation>::from_value(RegisterRepresentation::float32()),
            OptionMatch::<RegisterRepresentation>::from_value(RegisterRepresentation::float64()),
        ) {
            return input;
        }
        let mut c = 0.0f64;
        if (*(*this).matcher).match_float64_constant(V::<Any>::from_v_float64(value), &raw mut c)
            && double_to_float32(c) as f64 == c
        {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::float32_constant_f32(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, double_to_float32(c));
        }
        unreachable!()
    }

    #[inline]
    pub unsafe fn undo_word32_to_word64_conversion(
        this: *mut Self,
        value: V<UntaggedUnionWord32>,
    ) -> V<WordWithBits<32>> {
        let op = (*(*this).matcher)
            .try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(VAnyOrNone::from_v(value));
        if !op.is_null() {
            return V::cast::<UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>>(ChangeOp::input::<
                UntaggedUnion<UntaggedUnionWord32, UntaggedUnionFloat32>,
            >(op));
        }
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_constant(
            &raw mut (*Self::asm(this)).base_reducer_stack
                as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
            ConstantOp::word32((*(*this).matcher).cast::<ConstantOp>(VAnyOrNone::from_v(value))),
        )
    }

    #[inline]
    pub unsafe fn reduce_with_truncation(
        this: *mut Self,
        value: V<UntaggedUnionWord32>,
        truncation_mask: usize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // Remove bitwise-and with a mask whose zero-bits are not observed.
        let mut input = V::<UntaggedUnionWord32>::new();
        let mut mask = V::<UntaggedUnionWord32>::new();
        let mut mask_value: usize = 0;
        if OperationMatcher::match_bitwise_and::<UntaggedUnionWord32, ValueMatchWord>(
            (*this).matcher,
            V::<Any>::from_v(value),
            &raw mut input,
            &raw mut mask,
            rep,
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v(mask),
            rep,
            &raw mut mask_value,
            std::ptr::null_mut::<isize>(),
        ) {
            if (mask_value & truncation_mask) == truncation_mask {
                return Self::reduce_with_truncation(this, input, truncation_mask, rep);
            }
        }
        let mut left_shift_amount: i32 = 0;
        let mut right_shift_amount: i32 = 0;
        let mut value_rep = WordRepresentation::new();
        let mut left_shift = V::<UntaggedUnionWord32>::new();
        let mut right_shift_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
        let mut left_shift_input = V::<UntaggedUnionWord32>::new();
        if (*(*this).matcher).match_constant_shift(
            V::<Any>::from_v(value),
            &raw mut left_shift,
            &raw mut right_shift_kind,
            &raw mut value_rep,
            &raw mut right_shift_amount,
        ) && ShiftOp::is_right_shift(right_shift_kind)
            && (*(*this).matcher).match_constant_shift_shift_op_kind(
                V::<Any>::from_v(left_shift),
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
                let shift_amount = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    right_shift_amount.wrapping_sub(left_shift_amount),
                );
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    left_shift_input,
                    ConstOrVWord32::from_v(shift_amount),
                    right_shift_kind,
                    value_rep,
                );
            } else if left_shift_amount > right_shift_amount {
                let shift_amount = AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::word32_constant_i32(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    left_shift_amount.wrapping_sub(right_shift_amount),
                );
                return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    left_shift_input,
                    ConstOrVWord32::from_v(shift_amount),
                    ShiftOpKind::ShiftLeft,
                    value_rep,
                );
            }
        }
        value
    }

    #[inline]
    pub unsafe fn reduce_signed_div(
        this: *mut Self,
        left: V<UntaggedUnionWord32>,
        right: isize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // left / -1 => 0 - left
        if right == -1 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    0,
                    rep,
                ),
                left,
                rep,
            );
        }
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / min_signed_value  =>  left == min_signed_value
        if right == rep.min_signed_value() {
            let equal_op =
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::equal(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    V::<Any>::from_v(left),
                    V::<Any>::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word_constant(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        right as usize,
                        rep,
                    )),
                    rep.base,
                );
            if eq(rep.base.base, WordRepresentation::word64().base.base) {
                return V::from_v_word64_word_with_bits(AssemblerOpInterface::<
                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                >::change_uint32_to_uint64(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    ConstOrVWord32::from_v(equal_op),
                ));
            } else {
                return V::from_v_word32_word_with_bits(equal_op);
            }
        }
        // left / -right  => -(left / right)
        if right < 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(
                &raw mut (*Self::asm(this)).base_reducer_stack
                    as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    0,
                    rep,
                ),
                Self::reduce_signed_div(this, left, abs_isize(right) as isize, rep),
                rep,
            );
        }
        let mut quotient = left;
        if is_power_of_two_isize(right) {
            let shift = which_power_of_two_isize(right) as u32;
            if shift > 1 {
                quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_arithmetic(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, quotient, ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
            }
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, quotient, ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(shift)), rep);
            quotient =
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(
                    &raw mut (*Self::asm(this)).base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    quotient,
                    left,
                    rep,
                );
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_arithmetic(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, quotient, ConstOrVWord32::new(shift), rep);
            return quotient;
        }
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul =
            MachineOptimizationReducerReduceSignedDivClosure::<EmitProjectionReducerMachineOptimizationReducer> {
                this_: this,
                left,
            };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            MachineOptimizationReducerReduceSignedDivClosure::<EmitProjectionReducerMachineOptimizationReducer>::call_i32(&raw const lower_to_mul, right as i32, WordRepresentation::word32())
        } else {
            MachineOptimizationReducerReduceSignedDivClosure::<EmitProjectionReducerMachineOptimizationReducer>::call_isize(&raw const lower_to_mul, right, WordRepresentation::word64())
        }
    }

    #[inline]
    pub unsafe fn reduce_unsigned_div(
        this: *mut Self,
        mut left: V<UntaggedUnionWord32>,
        mut right: usize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        // left / 0 => 0
        if right == 0 {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, 0, rep);
        }
        // left / 1 => left
        if right == 1 {
            return left;
        }
        // left / 2^k  => left >> k
        if is_power_of_two_usize(right) {
            return AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, ConstOrVWord32::new(which_power_of_two(right) as u32), rep);
        }
        // If `right` is even, we can avoid using the expensive fixup by
        // shifting `left` upfront.
        let shift = count_trailing_zeros(right);
        left = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, left, ConstOrVWord32::new(shift), rep);
        right = right.wrapping_shr(shift);
        // Compute the magic number for `right`, using a generic lambda to treat
        // 32- and 64-bit uniformly.
        let lower_to_mul =
            MachineOptimizationReducerReduceUnsignedDivClosure::<EmitProjectionReducerMachineOptimizationReducer> {
                this_: this,
                left,
                shift,
            };
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            MachineOptimizationReducerReduceUnsignedDivClosure::<EmitProjectionReducerMachineOptimizationReducer>::call_u32(&raw const lower_to_mul, right as u32, WordRepresentation::word32())
        } else {
            MachineOptimizationReducerReduceUnsignedDivClosure::<EmitProjectionReducerMachineOptimizationReducer>::call_usize(&raw const lower_to_mul, right, WordRepresentation::word64())
        }
    }

    #[inline]
    pub unsafe fn reduce_branch_condition(
        this: *mut Self,
        mut condition: V<WordWithBits<32>>,
        negated: *mut bool,
    ) -> OptionalWord32 {
        // TODO(dmercadier): consider generalizing this function both Word32 and
        // Word64.
        let mut reduced = false;
        loop {
            // x == 0  =>  x with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher).match_equal(
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut left,
                &raw mut right,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v_word32_word_with_bits(right))
            {
                reduced = true;
                condition = left;
                *negated = !*negated;
                continue;
            }
            // x - y  =>  x == y with flipped branches
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if OperationMatcher::match_word_sub::<WordWithBits<32>, ValueMatchWord32>(
                (*this).matcher,
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut left,
                &raw mut right,
                WordRepresentation::word32(),
            ) {
                reduced = true;
                condition = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word32_equal(&raw mut (*Self::asm(this)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, ConstOrVWord32::from_v(left), ConstOrVWord32::from_v(right));
                *negated = !*negated;
                continue;
            }
            // x & (1 << k) == (1 << k)  =>  x & (1 << k)
            let mut left = V::<WordWithBits<32>>::new();
            let mut right = V::<WordWithBits<32>>::new();
            if (*(*this).matcher).match_equal(
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut left,
                &raw mut right,
            ) {
                let mut x = V::<WordWithBits<32>>::new();
                let mut mask = V::<WordWithBits<32>>::new();
                let mut _1: u32 = 0;
                let mut _2: u32 = 0;
                if OperationMatcher::match_bitwise_and::<WordWithBits<32>, ValueMatchWord32>(
                    (*this).matcher,
                    V::<Any>::from_v_word32_word_with_bits(left),
                    &raw mut x,
                    &raw mut mask,
                    WordRepresentation::word32(),
                ) && (*(*this).matcher)
                    .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(mask), &raw mut _1)
                    && (*(*this).matcher)
                        .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(right), &raw mut _2)
                    && _1 == _2
                    && is_power_of_two_u32(_1)
                {
                    reduced = true;
                    condition = left;
                    continue;
                }
            }
            // (x >> k1) & k2   =>   x & (k2 << k1)
            let mut shift = V::<WordWithBits<32>>::new();
            let mut _2_index = V::<WordWithBits<32>>::new();
            let mut x = V::<WordWithBits<32>>::new();
            let mut _1_int: i32 = 0;
            let mut _1: u32 = 0;
            let mut _2: u32 = 0;
            if OperationMatcher::match_bitwise_and::<WordWithBits<32>, ValueMatchWord32>(
                (*this).matcher,
                V::<Any>::from_v_word32_word_with_bits(condition),
                &raw mut shift,
                &raw mut _2_index,
                WordRepresentation::word32(),
            ) && (*(*this).matcher).match_constant_right_shift::<WordWithBits<32>>(
                V::<Any>::from_v_word32_word_with_bits(shift),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut _1_int,
            ) && (*(*this).matcher)
                .match_integral_word32_constant(V::<Any>::from_v_word32_word_with_bits(_2_index), &raw mut _2)
            {
                _1 = _1_int as u32;
                if _1 <= count_leading_zeros_u32(_2) && (_2 as usize).wrapping_shl(_1) <= u32::MAX as usize {
                    return OptionalWord32::from_v(AssemblerOpInterface::<
                        ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                    >::word32_bitwise_and(
                        &raw mut (*Self::asm(this)).base_reducer_stack
                            as *mut AssemblerOpInterface<
                                ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                            >,
                        ConstOrVWord32::from_v(x),
                        ConstOrVWord32::new(_2.wrapping_shl(_1)),
                    ));
                }
            }
            // Select(x, true, false) => x
            let select = (*(*this).matcher).try_cast::<SelectOp, { OperationT::<SelectOp>::OPCODE as u8 }>(
                VAnyOrNone::from_v_word32_word_with_bits(condition),
            );
            if !select.is_null() {
                let mut left_val = Self::match_bool_constant(this, SelectOp::vtrue(select));
                let mut right_val = Self::match_bool_constant(this, SelectOp::vfalse(select));
                if left_val.to_bool() && right_val.to_bool() {
                    if *optional::<bool>::deref_mut(&raw mut left_val)
                        == *optional::<bool>::deref_mut(&raw mut right_val)
                    {
                        // Select(x, v, v) => v
                        return OptionalWord32::from_v(AssemblerOpInterface::<
                            ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                        >::word32_constant_i32(
                            &raw mut (*Self::asm(this)).base_reducer_stack
                                as *mut AssemblerOpInterface<
                                    ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>,
                                >,
                            *optional::<bool>::deref_mut(&raw mut left_val) as i32,
                        ));
                    }
                    if *optional::<bool>::deref_mut(&raw mut left_val) == false {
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
        if reduced { OptionalWord32::from_v_ref(condition) } else { OptionalWord32::from_nullopt_t(NULLOPT) }
    }
}

impl
    MachineOptimizationReducerReduceSignedDivClosure<
        EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
    >
{
    #[inline]
    pub unsafe fn call_reducer_base_i32(
        this: *const Self,
        right: i32,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        let magic = signed_division_by_constant_i32(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::int_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::word_add(
                &raw mut (*MachineOptimizationReducer::<
                    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                >::asm((*this).this_))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface::<
            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
        >::shift_right_logical(
            &raw mut (*MachineOptimizationReducer::<
                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
            >::asm((*this).this_))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >,
            (*this).left,
            ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)),
            rep,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_arithmetic(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, quotient, ConstOrVWord32::new(magic.shift), rep), sign_bit, rep)
    }

    #[inline]
    pub unsafe fn call_reducer_base_isize(
        this: *const Self,
        right: isize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        let magic = signed_division_by_constant_isize(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::int_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::word_add(
                &raw mut (*MachineOptimizationReducer::<
                    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                >::asm((*this).this_))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                quotient,
                (*this).left,
                rep,
            );
        }
        let sign_bit = AssemblerOpInterface::<
            ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
        >::shift_right_logical(
            &raw mut (*MachineOptimizationReducer::<
                EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
            >::asm((*this).this_))
            .base_reducer_stack
                as *mut AssemblerOpInterface<
                    ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                >,
            (*this).left,
            ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)),
            rep,
        );
        AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_arithmetic(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, quotient, ConstOrVWord32::new(magic.shift), rep), sign_bit, rep)
    }
}

impl MachineOptimizationReducerReduceSignedDivClosure<EmitProjectionReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn call_i32(this: *const Self, right: i32, rep: WordRepresentation) -> V<UntaggedUnionWord32> {
        let magic = signed_division_by_constant_i32(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::int_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient =
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(
                    &raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm(
                        (*this).this_,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    quotient,
                    (*this).left,
                    rep,
                );
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_arithmetic(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, quotient, ConstOrVWord32::new(magic.shift), rep), sign_bit, rep)
    }

    #[inline]
    pub unsafe fn call_isize(this: *const Self, right: isize, rep: WordRepresentation) -> V<UntaggedUnionWord32> {
        let magic = signed_division_by_constant_isize(right);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::int_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, magic.multiplier as usize, rep), rep);
        if magic.multiplier < 0 {
            quotient =
                AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(
                    &raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm(
                        (*this).this_,
                    ))
                    .base_reducer_stack
                        as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>,
                    quotient,
                    (*this).left,
                    rep,
                );
        }
        let sign_bit = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, ConstOrVWord32::new((rep.base.base.bit_width() as u32).wrapping_sub(1)), rep);
        AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_arithmetic(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, quotient, ConstOrVWord32::new(magic.shift), rep), sign_bit, rep)
    }
}

impl
    MachineOptimizationReducerReduceUnsignedDivClosure<
        EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
    >
{
    #[inline]
    pub unsafe fn call_reducer_base_u32(
        this: *const Self,
        right: u32,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        let mag = unsigned_division_by_constant_u32(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::uint_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, mag.multiplier as usize, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_sub(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, (*this).left, quotient, rep), ConstOrVWord32::new(1), rep), quotient, rep), ConstOrVWord32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::shift_right_logical(
                &raw mut (*MachineOptimizationReducer::<
                    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                >::asm((*this).this_))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                quotient,
                ConstOrVWord32::new(mag.shift),
                rep,
            );
        }
        quotient
    }

    #[inline]
    pub unsafe fn call_reducer_base_usize(
        this: *const Self,
        right: usize,
        rep: WordRepresentation,
    ) -> V<UntaggedUnionWord32> {
        let mag = unsigned_division_by_constant_usize(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::uint_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, mag.multiplier, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, AssemblerOpInterface::<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>::word_sub(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>>, (*this).left, quotient, rep), ConstOrVWord32::new(1), rep), quotient, rep), ConstOrVWord32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<
                ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
            >::shift_right_logical(
                &raw mut (*MachineOptimizationReducer::<
                    EmitProjectionReducerBranchEliminationReducerMachineOptimizationReducer,
                >::asm((*this).this_))
                .base_reducer_stack
                    as *mut AssemblerOpInterface<
                        ReducerBase<GraphEmitterBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                quotient,
                ConstOrVWord32::new(mag.shift),
                rep,
            );
        }
        quotient
    }
}

impl MachineOptimizationReducerReduceUnsignedDivClosure<EmitProjectionReducerMachineOptimizationReducer> {
    #[inline]
    pub unsafe fn call_u32(this: *const Self, right: u32, rep: WordRepresentation) -> V<UntaggedUnionWord32> {
        let mag = unsigned_division_by_constant_u32(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::uint_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, mag.multiplier as usize, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, quotient, rep), ConstOrVWord32::new(1), rep), quotient, rep), ConstOrVWord32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, quotient, ConstOrVWord32::new(mag.shift), rep);
        }
        quotient
    }

    #[inline]
    pub unsafe fn call_usize(this: *const Self, right: usize, rep: WordRepresentation) -> V<UntaggedUnionWord32> {
        let mag = unsigned_division_by_constant_usize(right, (*this).shift);
        let mut quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::uint_mul_overflown_bits(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_constant(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, mag.multiplier, rep), rep);
        if mag.add {
            // quotient = (((left - quotient) >> 1) + quotient) >> (mag.shift -
            // 1)
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_add(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::word_sub(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, (*this).left, quotient, rep), ConstOrVWord32::new(1), rep), quotient, rep), ConstOrVWord32::new(mag.shift.wrapping_sub(1)), rep);
        } else {
            quotient = AssemblerOpInterface::<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>::shift_right_logical(&raw mut (*MachineOptimizationReducer::<EmitProjectionReducerMachineOptimizationReducer>::asm((*this).this_)).base_reducer_stack as *mut AssemblerOpInterface<ReducerBase<GraphEmitterMachineOptimizationReducerGraphVisitor>>, quotient, ConstOrVWord32::new(mag.shift), rep);
        }
        quotient
    }
}
