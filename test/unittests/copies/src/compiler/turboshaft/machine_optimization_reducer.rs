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
use crate::lib::optional::{OptionalBitfieldCheck_2, optional};
use crate::lib::tuple::{tuple, tuple_2_2};
use crate::lib::utility::swap_mut;
use crate::src::base::bits::{
    count_trailing_zeros, count_trailing_zeros64, is_power_of_two_usize, rotate_left32, rotate_left64, rotate_right32,
    rotate_right64, signed_add_overflow32, signed_add_overflow64, signed_div32, signed_div64, signed_mod32,
    signed_mod64, signed_mul_high32, signed_mul_high64, signed_mul_overflow32, signed_mul_overflow64,
    signed_sub_overflow32, signed_sub_overflow64, unsigned_div32, unsigned_div64, unsigned_mod32, unsigned_mod64,
    unsigned_mul_high32, unsigned_mul_high64, which_power_of_two,
};
use crate::src::base::flags::Flags;
use crate::src::base::ieee754::{
    acos, acosh, asin, asinh, atan, atan2, atanh, cbrt, cos, cosh, exp, expm1, log, log10, log1p, log2, sin, sinh, tan,
    tanh,
};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::Double;
use crate::src::base::template_meta_programming::list::{List1GraphEmitter, List1ReducerBase};
use crate::src::base::vector::Vector;
use crate::src::common::globals::{BranchHint, SIMD256_SIZE, has_smi_tag};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId, negate_branch_hint};
use crate::src::compiler::globals::MAX_DOUBLE_REPRESENTABLE_INT64;
use crate::src::compiler::heap_refs::{ArrowOperatorHelper, HeapObjectRef, MapRef, ObjectRef, StringRef};
use crate::src::compiler::js_heap_broker::{UnparkedScopeIfNeeded, try_make_ref, try_make_ref_handle_heap_object};
use crate::src::compiler::turboshaft::utils;
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor, ConditionWithHint,
    ControlFlowHelperIfStateBranchEliminationReducer, ControlFlowHelperIfStateMachineOptimizationReducerGraphVisitor,
    EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, EagerFrameState, Float, Float32, Float64, None_, OpIndex, OptionalOpIndex, OptionalV,
    Simd128, Simd256, Tuple, Untagged, V, Word, Word32, Word32Pair, Word64, Word64Pair,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    BitfieldCheck, MachineOptimizationReducer, SIGNALLING_NAN_POSSIBLE,
};
use crate::src::compiler::turboshaft::operation_matcher::{OperationMatcher, OptionMatch, ValueMatch, ValueMatchWord};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOpAssumption, ChangeOpKind, ComparisonOpKind, ConstantOp, ConstantOpKind, FloatBinopOp,
    FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind, LoadOpKind, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    OP_MASK_T_MASK_281470681743615, OpMaskT, Operation, OperationT, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind,
    SelectOpImplementation, ShiftOpKind, Simd256ConstantOp, SupportedOperations, SwitchOpCase, TaggedBitcastOp,
    TaggedBitcastOpKind, Word64AddSub128BinopOp, Word64AddSub128BinopOpKind, WordBinopOp, WordBinopOpKind,
    WordUnaryOpKind,
};
use crate::src::compiler::turboshaft::representations::{
    FloatRepresentation, MemoryRepresentation, MultiSwitch, RegisterRepresentation, RegisterRepresentationEnum,
    WordRepresentation, WordRepresentationEnum, eq, eq_memory_representation,
};
use crate::src::compiler::turboshaft::uniform_reducer_adapter::UniformReducerAdapter;
use crate::src::compiler::turboshaft::utils::{
    AnyOfComparisonOpKind, AnyOfWordBinopOpKind, MultiSwitchIntegral, all_of, any_of, eq_3, eq_4,
    eq_register_representation, multi_2, should_skip_optimization_step,
};
use crate::src::compiler::turboshaft::variable_reducer::VariableReducer;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use crate::src::copies::base::bits::{
    count_leading_zeros_u32, count_leading_zeros_usize, count_population_u32, count_population_usize,
    count_trailing_zeros_isize, count_trailing_zeros_u32, is_power_of_two_isize, reverse_bytes_u32,
    reverse_bytes_usize, unsigned, which_power_of_two_isize,
};
use crate::src::copies::lib::optional::ne_v_bool;
use crate::src::numbers::conversions::{double_to_float32_no_inline, double_to_int32_no_inline};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::map::Map;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float;
use crate::src::utils::utils::{abs_isize, js_max_f32, js_max_f64, js_min_f32, js_min_f64, modulo};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducerMachineOptimizationReducer, AssemblerMachineOptimizationReducer,
};
use rt::offset_of;

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
    >
{
    // TODO(mslekova): Implement ReduceSelect and ReducePhi,
    // by reducing `(f > 0) ? f : -f` to `fabs(f)`.

    #[inline]
    pub unsafe fn reduce_change_2(
        this: *mut Self,
        mut input: V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V<Untagged> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_change_3::<V<Untagged>, RegisterRepresentation, RegisterRepresentation>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                input,
                kind,
                assumption,
                from,
                to,
            ));
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input = V::<Untagged>::from_v::<Word>(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Untagged>(input)),
            ));
        }
        let mut value: usize = 0;
        if from.base.is_word()
            && (*(*this).matcher).match_integral_word_constant_usize(
                V::<Any>::from_v::<Untagged>(input),
                WordRepresentation::with_rep(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi_2::<
                ChangeOpKind,
                RegisterRepresentation,
                RegisterRepresentation,
                MultiSwitch<RegisterRepresentation>,
                { MultiSwitchIntegral::<ChangeOpKind, 16>::MAX_VALUE },
                MultiSwitchIntegral<ChangeOpKind, 16>,
            >(kind, from, to)
            {
                139 => {
                    return V::<Untagged>::from_v::<Word64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            value as i32 as isize,
                        ),
                    );
                }
                138 => {
                    return V::<Untagged>::from_v::<Word64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            value as u32 as usize,
                        ),
                    );
                }
                269 => {
                    return V::<Untagged>::from_v::<Float32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float32_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            boxed_float::Float32::from_bits(value as u32),
                        ),
                    );
                }
                413 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            boxed_float::Float64::from_bits(value),
                        ),
                    );
                }
                390 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            value as i32 as f64,
                        ),
                    );
                }
                406 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            value as isize as f64,
                        ),
                    );
                }
                391 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            value as u32 as f64,
                        ),
                    );
                }
                28 => {
                    return V::<Untagged>::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            value as u32,
                        ),
                    );
                }
                _ => {}
            }
        }
        let mut value = boxed_float::Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v::<Untagged>(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        boxed_float::Float32::get_scalar(&raw const value) as f64,
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        value.get_bits(),
                    ),
                );
            }
        }
        let mut value = boxed_float::Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && (*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v::<Untagged>(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        double_to_float32_no_inline(boxed_float::Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return V::from_v::<Word64>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        bit_cast::<boxed_float::Float64, usize>(&raw const value),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::SignedFloatTruncateOverflowToMin) {
                let truncated: f64 = rt::math::trunc(boxed_float::Float64::get_scalar(&raw const value));
                if eq(to.base, WordRepresentation::word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= MAX_DOUBLE_REPRESENTABLE_INT64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return V::from_v::<Word64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            result,
                        ),
                    );
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            result,
                        ),
                    );
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        double_to_int32_no_inline(boxed_float::Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        (value.get_bits() >> 32) as u32,
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        value.get_bits() as u32,
                    ),
                );
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Untagged>(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        value as f64,
                    ),
                );
            }
        }
        let input_op = (*(*this).matcher).get(V::<AnyOrNone>::from_v::<Untagged>(input));
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(input_op);
        if !change_op.is_null() {
            if eq((*change_op).from.base, to.base)
                && eq((*change_op).to.base, from.base)
                && ChangeOp::is_reversible_by(change_op, kind, SIGNALLING_NAN_POSSIBLE)
            {
                return ChangeOp::input::<Untagged>(change_op);
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_change_3::<V<Untagged>, RegisterRepresentation, RegisterRepresentation>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, input, kind, assumption, from, to))
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_2(
        this: *mut Self,
        hi_word32: V<Word32>,
        lo_word32: V<Word32>,
    ) -> V<Float64> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                hi_word32,
                lo_word32,
            ));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word32>(hi_word32), &raw mut hi)
            && (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word32>(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                bit_cast::<usize, f64>(&(((hi as usize) << 32) | lo as usize)),
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_2(
        this: *mut Self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_tagged_bitcast_2::<V<Any>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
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
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
                V::<AnyOrNone>::from_v::<Any>(input),
            );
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
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
                V::<AnyOrNone>::from_v::<Any>(input),
            );
        if !input_bitcast.is_null()
            && to.base.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!((*input_bitcast).kind, TaggedBitcastOpKind::Smi))
        {
            if eq((*input_bitcast).from.base, to.base) {
                return V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
            if eq((*input_bitcast).from.base, RegisterRepresentation::word32().base) {
                return V::from_v::<Word64>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        ConstOrV::<Word32, u32>::from_op_index(TaggedBitcastOp::input(input_bitcast)),
                    ),
                );
            }
            return V::from_v::<Word32>(
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    ConstOrV::<Word64, usize>::from_op_index(TaggedBitcastOp::input(input_bitcast)),
                ),
            );
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.base.is_word() {
            let cst = (*(*this).matcher)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(input));
            if !cst.is_null() {
                if matches!((*cst).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return V::from_v::<Word64>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                ConstantOp::integral(cst),
                            ),
                        );
                    } else {
                        return V::from_v::<Word32>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                ConstantOp::integral(cst) as u32,
                            ),
                        );
                    }
                }
            }
        }
        let cst = (*(*this).matcher)
            .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::is_integral(cst) && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(ConstantOp::integral(cst) as u32) {
                    return V::from_v::<Smi>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::smi_constant_3(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            TaggedSmi::with_ptr(ConstantOp::integral(cst)),
                        ),
                    );
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!((*cst).kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return V::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            ConstantOp::smi(cst).base.ptr() as u32,
                        ),
                    );
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return V::from_v::<Word64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            ConstantOp::smi(cst).base.ptr(),
                        ),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_tagged_bitcast_2::<V<Any>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, input, from, to, kind))
    }

    #[inline]
    pub unsafe fn reduce_float_unary_2(
        this: *mut Self,
        input: V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_float_unary_2::<V<Float>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                input,
                kind,
                rep,
            ));
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(input), &raw mut f32_k)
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
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(input), &raw mut f64_k)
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
                    return V::from_v::<Float64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            result,
                        ),
                    );
                }
                if !(*this).ensure_deterministic_nan {
                    return V::from_v::<Float64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            f64::NAN,
                        ),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_float_unary_2::<V<Float>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, input, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word_unary_2(
        this: *mut Self,
        mut input: V<Word>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_word_unary_2::<V<Word>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                input,
                kind,
                rep,
            ));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = Self::try_remove_word32_to_word64_conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word>(input), &raw mut w32_k)
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            reverse_bytes_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::CountLeadingZeros => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            count_leading_zeros_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::CountTrailingZeros => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            count_trailing_zeros_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::PopCount => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            count_population_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::SignExtend8 => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            w32_k as i8 as i32,
                        ),
                    );
                }
                WordUnaryOpKind::SignExtend16 => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            w32_k as i16 as i32,
                        ),
                    );
                }
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && (*(*this).matcher).match_integral_word64_constant(V::<Any>::from_v::<Word>(input), &raw mut w64_k)
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                reverse_bytes_usize(w64_k),
                            ),
                        );
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                count_leading_zeros_usize(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                count_trailing_zeros(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::PopCount => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                count_population_usize(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::SignExtend8 => return V::<Word>::from_v::<Word64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            w64_k as i8 as isize,
                        ),
                    ),
                    WordUnaryOpKind::SignExtend16 => return V::<Word>::from_v::<Word64>(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            w64_k as i16 as isize,
                        ),
                    ),
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_word_unary_2::<V<Word>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, input, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_float_binop_2(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_float_binop_2::<V<Float>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                lhs,
                rhs,
                kind,
                rep,
            ));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Float>(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Float>(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop_2(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(rhs), &raw mut _2)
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
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(rhs), &raw mut _2)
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
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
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
            let mut nan = boxed_float::Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v::<Float>(lhs), &raw mut nan)
                && boxed_float::Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v::<Float>(rhs), &raw mut nan)
                    && boxed_float::Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = boxed_float::Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v::<Float>(lhs), &raw mut nan)
                && boxed_float::Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v::<Float>(rhs), &raw mut nan)
                    && boxed_float::Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Float>(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 2.0) {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -1.0)
                {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_negate(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -1.0)
                {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_negate(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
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
                    if (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_mul(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), lhs, V::<Float>::from_op_index(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), recip as f64, rep)), rep);
                        }
                    }
                } else {
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_mul(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), lhs, V::<Float>::from_op_index(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), recip, rep)), rep);
                        }
                    }
                }
            }
            if matches!(kind, FloatBinopOpKind::Mod) {
                // x % 0  =>  NaN
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -0.0)
                {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_mul(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateBranchEliminationReducer);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::control_flow_helper_end_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), &raw mut state);
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), lhs.base, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>::set_variable::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), f64::INFINITY, rep));
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>::set_variable::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_sqrt(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), lhs, V::<Float>::from_op_index(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), 0.0, rep)), rep), rep).base);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::from_op_index(VariableReducer::<
                        BranchEliminationReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                >,
                            >,
                        >,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::<Any>::from_v::<Float>(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::<Any>::from_v::<Float>(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(b), -0.0)
            {
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_round_up(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::float_negate(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_float_binop_2::<V<Float>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, lhs, rhs, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word_binop_2(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_word_binop_3::<V<Word>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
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
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(right))
        {
            return Self::reduce_word_binop_2(this, right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v::<Word>(left),
            rep,
            &raw mut _1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v::<Word>(right),
            rep,
            &raw mut _2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                WordBinopOpKind::Add => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        _1.wrapping_add(_2),
                        rep,
                    );
                }
                WordBinopOpKind::Mul => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        _1.wrapping_mul(_2),
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseAnd => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        _1 & _2,
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseOr => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        _1 | _2,
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseXor => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        _1 ^ _2,
                        rep,
                    );
                }
                WordBinopOpKind::Sub => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        _1.wrapping_sub(_2),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut right_bitfield = BitfieldCheck::detect(
                (*this).matcher,
                AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                right,
            );
            if OptionalBitfieldCheck_2::to_bool(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::detect(
                    (*this).matcher,
                    AssemblerBranchEliminationReducerMachineOptimizationReducer::output_graph(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(
                        this
                    )),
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
                            source = V::<Word>::from_v::<Word32>(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::truncate_word64_to_word32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Word>(source))));
                        }
                        return V::from_v::<Word32>(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), ConstOrV::<Word32, u32>::from_v(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Word>(source)), ConstOrV::<Word32, u32>::new((*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).mask))), ConstOrV::<Word32, u32>::new((*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).masked_value)));
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v::<Word>(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && OperationMatcher::match_word_binop::<ValueMatchWord>(
                    (*this).matcher,
                    V::<Any>::from_v::<Word>(left),
                    ValueMatchWord::new(&raw mut a),
                    ValueMatchWord::new(&raw mut _1),
                    OptionMatch::<WordBinopOpKind>::from_value(kind),
                    OptionMatch::<WordRepresentation>::from_value(rep),
                )
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher).get(V::<AnyOrNone>::from_v::<Word>(left))).saturated_use_count.is(0) {
                    return Self::reduce_word_binop_2(
                        this,
                        a,
                        Self::reduce_word_binop_2(this, _1, _2, kind, rep),
                        kind,
                        rep,
                    );
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return Self::reduce_word_binop_2(
                        this,
                        left,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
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
                        return V::from_v::<Word32>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Word>(left)),
                                ConstOrV::<Word32, u32>::new(0),
                            ),
                        );
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::match_bitwise_xor(
                            (*this).matcher,
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v::<Word>(y), rep, &raw mut k)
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
                    if OperationMatcher::match_bitwise_and::<Word, ValueMatchWord>(
                        (*this).matcher,
                        V::<Any>::from_v::<Word>(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher).match_integral_word_constant_usize(
                        V::<Any>::from_v::<Word>(y),
                        rep,
                        &raw mut _1,
                        std::ptr::null_mut::<isize>(),
                    ) && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            x,
                            right,
                            rep,
                        );
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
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
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                0,
                                rep,
                            ),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            left,
                            ConstOrV::<Word32, u32>::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<Word> = if Self::is_word32_converted_to_word64(
                            this,
                            V::<Any>::from_v::<Word>(left),
                            std::ptr::null_mut::<optional<bool>>(),
                        ) {
                            V::<Word>::from_v::<Word32>(Self::undo_word32_to_word64_conversion(this, left))
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if OperationMatcher::match_word_add::<Word, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v::<Word>(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::word32(),
                        ) && a.base.eq(b.base)
                        {
                            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), 0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if Self::is_bit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::try_match_heap_object(this, V::<Any>::from_v::<Word>(left), 0) {
                            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), 1, rep);
                        } else if Operation::is_op_mask_t::<
                            { OP_MASK_T_MASK_1095216660735 },
                            { OpMaskT::<ConstantOp, 0xff000000ff, 17179869266>::VALUE },
                        >(
                            AssemblerBranchEliminationReducerMachineOptimizationReducer::get(
                                Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this),
                                left.base,
                            ),
                        ) {
                            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), 0, rep);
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
                        if (*(*this).matcher).match_constant_left_shift(
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            rep,
                            &raw mut l,
                        ) && l >= k_2
                        {
                            return left;
                        }
                        if OperationMatcher::match_word_add::<Word, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(y),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), x, right, rep), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                V::<Any>::from_v::<Word>(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(x2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), x, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                V::<Any>::from_v::<Word>(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(y2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if (*(*this).matcher).match_constant_left_shift(
                                V::<Any>::from_v::<Word>(x),
                                &raw mut x1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), x, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if (*(*this).matcher).match_constant_left_shift(
                                V::<Any>::from_v::<Word>(y),
                                &raw mut y1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), x, right, rep), y, rep);
                            }
                        } else if OperationMatcher::match_word_mul(
                            (*this).matcher,
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(y),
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
                WordBinopOpKind::SignedDiv => {
                    return Self::reduce_signed_div::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        List1ReducerBase,
                        (),
                        (),
                        (),
                        (),
                    >(this, left, right_value_signed, rep);
                }
                WordBinopOpKind::UnsignedDiv => {
                    return Self::reduce_unsigned_div::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        List1ReducerBase,
                        (),
                        (),
                        (),
                        (),
                    >(this, left, right_value, rep);
                }
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4::<isize, i32>(
                        right_value_signed,
                        any_of::<tuple<*const i32, *const i32, *const i32>>::new(&0, &1, &-1),
                    ) {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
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
                        let m = AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift_right_logical(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift_right_arithmetic(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), left, ConstOrV::<Word32, u32>::new(bits.wrapping_sub(1)), rep), ConstOrV::<Word32, u32>::new(bits.wrapping_sub(n)), rep);
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                    >(this)),
                                    left,
                                    m,
                                    rep,
                                ),
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                    >(this)),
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
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        left,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::int_div(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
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
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            0,
                            rep,
                        );
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), left, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        left,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            right,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::uint_div(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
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
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if OperationMatcher::match_word_sub::<Word, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v::<Word>(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(zero))
            {
                y = right;
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    y,
                    x,
                    rep,
                );
            }
            // x + (0 - y) => x - y
            if OperationMatcher::match_word_sub::<Word, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v::<Word>(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(zero))
            {
                x = left;
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    x,
                    y,
                    rep,
                );
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(left))
            && eq_3::<WordBinopOpKind>(
                kind,
                AnyOfWordBinopOpKind::new(
                    &WordBinopOpKind::SignedDiv,
                    &WordBinopOpKind::UnsignedDiv,
                    &WordBinopOpKind::UnsignedMod,
                    &WordBinopOpKind::SignedMod,
                ),
            )
        {
            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                0,
                rep,
            );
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
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        0,
                        rep,
                    );
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero =
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            0,
                            rep,
                        );
                    let result = AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::equal(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                V::<Any>::from_v::<Word>(left),
                                V::<Any>::from_v::<Word>(zero),
                                rep.base,
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(0),
                    );
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::zero_extend_word32_to_rep(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let mut ror = Self::try_reduce_to_ror::<
            AssemblerBranchEliminationReducerMachineOptimizationReducer,
            List1ReducerBase,
            (),
            (),
            (),
            (),
        >(this, left, right, kind, rep);
        if ror.to_bool() {
            return *optional::<V<Word>>::deref_mut(&raw mut ror);
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_word_binop_3::<V<Word>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_2(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_overflow_checked_binop_2::<V<Word>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                left,
                right,
                kind,
                rep,
            ));
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(right))
        {
            return Self::reduce_overflow_checked_binop_2(this, right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut _2)
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, &raw mut res),
                };
                return V::from_v::<Word32Pair>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::make_tuple_indices::<Word32>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            res,
                        ),
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            overflow as i32,
                        ),
                    ),
                );
            }
        } else {
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v::<Word>(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v::<Word>(right), &raw mut _2)
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, &raw mut res),
                };
                return V::from_v::<Tuple<Word64, Word32>>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::make_tuple_indices::<Word64>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            res,
                        ),
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            overflow as i32,
                        ),
                    ),
                );
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if utils::eq::<OverflowCheckedBinopOpKind>(
            kind,
            any_of::<tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>>::new(
                &OverflowCheckedBinopOpKind::SignedAdd,
                &OverflowCheckedBinopOpKind::SignedSub,
            ),
        ) && (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(right))
        {
            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::make_tuple_indices::<Word>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                left,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    0,
                ),
            );
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v::<Word>(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::make_tuple_indices::<
                        Word,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            0,
                            rep,
                        ),
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            false as i32,
                        ),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::make_tuple_indices::<
                        Word,
                    >(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        left,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            false as i32,
                        ),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::int_sub_check_overflow_word(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), 0, rep), left, rep);
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::int_add_check_overflow_word(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), left, left, rep);
                }
            }
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedAdd) && left.base.eq(right.base) {
            let mut amount: u16 = 0;
            // untag_smi(x) + untag_smi(x)  =>  (x, false)
            // (where untag_smi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V::<Word32>::new();
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word32>(
                V::<Any>::from_v::<Word>(left),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V::from_v::<Word32Pair>(
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::make_tuple_indices::<Word32>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        x,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            0,
                        ),
                    ),
                );
            }
            // t1 = untag_smi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where untag_smi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind = WordBinopOpKind::Add;
            let mut t1 = V::<Word32>::new();
            let mut tk = V::<Word32>::new();
            if OperationMatcher::match_word_binop::<ValueMatch<Word32, u32>>(
                (*this).matcher,
                V::<Any>::from_v::<Word>(left),
                ValueMatch::<Word32, u32>::new(&raw mut t1),
                ValueMatch::<Word32, u32>::new(&raw mut tk),
                OptionMatch::<WordBinopOpKind>::from_ptr(&raw mut bitwise_op_kind),
                OptionMatch::<WordRepresentation>::from_value(WordRepresentation::word32()),
            ) {
                let mut x = V::<Word32>::new();
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word32>(
                    V::<Any>::from_v::<Word32>(t1),
                    &raw mut x,
                    WordRepresentation::word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word32>(tk), &raw mut k)
                    {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::make_tuple_indices::<Word>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_binop(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), V::<Word>::from_v::<Word32>(x), V::<Word>::from_v::<Word32>(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), k << 1)), bitwise_op_kind, WordRepresentation::word32()), AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), 0));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_overflow_checked_binop_2::<V<Word>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_2(
        this: *mut Self,
        al: V<Word64>,
        ah: V<Word64>,
        bl: V<Word64>,
        bh: V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> V<Word64Pair> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_word64_add_sub128_binop_2::<V<Word64>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                al,
                ah,
                bl,
                bh,
                kind,
            ));
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, al, ah, bh);
            if !nested.is_null() {
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_add3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                    bl,
                );
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_add3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    al,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                );
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_word64_add_sub128_binop_2::<V<Word64>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, al, ah, bl, bh, kind))
    }

    #[inline]
    pub unsafe fn reduce_comparison_2(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_comparison_3::<V<Any>, RegisterRepresentation>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                left,
                right,
                kind,
                rep,
            ));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return Self::reduce_compare_equal_2(this, left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v::<Word>(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<Word>::cast::<Any>(left),
            ));
            right = V::<Any>::from_v::<Word>(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<Word>::cast::<Any>(right),
            ));
        }
        if left.base.eq(right.base)
            && !utils::eq::<RegisterRepresentation>(
                rep,
                any_of::<tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>>::new(
                    &RegisterRepresentation::float32(),
                    &RegisterRepresentation::float64(),
                ),
            )
            && eq_3::<ComparisonOpKind>(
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
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        1,
                    );
                }
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        0,
                    );
                }
            }
        }
        // constant folding
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(right))
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq::<ComparisonOpKind>(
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
                                ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                                ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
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
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                                ComparisonOpKind::UnsignedLessThanOrEqual => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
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
                            ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                            ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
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
                            ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                            ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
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
            return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::comparison(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                Self::undo_float32_to_float64_conversion_2(this, V::<Float64>::cast::<Any>(left)).base,
                Self::undo_float32_to_float64_conversion_2(this, V::<Float64>::cast::<Any>(right)).base,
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
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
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
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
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
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        left,
                        V::<Any>::from_v::<Word>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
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
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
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
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        0,
                    );
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                right,
                &raw mut y,
                rep_w,
                &raw mut _2,
            ) && _1 == _2
            {
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::comparison(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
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
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(V::<AnyOrNone>::from_v::<Any>(left))).saturated_use_count.is(0) {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        x.base,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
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
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                right,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(left, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(V::<AnyOrNone>::from_v::<Any>(right))).saturated_use_count.is(0) {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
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
                    if ne_v_bool(&raw const left_sign_extended, &true)
                        && ne_v_bool(&raw const right_sign_extended, &true)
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
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(left)),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(right)),
                            )
                            .base,
                            set_signed(kind, false),
                            WordRepresentation::word32().base,
                        );
                    } else if ne_v_bool(&raw const left_sign_extended, &false)
                        && ne_v_bool(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(left)),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(right)),
                            )
                            .base,
                            kind,
                            WordRepresentation::word32().base,
                        );
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_comparison_3::<V<Any>, RegisterRepresentation>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_shift_2(
        this: *mut Self,
        mut left: V<Word>,
        right: V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_shift_3::<V<Word>, V<Word32>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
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
            V::<Any>::from_v::<Word>(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word32>(right), &raw mut amount) {
                amount = amount & (rep.base.base.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::unreachable_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                    >(this)),
                                );
                                return V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => return V::<Word>::from_v::<Word32>(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (c_signed as i32).wrapping_shr(amount))),
                            WordRepresentationEnum::Word64 => return V::<Word>::from_v::<Word64>(AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant_isize_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), c_signed.wrapping_shr(amount))),
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => return V::<Word>::from_v::<Word32>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                (c_unsigned as u32).wrapping_shr(amount),
                            ),
                        ),
                        WordRepresentationEnum::Word64 => {
                            return V::<Word>::from_v::<Word64>(
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                    >(this)),
                                    c_unsigned.wrapping_shr(amount),
                                ),
                            );
                        }
                    },
                    ShiftOpKind::ShiftLeft => {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            c_unsigned.wrapping_shl(amount),
                            rep,
                        );
                    }
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => return V::<Word>::from_v::<Word32>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                rotate_right32(c_unsigned as u32, amount),
                            ),
                        ),
                        WordRepresentationEnum::Word64 => {
                            return V::<Word>::from_v::<Word64>(
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                    >(this)),
                                    rotate_right64(c_unsigned, amount as usize),
                                ),
                            );
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => return V::<Word>::from_v::<Word32>(
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
                                rotate_left32(c_unsigned as u32, amount),
                            ),
                        ),
                        WordRepresentationEnum::Word64 => {
                            return V::<Word>::from_v::<Word64>(
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word64_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                    >(this)),
                                    rotate_left64(c_unsigned, amount as usize),
                                ),
                            );
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word32>(right), &raw mut amount)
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
                let mut x = V::<Word>::new();
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v::<Word>(left),
                    &raw mut x,
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift_right_arithmetic_shift_out_zeros(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), x, ConstOrV::<Word32, u32>::new(k.wrapping_sub(l) as u32), rep);
                    } else if k < l {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            x,
                            ConstOrV::<Word32, u32>::new(l.wrapping_sub(k) as u32),
                            rep,
                        );
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher).match_constant_right_shift::<Word>(
                    V::<Any>::from_v::<Word>(left),
                    &raw mut x,
                    rep,
                    &raw mut k,
                ) && k == amount
                {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        x,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            rep.max_unsigned_value().wrapping_shl(k as u32),
                            rep,
                        ),
                        rep,
                    );
                }
            }
            if utils::eq::<ShiftOpKind>(
                kind,
                any_of::<tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v::<Word>(left),
                    &raw mut x,
                    ShiftOpKind::ShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.base.base.bit_width() as i32 - 1 && Self::is_bit(this, x) {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word_constant(
                                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                                >(this)),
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
                any_of::<tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    &ShiftOpKind::ShiftRightLogical,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher).match_constant_shift(
                    V::<Any>::from_v::<Word>(left),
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
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            x,
                            ConstOrV::<Word32, u32>::new(inner_amount.wrapping_add(amount) as u32),
                            combined_kind,
                            rep,
                        );
                    }
                    if matches!(inner_kind, ShiftOpKind::ShiftRightLogical)
                        && matches!(kind, ShiftOpKind::ShiftRightLogical)
                    {
                        return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                            >(this)),
                            x,
                            ConstOrV::<Word32, u32>::new(inner_amount.wrapping_add(amount) as u32),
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
            let mut amount = V::<Word32>::new();
            let mut mask: usize = 0;
            if OperationMatcher::match_bitwise_and_with_constant::<32, u32>(
                (*this).matcher,
                V::<Any>::from_v::<Word32>(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::shift(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    left,
                    ConstOrV::<Word32, u32>::from_v(amount),
                    kind,
                    rep,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_shift_3::<V<Word>, V<Word32>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_branch_3(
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
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), if *optional::<bool>::deref_mut(&raw mut decision) { if_true } else { if_false });
                return V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let mut new_condition = optional::<OpIndex>::from_optional(&mut Self::reduce_branch_condition::<
                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(
                this,
                V::<Word32>::from_op_index(condition),
                &raw mut negated,
            ));
            if new_condition.to_bool() {
                if negated {
                    swap_mut::<*mut Block>(&raw mut if_true, &raw mut if_false);
                    hint = negate_branch_hint(hint);
                }
                return BranchEliminationReducer::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >::reduce_branch(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    V::<Word32>::from_op_index(*optional::<OpIndex>::value_mut(&raw mut new_condition)),
                    if_true,
                    if_false,
                    hint,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_branch_2::<OpIndex>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, condition, if_true, if_false, hint))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_2(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                condition,
                frame_state,
                negated,
                parameters,
            ));
        }
        let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(condition));
        if decision.to_bool() {
            if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::deoptimize_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    frame_state,
                    parameters,
                );
            }
            // `deoptimize_if` doesn't produce a value.
            return V::invalid();
        }
        let mut new_condition = Self::reduce_branch_condition::<
            AssemblerBranchEliminationReducerMachineOptimizationReducer,
            List1ReducerBase,
        >(this, condition, &raw mut negated);
        if new_condition.to_bool() {
            BranchEliminationReducer::<
                MachineOptimizationReducer<
                    EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                >,
            >::reduce_deoptimize_if(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                >(this)),
                *optional::<V<Word32>>::value_mut(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V::<None_>::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if_3(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(condition));
            if decision.to_bool() {
                if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::wasm_trap_eager_frame_state_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), frame_state, trap_id);
                }
                // `trap_if` doesn't produce a value.
                return V::invalid();
            }
            let mut new_condition = Self::reduce_branch_condition::<
                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return BranchEliminationReducer::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >::reduce_trap_if(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    >(this)),
                    *optional::<V<Word32>>::value_mut(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_trap_if_2::<V<Word32>, OptionalV<EagerFrameState>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, condition, frame_state, negated, trap_id))
    }

    #[inline]
    pub unsafe fn reduce_select_3(
        this: *mut Self,
        cond: V<Word32>,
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
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(cond));
            if decision.to_bool() {
                return *if *optional::<bool>::deref_mut(&raw mut decision) { &raw mut vtrue } else { &raw mut vfalse };
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_select_3::<V<Word32>, V<Any>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, cond, vtrue, vfalse, rep, hint, implem))
    }

    #[inline]
    pub unsafe fn reduce_static_assert_2(this: *mut Self, condition: V<Word32>, source: *const i8) -> V<None_> {
        'no_change: {
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(condition));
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
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_static_assert_2::<V<Word32>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, condition, source))
    }

    #[inline]
    pub unsafe fn reduce_switch_3(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word32>(input), &raw mut value)
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), (*if_value).destination);
                        return V::new();
                    }
                }
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::goto_machine_optimization_reducer(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), default_case);
                return V::new();
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_switch_word32_2(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, input, cases, default_case, default_hint))
    }

    #[inline]
    pub unsafe fn reduce_store_2(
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
                value = Self::try_remove_word32_to_word64_conversion(this, V::<Word>::from_op_index(value)).base;
            }
            index = OptionalOpIndex::from_op_index(Self::reduce_memory_index::<
                AssemblerBranchEliminationReducerMachineOptimizationReducer,
                List1ReducerBase,
            >(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = Self::reduce_with_truncation::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        List1ReducerBase,
                    >(
                        this, V::<Word>::from_op_index(value), u8::MAX as usize, WordRepresentation::word32()
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::reduce_with_truncation::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        List1ReducerBase,
                    >(
                        this, V::<Word>::from_op_index(value), u16::MAX as usize, WordRepresentation::word32()
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::reduce_with_truncation::<
                        AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        List1ReducerBase,
                    >(
                        this, V::<Word>::from_op_index(value), u32::MAX as usize, WordRepresentation::word32()
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627840>::VALUE }>(V::<AnyOrNone>::from_op_index(base_idx)) {
                let base = (*(*this).matcher).cast::<WordBinopOp>(V::<AnyOrNone>::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::store_optional_op_index_atomic_memory_order_write_barrier_kind_3(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::invalid();
            }
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_store_4(
                this as *mut UniformReducerAdapter<
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                >,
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
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_store_4(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag))
    }

    #[inline]
    pub unsafe fn reduce_load_2(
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
                index = OptionalOpIndex::from_op_index(Self::reduce_memory_index::<
                    AssemblerBranchEliminationReducerMachineOptimizationReducer,
                    List1ReducerBase,
                >(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base_bit() && !index.base.valid() {
                    let mut left = V::<Word64>::new();
                    let mut right = V::<Word64>::new();
                    if OperationMatcher::match_word_add::<Word64, ValueMatch<Word64, usize>>(
                        (*this).matcher,
                        V::<Any>::from_op_index(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::word_ptr(),
                    ) && Self::try_adjust_offset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher).get(V::<AnyOrNone>::from_v::<Word64>(right)),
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
                    .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_op_index(base_idx));
                if !base.is_null()
                    && utils::eq::<ConstantOpKind>(
                        (*base).kind,
                        any_of::<tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>>::new(
                            &ConstantOpKind::HeapObject,
                            &ConstantOpKind::CompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map)
                        && utils::eq::<MemoryRepresentation>(
                            loaded_rep,
                            any_of::<tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>>::new(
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
                                Flags::<u32, u32, u32>::new(),
                            );
                            if Self::map_load_can_be_constant_folded(this, map) {
                                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::heap_constant_handle::<Map>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), MapRef::object(ArrowOperatorHelper::<MapRef>::arrow(&mut map.arrow()))).base;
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
                                Flags::<u32, u32, u32>::new(),
                            );
                            if ref_.has_value()
                                && ObjectRef::is_string(
                                    ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut ref_.arrow()) as *const ObjectRef
                                )
                            {
                                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::word32_constant_2(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), StringRef::length(&ObjectRef::as_string(ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut ref_.arrow()) as *const ObjectRef))).base;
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
            if !index.base.valid() && (*(*this).matcher).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627840>::VALUE }>(V::<AnyOrNone>::from_op_index(base_idx)) {
                let base = (*(*this).matcher).cast::<WordBinopOp>(V::<AnyOrNone>::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::load_optional_op_index_register_representation_i32_3::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this)), base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_load_4(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
        }
        UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_load_4(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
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
    pub unsafe fn reduce_simd256_extract128_lane_2(this: *mut Self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = Operation::try_cast::<
                Simd256ConstantOp,
                { OperationT::<Simd256ConstantOp>::OPCODE as u8 },
            >(AssemblerBranchEliminationReducerMachineOptimizationReducer::get(
                Self::asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(this),
                input.base,
            ));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::simd128_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        array::<u8, 32>::data(&raw const (*constant_input).value),
                    );
                }
                1 => {
                    return AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer::simd128_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                            AssemblerBranchEliminationReducerMachineOptimizationReducer,
                        >(this)),
                        array::<u8, 32>::index(&raw const (*constant_input).value, (SIMD256_SIZE / 2) as usize),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_simd256_extract128_lane_3::<V<Simd256>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>, input, lane))
    }
}

impl MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn reduce_change_2(
        this: *mut Self,
        mut input: V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V<Untagged> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_change_3::<
                    V<Untagged>,
                    RegisterRepresentation,
                    RegisterRepresentation,
                >(
                    this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                    input,
                    kind,
                    assumption,
                    from,
                    to,
                ),
            );
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input = V::<Untagged>::from_v::<Word>(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Untagged>(input)),
            ));
        }
        let mut value: usize = 0;
        if from.base.is_word()
            && (*(*this).matcher).match_integral_word_constant_usize(
                V::<Any>::from_v::<Untagged>(input),
                WordRepresentation::with_rep(from),
                &raw mut value,
                std::ptr::null_mut::<isize>(),
            )
        {
            match multi_2::<
                ChangeOpKind,
                RegisterRepresentation,
                RegisterRepresentation,
                MultiSwitch<RegisterRepresentation>,
                { MultiSwitchIntegral::<ChangeOpKind, 16>::MAX_VALUE },
                MultiSwitchIntegral<ChangeOpKind, 16>,
            >(kind, from, to)
            {
                139 => {
                    return V::<Untagged>::from_v::<Word64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            value as i32 as isize,
                        ),
                    );
                }
                138 => {
                    return V::<Untagged>::from_v::<Word64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            value as u32 as usize,
                        ),
                    );
                }
                269 => {
                    return V::<Untagged>::from_v::<Float32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float32_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            boxed_float::Float32::from_bits(value as u32),
                        ),
                    );
                }
                413 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            boxed_float::Float64::from_bits(value),
                        ),
                    );
                }
                390 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            value as i32 as f64,
                        ),
                    );
                }
                406 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            value as isize as f64,
                        ),
                    );
                }
                391 => {
                    return V::<Untagged>::from_v::<Float64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            value as u32 as f64,
                        ),
                    );
                }
                28 => {
                    return V::<Untagged>::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            value as u32,
                        ),
                    );
                }
                _ => {}
            }
        }
        let mut value = boxed_float::Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v::<Untagged>(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        boxed_float::Float32::get_scalar(&raw const value) as f64,
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        value.get_bits(),
                    ),
                );
            }
        }
        let mut value = boxed_float::Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && (*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v::<Untagged>(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        double_to_float32_no_inline(boxed_float::Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return V::from_v::<Word64>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        bit_cast::<boxed_float::Float64, usize>(&raw const value),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::SignedFloatTruncateOverflowToMin) {
                let truncated: f64 = rt::math::trunc(boxed_float::Float64::get_scalar(&raw const value));
                if eq(to.base, WordRepresentation::word64().base.base) {
                    let mut result: isize = isize::MIN;
                    if truncated >= isize::MIN as f64 && truncated <= MAX_DOUBLE_REPRESENTABLE_INT64 {
                        result = rt::f64_to_isize(truncated);
                    }
                    return V::from_v::<Word64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            result,
                        ),
                    );
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            result,
                        ),
                    );
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        double_to_int32_no_inline(boxed_float::Float64::get_scalar(&raw const value)),
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        (value.get_bits() >> 32) as u32,
                    ),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                return V::from_v::<Word32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        value.get_bits() as u32,
                    ),
                );
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Untagged>(input), &raw mut value)
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        value as f64,
                    ),
                );
            }
        }
        let input_op = (*(*this).matcher).get(V::<AnyOrNone>::from_v::<Untagged>(input));
        let change_op = Operation::try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>(input_op);
        if !change_op.is_null() {
            if eq((*change_op).from.base, to.base)
                && eq((*change_op).to.base, from.base)
                && ChangeOp::is_reversible_by(change_op, kind, SIGNALLING_NAN_POSSIBLE)
            {
                return ChangeOp::input::<Untagged>(change_op);
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_change_3::<
                V<Untagged>,
                RegisterRepresentation,
                RegisterRepresentation,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                input,
                kind,
                assumption,
                from,
                to,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_2(
        this: *mut Self,
        hi_word32: V<Word32>,
        lo_word32: V<Word32>,
    ) -> V<Float64> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, hi_word32, lo_word32));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word32>(hi_word32), &raw mut hi)
            && (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word32>(lo_word32), &raw mut lo)
        {
            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                bit_cast::<usize, f64>(&(((hi as usize) << 32) | lo as usize)),
            );
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_2(
        this: *mut Self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_tagged_bitcast_2::<V<Any>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, input, from, to, kind));
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = (*(*this).matcher)
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
                V::<AnyOrNone>::from_v::<Any>(input),
            );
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
            .try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
                V::<AnyOrNone>::from_v::<Any>(input),
            );
        if !input_bitcast.is_null()
            && to.base.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!((*input_bitcast).kind, TaggedBitcastOpKind::Smi))
        {
            if eq((*input_bitcast).from.base, to.base) {
                return V::from_op_index(TaggedBitcastOp::input(input_bitcast));
            }
            if eq((*input_bitcast).from.base, RegisterRepresentation::word32().base) {
                return V::from_v::<Word64>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::change_uint32_to_uint64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        ConstOrV::<Word32, u32>::from_op_index(TaggedBitcastOp::input(input_bitcast)),
                    ),
                );
            }
            return V::from_v::<Word32>(
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::truncate_word64_to_word32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    ConstOrV::<Word64, usize>::from_op_index(TaggedBitcastOp::input(input_bitcast)),
                ),
            );
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.base.is_word() {
            let cst = (*(*this).matcher)
                .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(input));
            if !cst.is_null() {
                if matches!((*cst).kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return V::from_v::<Word64>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                ConstantOp::integral(cst),
                            ),
                        );
                    } else {
                        return V::from_v::<Word32>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                ConstantOp::integral(cst) as u32,
                            ),
                        );
                    }
                }
            }
        }
        let cst = (*(*this).matcher)
            .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if ConstantOp::is_integral(cst) && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(ConstantOp::integral(cst) as u32) {
                    return V::from_v::<Smi>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::smi_constant_3(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            TaggedSmi::with_ptr(ConstantOp::integral(cst)),
                        ),
                    );
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!((*cst).kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return V::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            ConstantOp::smi(cst).base.ptr() as u32,
                        ),
                    );
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return V::from_v::<Word64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            ConstantOp::smi(cst).base.ptr(),
                        ),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_tagged_bitcast_2::<V<Any>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, input, from, to, kind))
    }

    #[inline]
    pub unsafe fn reduce_float_unary_2(
        this: *mut Self,
        input: V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_unary_2::<V<Float>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, input, kind, rep));
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(input), &raw mut f32_k)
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
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        f32::NAN,
                    ),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(input), &raw mut f64_k)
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
                    return V::from_v::<Float64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            result,
                        ),
                    );
                }
                if !(*this).ensure_deterministic_nan {
                    return V::from_v::<Float64>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            f64::NAN,
                        ),
                    );
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_unary_2::<
                V<Float>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                input,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_unary_2(
        this: *mut Self,
        mut input: V<Word>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_unary_2::<V<Word>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, input, kind, rep));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = Self::try_remove_word32_to_word64_conversion(this, input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word>(input), &raw mut w32_k)
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            reverse_bytes_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::CountLeadingZeros => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            count_leading_zeros_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::CountTrailingZeros => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            count_trailing_zeros_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::PopCount => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            count_population_u32(w32_k),
                        ),
                    );
                }
                WordUnaryOpKind::SignExtend8 => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            w32_k as i8 as i32,
                        ),
                    );
                }
                WordUnaryOpKind::SignExtend16 => {
                    return V::<Word>::from_v::<Word32>(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            w32_k as i16 as i32,
                        ),
                    );
                }
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && (*(*this).matcher).match_integral_word64_constant(V::<Any>::from_v::<Word>(input), &raw mut w64_k)
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                reverse_bytes_usize(w64_k),
                            ),
                        );
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                count_leading_zeros_usize(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                count_trailing_zeros(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::PopCount => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                count_population_usize(w64_k) as usize,
                            ),
                        );
                    }
                    WordUnaryOpKind::SignExtend8 => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant_isize_2(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                w64_k as i8 as isize,
                            ),
                        );
                    }
                    WordUnaryOpKind::SignExtend16 => {
                        return V::<Word>::from_v::<Word64>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant_isize_2(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                w64_k as i16 as isize,
                            ),
                        );
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_unary_2::<
                V<Word>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                input,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_float_binop_2(
        this: *mut Self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_binop_2::<V<Float>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, lhs, rhs, kind, rep));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Float>(lhs))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Float>(rhs))
            && !(*this).ensure_deterministic_nan
        {
            return Self::reduce_float_binop_2(this, rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(lhs), &raw mut _1)
            && (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(rhs), &raw mut _2)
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
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        f32::NAN,
                    ),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(lhs), &raw mut _1)
            && (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(rhs), &raw mut _2)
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
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        result,
                    ),
                );
            }
            if !(*this).ensure_deterministic_nan {
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
            let mut nan = boxed_float::Float32::new();
            if ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v::<Float>(lhs), &raw mut nan)
                && boxed_float::Float32::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float32_constant_float32(V::<Any>::from_v::<Float>(rhs), &raw mut nan)
                    && boxed_float::Float32::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v::<Float32>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float32_constant_f32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        f32::NAN,
                    ),
                );
            }
            // Same for float64.
            let mut nan = boxed_float::Float64::new();
            if ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v::<Float>(lhs), &raw mut nan)
                && boxed_float::Float64::is_nan(&raw const nan)
                && !matches!(kind, FloatBinopOpKind::Power))
                || ((*(*this).matcher).match_float64_constant_float64(V::<Any>::from_v::<Float>(rhs), &raw mut nan)
                    && boxed_float::Float64::is_nan(&raw const nan))
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v::<Float64>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float64_constant_f64(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        f64::NAN,
                    ),
                );
            }
        }
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Float>(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 2.0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_add(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -1.0)
                {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_negate(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        lhs,
                        rep,
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -1.0)
                {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_negate(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
                    if (*(*this).matcher).match_float32_constant(V::<Any>::from_v::<Float>(rhs), &raw mut k)
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_mul(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                lhs,
                                V::<Float>::from_op_index(
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_constant(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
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
                    let mut k = 0.0f64;
                    if (*(*this).matcher).match_float64_constant(V::<Any>::from_v::<Float>(rhs), &raw mut k)
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_mul(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                lhs,
                                V::<Float>::from_op_index(
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_constant(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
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
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.0) {
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            f64::NAN,
                            rep,
                        ),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -0.0)
                {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.0)
                    || (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            1.0,
                            rep,
                        ),
                    );
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_mul(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        lhs,
                        lhs,
                        rep,
                    );
                }
                if (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = VariableReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                        >,
                    >::new_loop_invariant_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        rep.base.base,
                    );
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineOptimizationReducerGraphVisitor);
                        let mut iteration: i32 = 0;
                        let mut bound = false as i32;
                        while iteration < 3 {
                            if iteration == 2 {
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::control_flow_helper_end_if(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    &raw mut state,
                                );
                            } else if iteration == 0
                                && {
                                    bound = AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::control_flow_helper_bind_if(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), ConditionWithHint::new_op_index(AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_less_than_or_equal(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), lhs.base, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), -f64::INFINITY, rep), rep.base), BranchHint::False), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                                        >,
                                    >,
                                >::set_variable::<AssemblerMachineOptimizationReducer>(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    result,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_constant(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        f64::INFINITY,
                                        rep,
                                    ),
                                );
                            } else if iteration == 1
                                && {
                                    bound = AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::control_flow_helper_bind_else(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), &raw mut state) as i32;
                                    bound
                                } != 0
                            {
                                VariableReducer::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>>::set_variable::<AssemblerMachineOptimizationReducer>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), result, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_sqrt(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_add(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), lhs, V::<Float>::from_op_index(AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_constant(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), 0.0, rep)), rep), rep).base);
                            }
                            if bound != 0 {
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::control_flow_helper_finish_if_block(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), &raw mut state);
                            }
                            bound = false as i32;
                            iteration += 1;
                        }
                    }
                    return V::from_op_index(VariableReducer::<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                        >,
                    >::get_variable(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        result,
                    ));
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && (*(*this).matcher).match_float_round_down(V::<Any>::from_v::<Float>(rhs), &raw mut a, rep)
                && (*(*this).matcher).match_float_sub(V::<Any>::from_v::<Float>(a), &raw mut b, &raw mut c, rep)
                && (*(*this).matcher).match_float_f64(V::<Any>::from_v::<Float>(b), -0.0)
            {
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_round_up(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    c,
                    rep,
                );
            }
            // -0.0 - rhs  =>  -rhs
            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::float_negate(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                rhs,
                rep,
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_binop_2::<
                V<Float>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                lhs,
                rhs,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_binop_2(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: WordBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_binop_3::<V<Word>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, left, right, kind, rep));
        }
        let is_64 = eq(rep.base.base, WordRepresentation::word64().base.base);
        if !is_64 {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // Place constant on the right for commutative operators.
        if WordBinopOp::is_commutative_with_kind(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(right))
        {
            return Self::reduce_word_binop_2(this, right, left, kind, rep);
        }
        // constant folding
        let mut _1: usize = 0;
        let mut _2: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v::<Word>(left),
            rep,
            &raw mut _1,
            std::ptr::null_mut::<isize>(),
        ) && (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v::<Word>(right),
            rep,
            &raw mut _2,
            std::ptr::null_mut::<isize>(),
        ) {
            match kind {
                WordBinopOpKind::Add => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        _1.wrapping_add(_2),
                        rep,
                    );
                }
                WordBinopOpKind::Mul => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        _1.wrapping_mul(_2),
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseAnd => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        _1 & _2,
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseOr => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        _1 | _2,
                        rep,
                    );
                }
                WordBinopOpKind::BitwiseXor => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        _1 ^ _2,
                        rep,
                    );
                }
                WordBinopOpKind::Sub => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        _1.wrapping_sub(_2),
                        rep,
                    );
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        if is_64 {
                            signed_mul_high64(_1 as isize, _2 as isize)
                        } else {
                            signed_mul_high32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMulOverflownBits => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        if is_64 {
                            unsigned_mul_high64(_1, _2)
                        } else {
                            unsigned_mul_high32(_1 as u32, _2 as u32) as usize
                        },
                        rep,
                    );
                }
                WordBinopOpKind::SignedDiv => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        if is_64 {
                            signed_div64(_1 as isize, _2 as isize)
                        } else {
                            signed_div32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        if is_64 {
                            signed_mod64(_1 as isize, _2 as isize)
                        } else {
                            signed_mod32(_1 as i32, _2 as i32) as isize
                        } as usize,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedMod => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        if is_64 { unsigned_mod64(_1, _2) } else { unsigned_mod32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
            }
        }
        if matches!(kind, WordBinopOpKind::BitwiseAnd) && eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut right_bitfield = BitfieldCheck::detect(
                (*this).matcher,
                AssemblerMachineOptimizationReducer::output_graph(Self::asm::<AssemblerMachineOptimizationReducer>(
                    this,
                )),
                right,
            );
            if OptionalBitfieldCheck_2::to_bool(&raw const right_bitfield) {
                let mut left_bitfield = BitfieldCheck::detect(
                    (*this).matcher,
                    AssemblerMachineOptimizationReducer::output_graph(
                        Self::asm::<AssemblerMachineOptimizationReducer>(this),
                    ),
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
                            source = V::<Word>::from_v::<Word32>(
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::truncate_word64_to_word32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    ConstOrV::<Word64, usize>::from_v(V::<Word64>::cast::<Word>(source)),
                                ),
                            );
                        }
                        return V::from_v::<Word32>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                ConstOrV::<Word32, u32>::from_v(
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Word>(source)),
                                        ConstOrV::<Word32, u32>::new(
                                            (*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).mask,
                                        ),
                                    ),
                                ),
                                ConstOrV::<Word32, u32>::new(
                                    (*OptionalBitfieldCheck_2::arrow_mut(&raw mut combined_bitfield)).masked_value,
                                ),
                            ),
                        );
                    }
                }
            }
        }
        let mut right_value: usize = 0;
        if (*(*this).matcher).match_integral_word_constant_usize(
            V::<Any>::from_v::<Word>(right),
            rep,
            &raw mut right_value,
            std::ptr::null_mut::<isize>(),
        ) {
            // TODO(jkummerow): computing {right_value_signed} could probably be
            // handled by the 4th argument to {match_integral_word_constant}.
            let mut right_value_signed: isize = if is_64 { right_value as isize } else { right_value as i32 as isize };
            // (a <op> k1) <op> k2  =>  a <op> (k1 <op> k2)
            let mut a = V::<Word>::new();
            let mut _1 = V::<Word>::new();
            if WordBinopOp::is_associative(kind)
                && OperationMatcher::match_word_binop::<ValueMatchWord>(
                    (*this).matcher,
                    V::<Any>::from_v::<Word>(left),
                    ValueMatchWord::new(&raw mut a),
                    ValueMatchWord::new(&raw mut _1),
                    OptionMatch::<WordBinopOpKind>::from_value(kind),
                    OptionMatch::<WordRepresentation>::from_value(rep),
                )
                && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(_1))
            {
                let mut _2 = right;
                // This optimization allows to do constant folding of `k1` and `k2`.
                // However, if (a <op> k1) has to be calculated anyways, then constant
                // folding does not save any calculations during runtime, and it may
                // increase register pressure because it extends the lifetime of `a`.
                // Therefore we do the optimization only when `left = (a <op k1)` has no
                // other uses.
                if (*(*(*this).matcher).get(V::<AnyOrNone>::from_v::<Word>(left))).saturated_use_count.is(0) {
                    return Self::reduce_word_binop_2(
                        this,
                        a,
                        Self::reduce_word_binop_2(this, _1, _2, kind, rep),
                        kind,
                        rep,
                    );
                }
            }
            match kind {
                WordBinopOpKind::Sub => {
                    // left - k  =>  left + -k
                    return Self::reduce_word_binop_2(
                        this,
                        left,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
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
                        return V::from_v::<Word32>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_equal(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                ConstOrV::<Word32, u32>::from_v(V::<Word32>::cast::<Word>(left)),
                                ConstOrV::<Word32, u32>::new(0),
                            ),
                        );
                    }
                    // (x ^ -1) ^ -1  =>  x
                    let mut x = V::<Word>::new();
                    let mut y = V::<Word>::new();
                    let mut k: isize = 0;
                    if right_value_signed == -1
                        && OperationMatcher::match_bitwise_xor(
                            (*this).matcher,
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        )
                        && (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v::<Word>(y), rep, &raw mut k)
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
                    if OperationMatcher::match_bitwise_and::<Word, ValueMatchWord>(
                        (*this).matcher,
                        V::<Any>::from_v::<Word>(left),
                        &raw mut x,
                        &raw mut y,
                        rep,
                    ) && (*(*this).matcher).match_integral_word_constant_usize(
                        V::<Any>::from_v::<Word>(y),
                        rep,
                        &raw mut _1,
                        std::ptr::null_mut::<isize>(),
                    ) && (_1 | _2) == rep.max_unsigned_value()
                    {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_or(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            x,
                            right,
                            rep,
                        );
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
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
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                0,
                                rep,
                            ),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            left,
                            ConstOrV::<Word32, u32>::new(which_power_of_two(right_value) as u32),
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
                        let left_ignore_extensions: V<Word> = if Self::is_word32_converted_to_word64(
                            this,
                            V::<Any>::from_v::<Word>(left),
                            std::ptr::null_mut::<optional<bool>>(),
                        ) {
                            V::<Word>::from_v::<Word32>(Self::undo_word32_to_word64_conversion(this, left))
                        } else {
                            left
                        };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if OperationMatcher::match_word_add::<Word, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v::<Word>(left_ignore_extensions),
                            &raw mut a,
                            &raw mut b,
                            WordRepresentation::word32(),
                        ) && a.base.eq(b.base)
                        {
                            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                0,
                                rep,
                            );
                        }
                        // CMP & 1  =>  CMP
                        if Self::is_bit(this, left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if Self::try_match_heap_object(this, V::<Any>::from_v::<Word>(left), 0) {
                            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                1,
                                rep,
                            );
                        } else if Operation::is_op_mask_t::<
                            { OP_MASK_T_MASK_1095216660735 },
                            { OpMaskT::<ConstantOp, 0xff000000ff, 17179869266>::VALUE },
                        >(AssemblerMachineOptimizationReducer::get(
                            Self::asm::<AssemblerMachineOptimizationReducer>(this),
                            left.base,
                        )) {
                            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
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
                        let mut x = V::<Word>::new();
                        let mut y = V::<Word>::new();
                        let mut l: i32 = 0;
                        //   (x << L) & (-1 << K)
                        // => x << L               iff L >= K
                        if (*(*this).matcher).match_constant_left_shift(
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            rep,
                            &raw mut l,
                        ) && l >= k_2
                        {
                            return left;
                        }
                        if OperationMatcher::match_word_add::<Word, ValueMatchWord>(
                            (*this).matcher,
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            //    (x              + (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (M << K)
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(y),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        x,
                                        right,
                                        rep,
                                    ),
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        l,
                                        rep,
                                    ),
                                    rep,
                                );
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if OperationMatcher::match_word_mul(
                                (*this).matcher,
                                V::<Any>::from_v::<Word>(x),
                                &raw mut x1,
                                &raw mut x2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(x2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    x,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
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
                                V::<Any>::from_v::<Word>(y),
                                &raw mut y1,
                                &raw mut y2,
                                rep,
                            ) && (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(y2),
                                rep,
                                &raw mut l,
                                std::ptr::null_mut::<isize>(),
                            ) && (l & mask) == l
                            {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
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
                                V::<Any>::from_v::<Word>(x),
                                &raw mut x1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    x,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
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
                                V::<Any>::from_v::<Word>(y),
                                &raw mut y1,
                                rep,
                                &raw mut k2,
                            ) && k2 == k_2
                            {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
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
                            V::<Any>::from_v::<Word>(left),
                            &raw mut x,
                            &raw mut y,
                            rep,
                        ) {
                            // (x * (M << K)) & (-1 << K) => x * (M << K)
                            let mut l: usize = 0; // L == (M << K) iff (L & mask) == L.
                            if (*(*this).matcher).match_integral_word_constant_usize(
                                V::<Any>::from_v::<Word>(y),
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
                WordBinopOpKind::SignedDiv => {
                    return Self::reduce_signed_div::<
                        AssemblerMachineOptimizationReducer,
                        List1GraphEmitter,
                        (),
                        (),
                        (),
                        (),
                    >(this, left, right_value_signed, rep);
                }
                WordBinopOpKind::UnsignedDiv => {
                    return Self::reduce_unsigned_div::<
                        AssemblerMachineOptimizationReducer,
                        List1GraphEmitter,
                        (),
                        (),
                        (),
                        (),
                    >(this, left, right_value, rep);
                }
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4::<isize, i32>(
                        right_value_signed,
                        any_of::<tuple<*const i32, *const i32, *const i32>>::new(&0, &1, &-1),
                    ) {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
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
                        let m = AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift_right_logical(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift_right_arithmetic(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                left,
                                ConstOrV::<Word32, u32>::new(bits.wrapping_sub(1)),
                                rep,
                            ),
                            ConstOrV::<Word32, u32>::new(bits.wrapping_sub(n)),
                            rep,
                        );
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_add(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    left,
                                    m,
                                    rep,
                                ),
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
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
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        left,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::int_div(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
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
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            0,
                            rep,
                        );
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            left,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                right_value.wrapping_sub(1),
                                rep,
                            ),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_sub(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        left,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_mul(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            right,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::uint_div(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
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
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut zero = V::<Word>::new();
            // (0 - x) + y => y - x
            if OperationMatcher::match_word_sub::<Word, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v::<Word>(left),
                &raw mut zero,
                &raw mut x,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(zero))
            {
                y = right;
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    y,
                    x,
                    rep,
                );
            }
            // x + (0 - y) => x - y
            if OperationMatcher::match_word_sub::<Word, ValueMatchWord>(
                (*this).matcher,
                V::<Any>::from_v::<Word>(right),
                &raw mut zero,
                &raw mut y,
                rep,
            ) && (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(zero))
            {
                x = left;
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_sub(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    x,
                    y,
                    rep,
                );
            }
        }
        // 0 / right  =>  0
        // 0 % right  =>  0
        if (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(left))
            && eq_3::<WordBinopOpKind>(
                kind,
                AnyOfWordBinopOpKind::new(
                    &WordBinopOpKind::SignedDiv,
                    &WordBinopOpKind::UnsignedDiv,
                    &WordBinopOpKind::UnsignedMod,
                    &WordBinopOpKind::SignedMod,
                ),
            )
        {
            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                0,
                rep,
            );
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
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        0,
                        rep,
                    );
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        0,
                        rep,
                    );
                    let result = AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        ConstOrV::<Word32, u32>::from_v(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::equal(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
                                V::<Any>::from_v::<Word>(left),
                                V::<Any>::from_v::<Word>(zero),
                                rep.base,
                            ),
                        ),
                        ConstOrV::<Word32, u32>::new(0),
                    );
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::zero_extend_word32_to_rep(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
        let mut ror = Self::try_reduce_to_ror::<AssemblerMachineOptimizationReducer, List1GraphEmitter, (), (), (), ()>(
            this, left, right, kind, rep,
        );
        if ror.to_bool() {
            return *optional::<V<Word>>::deref_mut(&raw mut ror);
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_binop_3::<
                V<Word>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_2(
        this: *mut Self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_overflow_checked_binop_2::<V<Word>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, left, right, kind, rep));
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(left))
            && !(*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Word>(right))
        {
            return Self::reduce_overflow_checked_binop_2(this, right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = Self::try_remove_word32_to_word64_conversion(this, left);
            right = Self::try_remove_word32_to_word64_conversion(this, right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word>(right), &raw mut _2)
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, &raw mut res),
                };
                return V::from_v::<Word32Pair>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::make_tuple_indices::<Word32>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            res,
                        ),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            overflow as i32,
                        ),
                    ),
                );
            }
        } else {
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v::<Word>(left), &raw mut _1)
                && (*(*this).matcher).match_integral_word64_constant_isize(V::<Any>::from_v::<Word>(right), &raw mut _2)
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, &raw mut res),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, &raw mut res),
                };
                return V::from_v::<Tuple<Word64, Word32>>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::make_tuple_indices::<Word64>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant_isize_2(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            res,
                        ),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            overflow as i32,
                        ),
                    ),
                );
            }
        }
        // left + 0  =>  (left, false)
        // left - 0  =>  (left, false)
        if utils::eq::<OverflowCheckedBinopOpKind>(
            kind,
            any_of::<tuple_2_2<*const OverflowCheckedBinopOpKind, *const OverflowCheckedBinopOpKind>>::new(
                &OverflowCheckedBinopOpKind::SignedAdd,
                &OverflowCheckedBinopOpKind::SignedSub,
            ),
        ) && (*(*this).matcher).match_zero(V::<Any>::from_v::<Word>(right))
        {
            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::make_tuple_indices::<Word>(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                left,
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    0,
                ),
            );
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if (*(*this).matcher).match_integral_word_constant(V::<Any>::from_v::<Word>(right), rep, &raw mut k) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::make_tuple_indices::<Word>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            0,
                            rep,
                        ),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            false as i32,
                        ),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::make_tuple_indices::<Word>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        left,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            false as i32,
                        ),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::int_sub_check_overflow_word(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            0,
                            rep,
                        ),
                        left,
                        rep,
                    );
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::int_add_check_overflow_word(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
            let mut x = V::<Word32>::new();
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word32>(
                V::<Any>::from_v::<Word>(left),
                &raw mut x,
                WordRepresentation::word32(),
                &raw mut amount,
            ) && amount == 1
            {
                return V::from_v::<Word32Pair>(
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::make_tuple_indices::<Word32>(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        x,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            0,
                        ),
                    ),
                );
            }
            // t1 = untag_smi(x)
            // t2 = t1 bitwise_op k
            // t2 + t2
            //   => x bitwise_op (k << 1)
            // (where untag_smi(x) = x >> 1  with a ShiftOutZeros shift)
            let mut bitwise_op_kind = WordBinopOpKind::Add;
            let mut t1 = V::<Word32>::new();
            let mut tk = V::<Word32>::new();
            if OperationMatcher::match_word_binop::<ValueMatch<Word32, u32>>(
                (*this).matcher,
                V::<Any>::from_v::<Word>(left),
                ValueMatch::<Word32, u32>::new(&raw mut t1),
                ValueMatch::<Word32, u32>::new(&raw mut tk),
                OptionMatch::<WordBinopOpKind>::from_ptr(&raw mut bitwise_op_kind),
                OptionMatch::<WordRepresentation>::from_value(WordRepresentation::word32()),
            ) {
                let mut x = V::<Word32>::new();
                if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word32>(
                    V::<Any>::from_v::<Word32>(t1),
                    &raw mut x,
                    WordRepresentation::word32(),
                    &raw mut amount,
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word32>(tk), &raw mut k)
                    {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::make_tuple_indices::<Word>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_binop(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), V::<Word>::from_v::<Word32>(x), V::<Word>::from_v::<Word32>(AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), k << 1)), bitwise_op_kind, WordRepresentation::word32()), AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), 0));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_overflow_checked_binop_2::<V<Word>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_2(
        this: *mut Self,
        al: V<Word64>,
        ah: V<Word64>,
        bl: V<Word64>,
        bh: V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> V<Word64Pair> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word64_add_sub128_binop_2::<V<Word64>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, al, ah, bl, bh, kind));
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, al, ah, bh);
            if !nested.is_null() {
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_add3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                    bl,
                );
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = Self::try_match_add3(this, bl, bh, ah);
            if !nested.is_null() {
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_add3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    al,
                    Word64AddSub128BinopOp::left_low(nested),
                    Word64AddSub128BinopOp::right_low(nested),
                );
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word64_add_sub128_binop_2::<V<Word64>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, al, ah, bl, bh, kind))
    }

    #[inline]
    pub unsafe fn reduce_comparison_2(
        this: *mut Self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_comparison_3::<V<Any>, RegisterRepresentation>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, left, right, kind, rep));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return Self::reduce_compare_equal_2(this, left, right, rep);
        }
        if eq(rep.base, WordRepresentation::word32().base.base) {
            left = V::<Any>::from_v::<Word>(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<Word>::cast::<Any>(left),
            ));
            right = V::<Any>::from_v::<Word>(Self::try_remove_word32_to_word64_conversion(
                this,
                V::<Word>::cast::<Any>(right),
            ));
        }
        if left.base.eq(right.base)
            && !utils::eq::<RegisterRepresentation>(
                rep,
                any_of::<tuple_2_2<*const RegisterRepresentation, *const RegisterRepresentation>>::new(
                    &RegisterRepresentation::float32(),
                    &RegisterRepresentation::float64(),
                ),
            )
            && eq_3::<ComparisonOpKind>(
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
                ComparisonOpKind::UnsignedLessThanOrEqual | ComparisonOpKind::SignedLessThanOrEqual => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        1,
                    );
                }
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        0,
                    );
                }
            }
        }
        // constant folding
        if (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(right))
            && (*(*this).matcher).is::<{ OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v::<Any>(left))
        {
            match rep.value() {
                RegisterRepresentationEnum::Word32 | RegisterRepresentationEnum::Word64 => {
                    if utils::eq::<ComparisonOpKind>(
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
                                ComparisonOpKind::SignedLessThan => return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                                ComparisonOpKind::SignedLessThanOrEqual => return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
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
                            std::ptr::null_mut::<isize>(),
                        ) && (*(*this).matcher).match_integral_word_constant_usize(
                            right,
                            WordRepresentation::with_rep(rep),
                            &raw mut _2,
                            std::ptr::null_mut::<isize>(),
                        ) {
                            match kind {
                                ComparisonOpKind::UnsignedLessThan => return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), (_1 < _2) as i32),
                                ComparisonOpKind::UnsignedLessThanOrEqual => return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), (_1 <= _2) as i32),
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
                            ComparisonOpKind::SignedLessThan => {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    (_1 < _2) as i32,
                                );
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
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
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    (_1 < _2) as i32,
                                );
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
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
            return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::comparison(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                Self::undo_float32_to_float64_conversion_2(this, V::<Float64>::cast::<Any>(left)).base,
                Self::undo_float32_to_float64_conversion_2(this, V::<Float64>::cast::<Any>(right)).base,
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
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::equal(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        left,
                        V::<Any>::from_v::<Word>(
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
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
                if (*(*this).matcher).match_integral_word_constant_usize(
                    right,
                    rep_w,
                    &raw mut k,
                    std::ptr::null_mut::<isize>(),
                ) && k == 0
                {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        0,
                    );
                }
            }
            // (x >> k) </<=  (y >> k)  =>  x </<=  y   if shifts reversible
            let mut x = V::<Word>::new();
            let mut y = V::<Word>::new();
            let mut _1: u16 = 0;
            let mut _2: u16 = 0;
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                right,
                &raw mut y,
                rep_w,
                &raw mut _2,
            ) && _1 == _2
            {
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::comparison(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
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
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                left,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(right, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(V::<AnyOrNone>::from_v::<Any>(left))).saturated_use_count.is(0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        x.base,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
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
            if (*(*this).matcher).match_constant_shift_right_arithmetic_shift_out_zeros::<Word>(
                right,
                &raw mut x,
                rep_w,
                &raw mut _1,
            ) && (*(*this).matcher).match_integral_word_constant(left, rep_w, &raw mut _2)
                && Self::count_leading_sign_bits(_2, rep_w) > _1
            {
                if (*(*(*this).matcher).get(V::<AnyOrNone>::from_v::<Any>(right))).saturated_use_count.is(0) {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::comparison(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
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
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(left)),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(right)),
                            )
                            .base,
                            set_signed(kind, false),
                            WordRepresentation::word32().base,
                        );
                    } else if ne_v_bool(&raw const left_sign_extended, &false)
                        && ne_v_bool(&raw const right_sign_extended, &false)
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::comparison(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(left)),
                            )
                            .base,
                            Self::undo_word32_to_word64_conversion(
                                this,
                                V::<Word>::from_v::<Word64>(V::<Word64>::cast::<Any>(right)),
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
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_comparison_3::<
                V<Any>,
                RegisterRepresentation,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_shift_2(
        this: *mut Self,
        mut left: V<Word>,
        right: V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_shift_3::<
                    V<Word>,
                    V<Word32>,
                >(
                    this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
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
            V::<Any>::from_v::<Word>(left),
            rep,
            &raw mut c_unsigned,
            &raw mut c_signed,
        ) {
            let mut amount: u32 = 0;
            if (*(*this).matcher).match_integral_word32_constant(V::<Any>::from_v::<Word32>(right), &raw mut amount) {
                amount = amount & (rep.base.base.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::unreachable_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                );
                                return V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => {
                                return V::<Word>::from_v::<Word32>(
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_i32(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        (c_signed as i32).wrapping_shr(amount),
                                    ),
                                );
                            }
                            WordRepresentationEnum::Word64 => {
                                return V::<Word>::from_v::<Word64>(
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant_isize_2(
                                        rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                            AssemblerMachineOptimizationReducer,
                                        >(
                                            this
                                        )),
                                        c_signed.wrapping_shr(amount),
                                    ),
                                );
                            }
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<Word>::from_v::<Word32>(
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    (c_unsigned as u32).wrapping_shr(amount),
                                ),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<Word>::from_v::<Word64>(
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    c_unsigned.wrapping_shr(amount),
                                ),
                            );
                        }
                    },
                    ShiftOpKind::ShiftLeft => {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            c_unsigned.wrapping_shl(amount),
                            rep,
                        );
                    }
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<Word>::from_v::<Word32>(
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    rotate_right32(c_unsigned as u32, amount),
                                ),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<Word>::from_v::<Word64>(
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    rotate_right64(c_unsigned, amount as usize),
                                ),
                            );
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::<Word>::from_v::<Word32>(
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    rotate_left32(c_unsigned as u32, amount),
                                ),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::<Word>::from_v::<Word64>(
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word64_constant(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
                                    rotate_left64(c_unsigned, amount as usize),
                                ),
                            );
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word32>(right), &raw mut amount)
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
                let mut x = V::<Word>::new();
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v::<Word>(left),
                    &raw mut x,
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    rep,
                    &raw mut k,
                ) {
                    let l = amount;
                    if k == l {
                        return x;
                    } else if k > l {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift_right_arithmetic_shift_out_zeros(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), x, ConstOrV::<Word32, u32>::new(k.wrapping_sub(l) as u32), rep);
                    } else if k < l {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift_left(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            x,
                            ConstOrV::<Word32, u32>::new(l.wrapping_sub(k) as u32),
                            rep,
                        );
                    }
                }
                // (x >>> K) << K => x & ~(2^K - 1)
                // (x >> K) << K => x & ~(2^K - 1)
                if (*(*this).matcher).match_constant_right_shift::<Word>(
                    V::<Any>::from_v::<Word>(left),
                    &raw mut x,
                    rep,
                    &raw mut k,
                ) && k == amount
                {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_bitwise_and(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        x,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            rep.max_unsigned_value().wrapping_shl(k as u32),
                            rep,
                        ),
                        rep,
                    );
                }
            }
            if utils::eq::<ShiftOpKind>(
                kind,
                any_of::<tuple_2_2<*const ShiftOpKind, *const ShiftOpKind>>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if (*(*this).matcher).match_constant_shift_shift_op_kind(
                    V::<Any>::from_v::<Word>(left),
                    &raw mut x,
                    ShiftOpKind::ShiftLeft,
                    rep,
                    &raw mut left_shift_amount,
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.base.base.bit_width() as i32 - 1 && Self::is_bit(this, x) {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_sub(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word_constant(
                                rt::base_after::<AssemblerData, _, _>(
                                    Self::asm::<AssemblerMachineOptimizationReducer>(this),
                                ),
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
                any_of::<tuple<*const ShiftOpKind, *const ShiftOpKind, *const ShiftOpKind>>::new(
                    &ShiftOpKind::ShiftRightArithmetic,
                    &ShiftOpKind::ShiftRightArithmeticShiftOutZeros,
                    &ShiftOpKind::ShiftRightLogical,
                ),
            ) {
                let mut x = V::<Word>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if (*(*this).matcher).match_constant_shift(
                    V::<Any>::from_v::<Word>(left),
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
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            x,
                            ConstOrV::<Word32, u32>::new(inner_amount.wrapping_add(amount) as u32),
                            combined_kind,
                            rep,
                        );
                    }
                    if matches!(inner_kind, ShiftOpKind::ShiftRightLogical)
                        && matches!(kind, ShiftOpKind::ShiftRightLogical)
                    {
                        return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            x,
                            ConstOrV::<Word32, u32>::new(inner_amount.wrapping_add(amount) as u32),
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
            let mut amount = V::<Word32>::new();
            let mut mask: usize = 0;
            if OperationMatcher::match_bitwise_and_with_constant::<32, u32>(
                (*this).matcher,
                V::<Any>::from_v::<Word32>(right),
                &raw mut amount,
                &raw mut mask,
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::shift(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    left,
                    ConstOrV::<Word32, u32>::from_v(amount),
                    kind,
                    rep,
                );
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_shift_3::<
                V<Word>,
                V<Word32>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                left,
                right,
                kind,
                rep,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_branch_3(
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
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::goto_2::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                    >,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    if *optional::<bool>::deref_mut(&raw mut decision) { if_true } else { if_false },
                );
                return V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let mut new_condition = optional::<OpIndex>::from_optional(&mut Self::reduce_branch_condition::<
                AssemblerMachineOptimizationReducer,
                List1GraphEmitter,
            >(
                this,
                V::<Word32>::from_op_index(condition),
                &raw mut negated,
            ));
            if new_condition.to_bool() {
                if negated {
                    swap_mut::<*mut Block>(&raw mut if_true, &raw mut if_false);
                    hint = negate_branch_hint(hint);
                }
                return Self::reduce_branch_3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    *optional::<OpIndex>::value_mut(&raw mut new_condition),
                    if_true,
                    if_false,
                    hint,
                );
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_branch_2::<
                OpIndex,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                condition,
                if_true,
                if_false,
                hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_2(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: *const DeoptimizeParameters,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, condition, frame_state, negated, parameters));
        }
        let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(condition));
        if decision.to_bool() {
            if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::deoptimize_2(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    frame_state,
                    parameters,
                );
            }
            // `deoptimize_if` doesn't produce a value.
            return V::invalid();
        }
        let mut new_condition = Self::reduce_branch_condition::<AssemblerMachineOptimizationReducer, List1GraphEmitter>(
            this,
            condition,
            &raw mut negated,
        );
        if new_condition.to_bool() {
            Self::reduce_deoptimize_if_2(
                rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                *optional::<V<Word32>>::value_mut(&raw mut new_condition),
                frame_state,
                negated,
                parameters,
            )
        } else {
            V::<None_>::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, condition, frame_state, negated, parameters))
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if_3(
        this: *mut Self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(condition));
            if decision.to_bool() {
                if *optional::<bool>::deref_mut(&raw mut decision) != negated {
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::wasm_trap_eager_frame_state_2(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        frame_state,
                        trap_id,
                    );
                }
                // `trap_if` doesn't produce a value.
                return V::invalid();
            }
            let mut new_condition = Self::reduce_branch_condition::<
                AssemblerMachineOptimizationReducer,
                List1GraphEmitter,
            >(this, condition, &raw mut negated);
            if new_condition.to_bool() {
                return Self::reduce_trap_if_3(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    *optional::<V<Word32>>::value_mut(&raw mut new_condition),
                    frame_state,
                    negated,
                    trap_id,
                );
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_trap_if_2::<
                V<Word32>,
                OptionalV<EagerFrameState>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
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
        cond: V<Word32>,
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
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(cond));
            if decision.to_bool() {
                return *if *optional::<bool>::deref_mut(&raw mut decision) { &raw mut vtrue } else { &raw mut vfalse };
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_select_3::<
                V<Word32>,
                V<Any>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                cond,
                vtrue,
                vfalse,
                rep,
                hint,
                implem,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_static_assert_2(this: *mut Self, condition: V<Word32>, source: *const i8) -> V<None_> {
        'no_change: {
            let mut decision = Self::match_bool_constant(this, V::<Any>::from_v::<Word32>(condition));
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
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_static_assert_2::<
                V<Word32>,
            >(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                condition,
                source,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_switch_3(
        this: *mut Self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: *mut Block,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if (*(*this).matcher).match_integral_word32_constant_i32(V::<Any>::from_v::<Word32>(input), &raw mut value)
            {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if (*if_value).value == value {
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::goto_2::<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                            >,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                        >(
                            rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(
                                this,
                            )),
                            (*if_value).destination,
                        );
                        return V::new();
                    }
                }
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::goto_2::<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                    >,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                >(
                    rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                    default_case,
                );
                return V::new();
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_switch_word32_2(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                input,
                cases,
                default_case,
                default_hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_store_2(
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
                value = Self::try_remove_word32_to_word64_conversion(this, V::<Word>::from_op_index(value)).base;
            }
            index = OptionalOpIndex::from_op_index(Self::reduce_memory_index::<
                AssemblerMachineOptimizationReducer,
                List1GraphEmitter,
            >(
                this,
                index.value_or_invalid(),
                &raw mut offset,
                &raw mut element_scale,
            ));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = Self::reduce_with_truncation::<AssemblerMachineOptimizationReducer, List1GraphEmitter>(
                        this,
                        V::<Word>::from_op_index(value),
                        u8::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                3 | 2 => {
                    value = Self::reduce_with_truncation::<AssemblerMachineOptimizationReducer, List1GraphEmitter>(
                        this,
                        V::<Word>::from_op_index(value),
                        u16::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                5 | 4 => {
                    value = Self::reduce_with_truncation::<AssemblerMachineOptimizationReducer, List1GraphEmitter>(
                        this,
                        V::<Word>::from_op_index(value),
                        u32::MAX as usize,
                        WordRepresentation::word32(),
                    )
                    .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.base.valid() && (*(*this).matcher).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627840>::VALUE }>(V::<AnyOrNone>::from_op_index(base_idx)) {
                let base = (*(*this).matcher).cast::<WordBinopOp>(V::<AnyOrNone>::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::store_optional_op_index_atomic_memory_order_write_barrier_kind_3(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::invalid();
            }
            return V::from_op_index(
                UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_store_4(
                    this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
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
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_store_4(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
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
        )
    }

    #[inline]
    pub unsafe fn reduce_load_2(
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
                index = OptionalOpIndex::from_op_index(Self::reduce_memory_index::<
                    AssemblerMachineOptimizationReducer,
                    List1GraphEmitter,
                >(
                    this,
                    index.value_or_invalid(),
                    &raw mut offset,
                    &raw mut element_scale,
                ));
                if !kind.tagged_base_bit() && !index.base.valid() {
                    let mut left = V::<Word64>::new();
                    let mut right = V::<Word64>::new();
                    if OperationMatcher::match_word_add::<Word64, ValueMatch<Word64, usize>>(
                        (*this).matcher,
                        V::<Any>::from_op_index(base_idx),
                        &raw mut left,
                        &raw mut right,
                        WordRepresentation::word_ptr(),
                    ) && Self::try_adjust_offset(
                        this,
                        &raw mut offset,
                        (*(*this).matcher).get(V::<AnyOrNone>::from_v::<Word64>(right)),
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
                    .try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_op_index(base_idx));
                if !base.is_null()
                    && utils::eq::<ConstantOpKind>(
                        (*base).kind,
                        any_of::<tuple_2_2<*const ConstantOpKind, *const ConstantOpKind>>::new(
                            &ConstantOpKind::HeapObject,
                            &ConstantOpKind::CompressedHeapObject,
                        ),
                    )
                {
                    if offset as usize == offset_of!(HeapObject, map)
                        && utils::eq::<MemoryRepresentation>(
                            loaded_rep,
                            any_of::<tuple_2_2<*const MemoryRepresentation, *const MemoryRepresentation>>::new(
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
                                Flags::<u32, u32, u32>::new(),
                            );
                            if Self::map_load_can_be_constant_folded(this, map) {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::heap_constant_handle::<Map>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), MapRef::object(ArrowOperatorHelper::<MapRef>::arrow(&mut map.arrow()))).base;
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
                                Flags::<u32, u32, u32>::new(),
                            );
                            if ref_.has_value()
                                && ObjectRef::is_string(
                                    ArrowOperatorHelper::<HeapObjectRef>::arrow(&mut ref_.arrow()) as *const ObjectRef
                                )
                            {
                                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::word32_constant_2(
                                    rt::base_after::<AssemblerData, _, _>(Self::asm::<
                                        AssemblerMachineOptimizationReducer,
                                    >(this)),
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
            if !index.base.valid() && (*(*this).matcher).is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627840>::VALUE }>(V::<AnyOrNone>::from_op_index(base_idx)) {
                let base = (*(*this).matcher).cast::<WordBinopOp>(V::<AnyOrNone>::from_op_index(base_idx));
                base_idx = WordBinopOp::left(base).base;
                index = OptionalOpIndex::from_op_index(WordBinopOp::right(base).base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::load_optional_op_index_register_representation_i32_3::<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>>>(rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)), base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_load_4(
                this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_load_4(
            this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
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
    pub unsafe fn reduce_simd256_extract128_lane_2(this: *mut Self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = Operation::try_cast::<
                Simd256ConstantOp,
                { OperationT::<Simd256ConstantOp>::OPCODE as u8 },
            >(AssemblerMachineOptimizationReducer::get(
                Self::asm::<AssemblerMachineOptimizationReducer>(this),
                input.base,
            ));
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::simd128_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        array::<u8, 32>::data(&raw const (*constant_input).value),
                    );
                }
                1 => {
                    return AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor::simd128_constant(
                        rt::base_after::<AssemblerData, _, _>(Self::asm::<AssemblerMachineOptimizationReducer>(this)),
                        array::<u8, 32>::index(&raw const (*constant_input).value, (SIMD256_SIZE / 2) as usize),
                    );
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_simd256_extract128_lane_3::<V<Simd256>>(this as *mut UniformReducerAdapter<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>, input, lane))
    }
}
