// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turboshaft/machine-optimization-reducer.h

use crate::lib::math::{
    abs, abs_f64, ceil_2, floor, isfinite, isfinite_f64, isnan, isnan_f64, isnormal, isnormal_f64, nearbyint, sqrt,
    trunc,
};
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::tuple::{tuple, tuple_2};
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
use crate::src::base::template_meta_programming::list::{List1, List1ReducerBase};
use crate::src::base::vector::Vector;
use crate::src::common::globals::{BranchHint, MAX_UINT32, SIMD256_SIZE, has_smi_tag};
use crate::src::compiler::common_operator::{DeoptimizeParameters, TrapId, negate_branch_hint};
use crate::src::compiler::globals::MAX_DOUBLE_REPRESENTABLE_INT64;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::js_heap_broker::{UnparkedScopeIfNeeded, try_make_ref, try_make_ref_handle_heap_object};
use crate::src::compiler::turboshaft::{index, utils};
use crate::src::compiler::turboshaft::assembler::{
    AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor, ConditionWithHint,
    ControlFlowHelperIfStateBranchEliminationReducer, ControlFlowHelperIfStateMachineOptimizationReducerGraphVisitor,
    EmitProjectionReducer,
};
use crate::src::compiler::turboshaft::branch_elimination_reducer::BranchEliminationReducer;
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::compiler::turboshaft::index::{
    Any, AnyOrNone, ConstOrV, EagerFrameState, Float, None_, OpIndex, OptionalOpIndex, OptionalV, Simd128, Simd256,
    Tuple, Untagged, V, Word, Word32, Word64, Word64Pair,
};
use crate::src::compiler::turboshaft::machine_optimization_reducer::{
    BitfieldCheck, MachineOptimizationReducer, SIGNALLING_NAN_POSSIBLE,
};
use crate::src::compiler::turboshaft::operation_matcher::{OptionMatch, ValueMatch, ValueMatchWord};
use crate::src::compiler::turboshaft::operations::{
    ChangeOp, ChangeOpAssumption, ChangeOpKind, ComparisonOpKind, ConstantOp, ConstantOpKind, FloatBinopOp,
    FloatBinopOpKind, FloatUnaryOp, FloatUnaryOpKind, LoadOpKind, OPERATION_T_OPCODE, OP_MASK_T_MASK_1095216660735,
    OP_MASK_T_MASK_281470681743615, OpMaskT, OperationT, OverflowCheckedBinopOp, OverflowCheckedBinopOpKind,
    SelectOpImplementation, ShiftOpKind, Simd256ConstantOp, SupportedOperations, SwitchOpCase, TaggedBitcastOp,
    TaggedBitcastOpKind, Word64AddSub128BinopOpKind, WordBinopOp, WordBinopOpKind, WordUnaryOpKind,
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
use crate::src::copies::lib::optional::ne_value_bool;
use crate::src::numbers::conversions::{double_to_float32_no_inline, double_to_int32_no_inline};
use crate::src::numbers::ieee754::pow;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedSmi;
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;
use crate::src::utils::boxed_float::{Float32, Float64};
use crate::src::utils::utils::{abs_isize, js_max_f32, js_max_f64, js_min_f32, js_min_f64, modulo};
use crate::test_::unittests::copies::src::compiler::turboshaft::assembler::{
    AssemblerBranchEliminationReducerMachineOptimizationReducer, AssemblerMachineOptimizationReducer,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

impl
    MachineOptimizationReducer<
        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
    >
{
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::construct(
            self,
        );
        self.m().broker = self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
        )
        .matcher();
        self.m().ensure_deterministic_nan =
            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().data().is_wasm();
    }

    // TODO(mslekova): Implement ReduceSelect and ReducePhi,
    // by reducing `(f > 0) ? f : -f` to `fabs(f)`.

    #[inline]
    pub unsafe fn reduce_change_2(
        &self,
        mut input: V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V<Untagged> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_change_4::<V<Untagged>, RegisterRepresentation, RegisterRepresentation, 0>(
                self, input, kind, assumption, from, to,
            ));
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input = V::<Untagged>::from_v(
                self.try_remove_word32_to_word64_conversion(V::from_v_word64_word_with_bits(V::cast(input))),
            );
        }
        let mut value: usize = 0;
        if from.is_word()
            && self.matcher.match_integral_word_constant_usize(
                V::from_v_untagged(input),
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
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word64_constant_isize(value as i32 as isize),
                    );
                }
                138 => {
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word64_constant(value as u32 as usize),
                    );
                }
                269 => {
                    return V::from_v_float32(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float32_constant(Float32::from_bits(value as u32)),
                    );
                }
                413 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float64_constant(Float64::from_bits(value)),
                    );
                }
                390 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float64_constant_f64(value as i32 as f64),
                    );
                }
                406 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float64_constant_f64(value as isize as f64),
                    );
                }
                391 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float64_constant_f64(value as u32 as f64),
                    );
                }
                28 => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant(value as u32),
                    );
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && self.matcher.match_float32_constant_float32(V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float64_constant_f64(value.get_scalar() as f64),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant(value.get_bits()),
                );
            }
        }
        let mut value = Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && self.matcher.match_float64_constant_float64(V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float32_constant_f32(double_to_float32_no_inline(value.get_scalar())),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return V::from_v_word64_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word64_constant_isize(result),
                    );
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant_i32(result),
                    );
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(double_to_int32_no_inline(value.get_scalar())),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant((value.get_bits() >> 32) as u32),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant(value.get_bits() as u32),
                );
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && self.matcher.match_float32_constant(V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float64_constant_f64(value as f64),
                );
            }
        }
        let input_op = self.matcher.get(V::from_v_untagged(input));
        let change_op = input_op.try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>();
        if !change_op.is_null() {
            if eq(change_op.from.base, to.base)
                && eq(change_op.to.base, from.base)
                && change_op.is_reversible_by(kind, SIGNALLING_NAN_POSSIBLE)
            {
                return change_op.input::<Untagged>();
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_change_4::<V<Untagged>, RegisterRepresentation, RegisterRepresentation, 0>(self, input, kind, assumption, from, to))
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_2(
        &self,
        hi_word32: V<Word32>,
        lo_word32: V<Word32>,
    ) -> V<index::Float64> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(
                self, hi_word32, lo_word32
            ));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(hi_word32), hi.p())
            && self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(lo_word32), lo.p())
        {
            return rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
            )
            .float64_constant_f64(bit_cast::<f64, _>(Ptr::to(&mut (((hi as usize) << 32) | lo as usize))));
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(self, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_2(
        &self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_tagged_bitcast_2::<V<Any>>(self, input, from, to, kind));
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = self.matcher.try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
            V::<AnyOrNone>::from_v_any(input),
        );
        if !input_bitcast.is_null() {
            if eq_register_representation(
                all_of::new(input_bitcast.to.p(), from.p()),
                RegisterRepresentation::word_ptr(),
            ) && eq_register_representation(
                all_of::new(input_bitcast.from.p(), to.p()),
                RegisterRepresentation::tagged(),
            ) {
                return V::from_op_index(input_bitcast.input());
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast = self.matcher.try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
            V::<AnyOrNone>::from_v_any(input),
        );
        if !input_bitcast.is_null()
            && to.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!(input_bitcast.kind, TaggedBitcastOpKind::Smi))
        {
            if eq(input_bitcast.from.base, to.base) {
                return V::from_op_index(input_bitcast.input());
            }
            if eq(input_bitcast.from.base, RegisterRepresentation::word32().base) {
                // DCHECK_EQ(to, RegisterRepresentation::word64());
                return V::from_v_word64_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .change_uint32_to_uint64(ConstOrV::from_op_index(input_bitcast.input())),
                );
            }
            // DCHECK(input_bitcast->from == RegisterRepresentation::word64() && to == RegisterRepresentation::word32());
            return V::from_v_word32_word_with_bits(
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .truncate_word64_to_word32(ConstOrV::from_op_index(input_bitcast.input())),
            );
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.is_word() {
            let cst =
                self.matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(input));
            if !cst.is_null() {
                if matches!(cst.kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word64_constant(cst.integral()),
                        );
                    } else {
                        // DCHECK_EQ(to, RegisterRepresentation::word32());
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word32_constant(cst.integral() as u32),
                        );
                    }
                }
            }
        }
        let cst = self.matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if cst.is_integral() && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(cst.integral() as u32) {
                    return V::from_v_smi(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .smi_constant(TaggedSmi::with_ptr(cst.integral())),
                    );
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!(cst.kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant(cst.smi().ptr() as u32),
                    );
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word64_constant(cst.smi().ptr()),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_tagged_bitcast_2::<V<Any>>(self, input, from, to, kind))
    }

    #[inline]
    pub unsafe fn reduce_float_unary_2(
        &self,
        input: V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_float_unary_2::<V<Float>>(self, input, kind, rep));
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && self.matcher.match_float32_constant(V::from_v_float(input), f32_k.p())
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
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float32_constant_f32(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && self.matcher.match_float64_constant(V::from_v_float(input), f64_k.p())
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
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float64_constant_f64(result),
                    );
                }
                if !self.ensure_deterministic_nan {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float64_constant_f64(f64::NAN),
                    );
                }
            }
        }
        if matches!(kind, FloatUnaryOpKind::SilenceNaN) && self.is_never_signalling_nan(input) {
            return input;
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_float_unary_2::<V<Float>>(self, input, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word_unary_2(
        &self,
        mut input: V<Word>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_word_unary_2::<V<Word>>(self, input, kind, rep));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = self.try_remove_word32_to_word64_conversion(input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && self.matcher.match_integral_word32_constant(V::from_v(input), w32_k.p())
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant(reverse_bytes_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::CountLeadingZeros => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant(count_leading_zeros_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::CountTrailingZeros => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant(count_trailing_zeros_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::PopCount => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant(count_population_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::SignExtend8 => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant_i32(w32_k as i8 as i32),
                    );
                }
                WordUnaryOpKind::SignExtend16 => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant_i32(w32_k as i16 as i32),
                    );
                }
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && self.matcher.match_integral_word64_constant(V::from_v(input), w64_k.p())
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word64_constant(reverse_bytes_usize(w64_k)),
                        );
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word64_constant(count_leading_zeros_usize(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word64_constant(count_trailing_zeros(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::PopCount => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word64_constant(count_population_usize(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::SignExtend8 => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word64_constant_isize(w64_k as i8 as isize),
                        );
                    }
                    WordUnaryOpKind::SignExtend16 => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word64_constant_isize(w64_k as i16 as isize),
                        );
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_word_unary_2::<V<Word>>(self, input, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_float_binop_2(
        &self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_float_binop_2::<V<Float>>(self, lhs, rhs, kind, rep));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_float(lhs))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_float(rhs))
            && !self.ensure_deterministic_nan
        {
            return self.reduce_float_binop_2(rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && self.matcher.match_float32_constant(V::from_v_float(lhs), _1.p())
            && self.matcher.match_float32_constant(V::from_v_float(rhs), _2.p())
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
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float32_constant_f32(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && self.matcher.match_float64_constant(V::from_v_float(lhs), _1.p())
            && self.matcher.match_float64_constant(V::from_v_float(rhs), _2.p())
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
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float64_constant_f64(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
            if (self.matcher.match_float32_constant_float32(V::from_v_float(lhs), nan.p())
                && nan.is_nan()
                && !matches!(kind, FloatBinopOpKind::Power))
                || (self.matcher.match_float32_constant_float32(V::from_v_float(rhs), nan.p()) && nan.is_nan())
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if (self.matcher.match_float64_constant_float64(V::from_v_float(lhs), nan.p())
                && nan.is_nan()
                && !matches!(kind, FloatBinopOpKind::Power))
                || (self.matcher.match_float64_constant_float64(V::from_v_float(rhs), nan.p()) && nan.is_nan())
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float64_constant_f64(f64::NAN),
                );
            }
        }
        if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_float(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if self.matcher.match_float_f64(V::from_v_float(rhs), 2.0) {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float_add(lhs, lhs, rep);
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), -1.0) {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float_negate(lhs, rep);
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), -1.0) {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float_negate(lhs, rep);
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if self.matcher.match_float32_constant(V::from_v_float(rhs), k.p())
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .float_mul(
                                lhs,
                                V::from_op_index(
                                    rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                    if self.matcher.match_float64_constant(V::from_v_float(rhs), k.p())
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .float_mul(
                                lhs,
                                V::from_op_index(
                                    rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                if self.matcher.match_float_f64(V::from_v_float(rhs), 0.0) {
                    return V::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float_constant(f64::NAN, rep),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if self.matcher.match_float_f64(V::from_v_float(rhs), 0.0)
                    || self.matcher.match_float_f64(V::from_v_float(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .float_constant(1.0, rep),
                    );
                }
                if self.matcher.match_float_f64(V::from_v_float(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .float_mul(lhs, lhs, rep);
                }
                if self.matcher.match_float_f64(V::from_v_float(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        VariableReducer<
                            BranchEliminationReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                    >,
                                >,
                            >,
                        >
                    )
                    .new_loop_invariant_variable(rep.base.base);
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateBranchEliminationReducer);
                        if rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new_op_index(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .float_less_than_or_equal(
                                    lhs.base,
                                    rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                    )
                                    .float_constant(-f64::INFINITY, rep),
                                    rep.base,
                                ),
                                BranchHint::False,
                            ),
                            state.p(),
                        ) {
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                VariableReducer<
                                    BranchEliminationReducer<
                                        MachineOptimizationReducer<
                                            EmitProjectionReducer<
                                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                            >,
                                        >,
                                    >,
                                >
                            )
                            .set_variable_stack_bottom_branch_elimination_reducer(
                                result,
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .float_constant(f64::INFINITY, rep),
                            );
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .control_flow_helper_bind_else(state.p())
                        {
                            rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, VariableReducer<BranchEliminationReducer<MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>>>>).set_variable_stack_bottom_branch_elimination_reducer(result, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).float_sqrt(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).float_add(lhs, V::from_op_index(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).float_constant(0.0, rep)), rep), rep).base);
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .control_flow_helper_end_if(state.p());
                    }
                    return V::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            VariableReducer<
                                BranchEliminationReducer<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                                        >,
                                    >,
                                >,
                            >
                        )
                        .get_variable(result),
                    );
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && self.matcher.match_float_f64(V::from_v_float(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && self.matcher.match_float_round_down(V::from_v_float(rhs), a.p(), rep)
                && self.matcher.match_float_sub(V::from_v_float(a), b.p(), c.p(), rep)
                && self.matcher.match_float_f64(V::from_v_float(b), -0.0)
            {
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .float_round_up(c, rep);
            }
            // -0.0 - rhs  =>  -rhs
            return rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
            )
            .float_negate(rhs, rep);
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_float_binop_2::<V<Float>>(self, lhs, rhs, kind, rep))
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
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_word_binop_4::<V<Word>>(self, left, right, kind, rep));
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                    return self.reduce_word_binop(left, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(right_value.wrapping_neg(), rep), WordBinopOpKind::Add, rep);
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
                        return V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word32_equal(ConstOrV::from_v(V::<Word32>::cast(left)), <ConstOrV<Word32, u32>>::new(0)));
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
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
                    }
                    // left * 1  =>  left
                    if right_value == 1 {
                        return left;
                    }
                    // left * -1 => 0 - left
                    if right_value_signed == -1 {
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(0, rep), left, rep);
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).shift_left(left, <ConstOrV<Word32, u32>>::new(which_power_of_two(right_value) as u32), rep);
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
                        let left_ignore_extensions: V<Word> = if self.is_word32_converted_to_word64(V::from_v(left), Ptr::null()) { V::<Word>::from_v_word32_word_with_bits(self.undo_word32_to_word64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(left)) } else { left };
                        let mut a = V::<Word>::new();
                        let mut b = V::<Word>::new();
                        if self.matcher.match_word_add::<_, ValueMatchWord>(V::from_v(left_ignore_extensions), a.p(), b.p(), WordRepresentation::word32()) && a.eq(b.base) {
                            return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
                        }
                        // CMP & 1  =>  CMP
                        if self.is_bit(left_ignore_extensions) {
                            return left;
                        }
                        // HeapObject & 1 => 1  ("& 1" is a Smi-check)
                        if self.try_match_heap_object(V::from_v(left), 0) {
                            return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(1, rep);
                        } else if self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>().get(left.base).is_op_mask_t::<{ OP_MASK_T_MASK_1095216660735 }, { OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE }>() {
                            return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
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
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
                        }
                        // A bit field of a Smi:
                        // ((x >> K) >>> L) & M  =>  (x >>> (K + L)) & M
                        // if M has none of the bits that the first shift filled up.
                        if self.matcher.match_constant_right_shift(V::from_v(x), x.p(), rep, inner_shift.p()) && shift.wrapping_add(inner_shift) < rep.bit_width() as i32 && right_value <= rep.max_unsigned_value().wrapping_shr(shift.wrapping_add(inner_shift) as u32) {
                            return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).shift_right_logical(x, <ConstOrV<Word32, u32>>::new(shift.wrapping_add(inner_shift) as u32), rep), right, rep);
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
                                return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(l, rep), rep);
                            }
                            //   (x1 * (M << K) + y) & (-1 << K)
                            // => x1 * (M << K) + (y & (-1 << K))
                            let mut x1 = V::<Word>::new();
                            let mut x2 = V::<Word>::new();
                            let mut y1 = V::<Word>::new();
                            let mut y2 = V::<Word>::new();
                            if self.matcher.match_word_mul(V::from_v(x), x1.p(), x2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(x2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x              + y1 * (M << K)) & (-1 << K)
                            // => (x & (-1 << K)) + y1 * (M << K)
                            if self.matcher.match_word_mul(V::from_v(y), y1.p(), y2.p(), rep) && self.matcher.match_integral_word_constant_usize(V::from_v(y2), rep, l.p(), Ptr::null()) && (l & mask) == l {
                                return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
                            }
                            //   ((x1 << K) + y) & (-1 << K)
                            // => (x1 << K) + (y & (-1 << K))
                            let mut k2: i32 = 0;
                            if self.matcher.match_constant_left_shift(V::from_v(x), x1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_add(x, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(y, right, rep), rep);
                            }
                            // Same as above with swapped order:
                            //    (x +              (y1 << K)) & (-1 << K)
                            // => (x & (-1 << K)) + (y1 << K)
                            if self.matcher.match_constant_left_shift(V::from_v(y), y1.p(), rep, k2.p()) && k2 == k_2 {
                                return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_add(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(x, right, rep), y, rep);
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
                WordBinopOpKind::SignedDiv => return self.reduce_signed_div::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(left, right_value_signed, rep),
                WordBinopOpKind::UnsignedDiv => return self.reduce_unsigned_div::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(left, right_value, rep),
                WordBinopOpKind::SignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    // left % -1  =>  0
                    if eq_4(right_value_signed, any_of::<tuple<Ptr<i32>, Ptr<i32>, Ptr<i32>>>::new(Ptr::to(&mut 0), Ptr::to(&mut 1), Ptr::to(&mut -1))) {
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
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
                        let m = rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).shift_right_logical(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).shift_right_arithmetic(left, <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(1)), rep), <ConstOrV<Word32, u32>>::new(bits.wrapping_sub(n)), rep);
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_sub(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_add(left, m, rep), rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(right_value_signed.wrapping_sub(1) as usize, rep), rep), m, rep);
                    }
                    // The `int_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_mul(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).int_div(left, right, rep), right, rep), rep);
                }
                WordBinopOpKind::UnsignedMod => {
                    // left % 0  =>  0
                    // left % 1  =>  0
                    if right_value == 0 || right_value == 1 {
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_bitwise_and(left, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_constant(right_value.wrapping_sub(1), rep), rep);
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_sub(left, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_mul(right, rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).uint_div(left, right, rep), rep), rep);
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
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
            .try_reduce_to_ror::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(
                left, right, kind, rep,
            );
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_word_binop_4::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_2(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_overflow_checked_binop_2::<V<Word>>(
                self, left, right, kind, rep
            ));
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_overflow_checked_binop_2(right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if self.matcher.match_integral_word32_constant_i32(V::from_v(left), _1.p())
                && self.matcher.match_integral_word32_constant_i32(V::from_v(right), _2.p())
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, res.p()),
                };
                return V::from_v_word32_pair(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .make_tuple_indices(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant_i32(res),
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant_i32(overflow as i32),
                    ),
                );
            }
        } else {
            // DCHECK_EQ(rep, WordRepresentation::word64());
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if self.matcher.match_integral_word64_constant_isize(V::from_v(left), _1.p())
                && self.matcher.match_integral_word64_constant_isize(V::from_v(right), _2.p())
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, res.p()),
                };
                return V::from_v_word64_tuple(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .make_tuple_indices(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word64_constant_isize(res),
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
        ) && self.matcher.match_zero(V::from_v(right))
        {
            return rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
            )
            .make_tuple_indices(
                left,
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .word32_constant_i32(0),
            );
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if self.matcher.match_integral_word_constant(V::from_v(right), rep, k.p()) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .make_tuple_indices(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word_constant(0, rep),
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant_i32(false as i32),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .make_tuple_indices(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word32_constant_i32(false as i32),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .int_sub_check_overflow(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word_constant(0, rep),
                        left,
                        rep,
                    );
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .int_add_check_overflow(left, left, rep);
                }
            }
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedAdd) && left.eq(right.base) {
            let mut amount: u16 = 0;
            // untag_smi(x) + untag_smi(x)  =>  (x, false)
            // (where untag_smi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V::<Word32>::new();
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(
                V::from_v(left),
                x.p(),
                WordRepresentation::word32(),
                amount.p(),
            ) && amount == 1
            {
                return V::from_v_word32_pair(
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .make_tuple_indices(
                        x,
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
            let mut t1 = V::<Word32>::new();
            let mut tk = V::<Word32>::new();
            if self.matcher.match_word_binop(
                V::from_v(left),
                ValueMatch::<Word32, u32>::new(t1.p()),
                ValueMatch::<Word32, u32>::new(tk.p()),
                OptionMatch::from_ptr(bitwise_op_kind.p()),
                OptionMatch::from_value(WordRepresentation::word32()),
            ) {
                let mut x = V::<Word32>::new();
                if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(
                    V::from_v_word32_word_with_bits(t1),
                    x.p(),
                    WordRepresentation::word32(),
                    amount.p(),
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if self.matcher.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(tk), k.p()) {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).make_tuple_indices(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word_binop(V::from_v_word32_word_with_bits(x), V::from_v_word32_word_with_bits(rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word32_constant_i32(k << 1)), bitwise_op_kind, WordRepresentation::word32()), rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).word32_constant_i32(0));
                                }
                            }
                            _ => {}
                        }
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_overflow_checked_binop_2::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_2(
        &self,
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
                self, al, ah, bl, bh, kind
            ));
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = self.try_match_add3(al, ah, bh);
            if !nested.is_null() {
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .word64_add3(nested.left_low(), nested.right_low(), bl);
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = self.try_match_add3(bl, bh, ah);
            if !nested.is_null() {
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .word64_add3(al, nested.left_low(), nested.right_low());
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_word64_add_sub128_binop_2::<V<Word64>>(self, al, ah, bl, bh, kind))
    }

    #[inline]
    pub unsafe fn reduce_comparison_2(
        &self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_comparison_4::<V<Any>, RegisterRepresentation>(
                self, left, right, kind, rep
            ));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return self.reduce_compare_equal::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>(left, right, rep);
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(1);
                }
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::SignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
            return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).comparison(self.undo_float32_to_float64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::cast(left)).base, self.undo_float32_to_float64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::cast(right)).base, kind, RegisterRepresentation::float32());
        }
        if rep.is_word() {
            let rep_w = WordRepresentation::with_rep(rep);
            if matches!(kind, ComparisonOpKind::UnsignedLessThanOrEqual) {
                // 0 <= x  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(left, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(1);
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(1);
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .equal(
                        left,
                        V::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word32_constant_i32(0);
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(left, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .comparison(
                        x.base,
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .comparison(
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).comparison(self.undo_word32_to_word64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(left))).base, self.undo_word32_to_word64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(right))).base, set_signed(kind, false), WordRepresentation::word32().base);
                    } else if ne_value_bool(left_sign_extended.p(), Ptr::to(&mut false))
                        && ne_value_bool(right_sign_extended.p(), Ptr::to(&mut false))
                    {
                        // Both sides were sign-extended, this preserves both signed and
                        // unsigned comparisons.
                        return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).comparison(self.undo_word32_to_word64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(left))).base, self.undo_word32_to_word64_conversion::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_v_word64_word_with_bits(V::cast(right))).base, kind, WordRepresentation::word32().base);
                    }
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_comparison_4::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_shift_2(
        &self,
        mut left: V<Word>,
        right: V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_shift_5::<V<Word>, V<Word32>>(self, left, right, kind, rep));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = self.try_remove_word32_to_word64_conversion(left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, c_unsigned.p(), c_signed.p()) {
            let mut amount: u32 = 0;
            if self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(right), amount.p()) {
                amount = amount & (rep.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .unreachable();
                                return V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => {
                                return V::from_v_word32_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                    )
                                    .word32_constant_i32((c_signed as i32).wrapping_shr(amount)),
                                );
                            }
                            WordRepresentationEnum::Word64 => {
                                return V::from_v_word64_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                    )
                                    .word64_constant_isize(c_signed.wrapping_shr(amount)),
                                );
                            }
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word32_constant((c_unsigned as u32).wrapping_shr(amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word64_constant(c_unsigned.wrapping_shr(amount)),
                            );
                        }
                    },
                    ShiftOpKind::ShiftLeft => {
                        return rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word_constant(c_unsigned.wrapping_shl(amount), rep);
                    }
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word32_constant(rotate_right32(c_unsigned as u32, amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word64_constant(rotate_right64(c_unsigned, amount as usize)),
                            );
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word32_constant(rotate_left32(c_unsigned as u32, amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .word64_constant(rotate_left64(c_unsigned, amount as usize)),
                            );
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if self.matcher.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(right), amount.p())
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
                let mut x = V::<Word>::new();
                if self.matcher.match_constant_shift_shift_op_kind(
                    V::from_v(left),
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
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .shift_right_arithmetic_shift_out_zeros(
                            x,
                            <ConstOrV<Word32, u32>>::new(k.wrapping_sub(l) as u32),
                            rep,
                        );
                    } else if k < l {
                        return rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                if self.matcher.match_constant_right_shift(V::from_v(left), x.p(), rep, k.p()) && k == amount {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .word_bitwise_and(
                        x,
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                let mut x = V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if self.matcher.match_constant_shift_shift_op_kind(
                    V::from_v(left),
                    x.p(),
                    ShiftOpKind::ShiftLeft,
                    rep,
                    left_shift_amount.p(),
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.bit_width() as i32 - 1 && self.is_bit(x) {
                        return rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                let mut x = V::<Word>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if self.matcher.match_constant_shift(
                    V::from_v(left),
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
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
            let mut amount = V::<Word32>::new();
            let mut mask: usize = 0;
            if self.matcher.match_bitwise_and_with_constant::<_, u32>(
                V::from_v_word32_word_with_bits(right),
                amount.p(),
                mask.p(),
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .shift(left, ConstOrV::from_v(amount), kind, rep);
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_shift_5::<V<Word>, V<Word32>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_branch_3(
        &self,
        condition: OpIndex,
        mut if_true: Ptr<Block>,
        mut if_false: Ptr<Block>,
        mut hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let decision = self.match_bool_constant(V::from_op_index(condition));
            if decision.to_bool() {
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .goto(if *decision.deref_mut() { if_true } else { if_false });
                return V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let new_condition = optional_3::<OpIndex>::from_word32(Ptr::to(&mut self.reduce_branch_condition::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_op_index(condition), negated.p())));
            if new_condition.to_bool() {
                if negated {
                    swap_mut(if_true.p(), if_false.p());
                    hint = negate_branch_hint(hint);
                }
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >
                )
                .reduce_branch(V::from_op_index(*new_condition.value_mut()), if_true, if_false, hint);
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_branch_2::<OpIndex>(self, condition, if_true, if_false, hint))
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_2(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(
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
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .deoptimize(frame_state, parameters);
            }
            // `DeoptimizeIf` doesn't produce a value.
            return V::invalid();
        }
        let new_condition = self
            .reduce_branch_condition::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(
                condition,
                negated.p(),
            );
        if new_condition.to_bool() {
            rt::base_after!(
                self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                AssemblerData,
                BranchEliminationReducer<
                    MachineOptimizationReducer<
                        EmitProjectionReducer<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>,
                    >,
                >
            )
            .reduce_deoptimize_if(*new_condition.value_mut(), frame_state, negated, parameters)
        } else {
            V::<None_>::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(
                self,
                condition,
                frame_state,
                negated,
                parameters,
            ))
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if_3(
        &self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *decision.deref_mut() != negated {
                    rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .wasm_trap_eager_frame_state(frame_state, trap_id);
                }
                // `trap_if` doesn't produce a value.
                return V::invalid();
            }
            let new_condition = self.reduce_branch_condition::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(condition, negated.p());
            if new_condition.to_bool() {
                return rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    BranchEliminationReducer<
                        MachineOptimizationReducer<
                            EmitProjectionReducer<
                                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
                            >,
                        >,
                    >
                )
                .reduce_trap_if(*new_condition.value_mut(), frame_state, negated, trap_id);
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_trap_if_2::<V<Word32>, OptionalV<EagerFrameState>>(self, condition, frame_state, negated, trap_id))
    }

    #[inline]
    pub unsafe fn reduce_select_3(
        &self,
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
            let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(cond));
            if decision.to_bool() {
                return *if *decision.deref_mut() { vtrue.p() } else { vfalse.p() };
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_select_3::<V<Word32>, V<Any>, 0>(self, cond, vtrue, vfalse, rep, hint, implem))
    }

    #[inline]
    pub unsafe fn reduce_static_assert_2(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> {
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
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_static_assert_2::<V<Word32>>(self, condition, source))
    }

    #[inline]
    pub unsafe fn reduce_switch_3(
        &self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: Ptr<Block>,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if self.matcher.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(input), value.p()) {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if if_value.value == value {
                        rt::base_after!(
                            self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                        )
                        .goto(if_value.destination);
                        return V::new();
                    }
                }
                rt::base_after!(
                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                )
                .goto(default_case);
                return V::new();
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_switch_word32_3(self, input, cases, default_case, default_hint))
    }

    #[inline]
    pub unsafe fn reduce_store_2(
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
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if stored_rep.size_in_bytes() <= 4 {
                value = self.try_remove_word32_to_word64_conversion(V::from_op_index(value)).base;
            }
            index = OptionalOpIndex::from_op_index(self.reduce_memory_index::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(index.value_or_invalid(), offset.p(), element_scale.p()));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = self.reduce_with_truncation::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_op_index(value), u8::MAX as usize, WordRepresentation::word32()).base;
                }
                3 | 2 => {
                    value = self.reduce_with_truncation::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_op_index(value), u16::MAX as usize, WordRepresentation::word32()).base;
                }
                5 | 4 => {
                    value = self.reduce_with_truncation::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(V::from_op_index(value), u32::MAX as usize, WordRepresentation::word32()).base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.valid() && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627841>::VALUE }>(V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*self.matcher).cast::<WordBinopOp>(V::from_op_index(base_idx));
                base_idx = base.left().base;
                index = OptionalOpIndex::from_op_index(base.right().base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).store_optional_op_index_atomic_memory_order(base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::invalid();
            }
            return V::from_op_index(UniformReducerAdapter::<
                AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer,
            >::reduce_store_2(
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
            ));
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_store_2(self, base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag))
    }

    #[inline]
    pub unsafe fn reduce_load_2(
        &self,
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
                index = OptionalOpIndex::from_op_index(self.reduce_memory_index::<AssemblerBranchEliminationReducerMachineOptimizationReducer, List1ReducerBase>(index.value_or_invalid(), offset.p(), element_scale.p()));
                if !kind.tagged_base_bit() && !index.valid() {
                    let mut left = V::<Word64>::new();
                    let mut right = V::<Word64>::new();
                    if self.matcher.match_word_add::<_, ValueMatch<Word64, usize>>(
                        V::from_op_index(base_idx),
                        left.p(),
                        right.p(),
                        WordRepresentation::word_ptr(),
                    ) && self.try_adjust_offset(
                        offset.p(),
                        self.matcher.get(V::from_v_word64_word_with_bits(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base_bit() && !kind.is_atomic() && !index.valid() {
                let base =
                    self.matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(base_idx));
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
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                                )
                                .heap_constant(Ptr::to(&mut map.arrow()).arrow().object())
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
                                    self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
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
            if !index.valid() && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627841>::VALUE }>(V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*self.matcher).cast::<WordBinopOp>(V::from_op_index(base_idx));
                base_idx = base.left().base;
                index = OptionalOpIndex::from_op_index(base.right().base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return rt::base_after!(self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer).load_optional_op_index_register_representation(base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_load_2(self, base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
        }
        UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_load_2(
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

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerBranchEliminationReducerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceBranchEliminationReducerMachineOptimizationReducer>::reduce_simd256_extract128_lane_3::<V<Simd256>>(self, input, lane))
    }
}

impl MachineOptimizationReducer<EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>> {
    #[inline]
    pub unsafe fn construct(&self) {
        EmitProjectionReducer::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::construct(self);
        self.m().broker = self.asm::<AssemblerMachineOptimizationReducer>().data().broker();
        self.m().matcher = rt::base_after!(
            self.asm::<AssemblerMachineOptimizationReducer>(),
            AssemblerData,
            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
        )
        .matcher();
        self.m().ensure_deterministic_nan = self.asm::<AssemblerMachineOptimizationReducer>().data().is_wasm();
    }

    #[inline]
    pub unsafe fn reduce_change_2(
        &self,
        mut input: V<Untagged>,
        kind: ChangeOpKind,
        assumption: ChangeOpAssumption,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
    ) -> V<Untagged> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_change_4::<
                    V<Untagged>,
                    RegisterRepresentation,
                    RegisterRepresentation,
                    0,
                >(self, input, kind, assumption, from, to),
            );
        }
        if eq(from.base, WordRepresentation::word32().base.base) {
            input = V::<Untagged>::from_v(
                self.try_remove_word32_to_word64_conversion(V::from_v_word64_word_with_bits(V::cast(input))),
            );
        }
        let mut value: usize = 0;
        if from.is_word()
            && self.matcher.match_integral_word_constant_usize(
                V::from_v_untagged(input),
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
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word64_constant_isize(value as i32 as isize),
                    );
                }
                138 => {
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word64_constant(value as u32 as usize),
                    );
                }
                269 => {
                    return V::from_v_float32(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float32_constant(Float32::from_bits(value as u32)),
                    );
                }
                413 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float64_constant(Float64::from_bits(value)),
                    );
                }
                390 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float64_constant_f64(value as i32 as f64),
                    );
                }
                406 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float64_constant_f64(value as isize as f64),
                    );
                }
                391 => {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float64_constant_f64(value as u32 as f64),
                    );
                }
                28 => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant(value as u32),
                    );
                }
                _ => {}
            }
        }
        let mut value = Float32::new();
        if eq(from.base, RegisterRepresentation::float32().base)
            && self.matcher.match_float32_constant_float32(V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float64_constant_f64(value.get_scalar() as f64),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant(value.get_bits()),
                );
            }
        }
        let mut value = Float64::new();
        if eq(from.base, RegisterRepresentation::float64().base)
            && self.matcher.match_float64_constant_float64(V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float32().base) {
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float32_constant_f32(double_to_float32_no_inline(value.get_scalar())),
                );
            }
            if matches!(kind, ChangeOpKind::Bitcast) && eq(to.base, WordRepresentation::word64().base.base) {
                return V::from_v_word64_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word64_constant_isize(result),
                    );
                }
                if eq(to.base, WordRepresentation::word32().base.base) {
                    let mut result: i32 = i32::MIN;
                    if truncated >= i32::MIN as f64 && truncated <= i32::MAX as f64 {
                        result = rt::f64_to_i32(truncated);
                    }
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant_i32(result),
                    );
                }
            }
            if matches!(kind, ChangeOpKind::JSFloatTruncate) && eq(to.base, WordRepresentation::word32().base.base) {
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant_i32(double_to_int32_no_inline(value.get_scalar())),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractHighHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant((value.get_bits() >> 32) as u32),
                );
            }
            if matches!(kind, ChangeOpKind::ExtractLowHalf) {
                // DCHECK_EQ(to, RegisterRepresentation::word32());
                return V::from_v_word32_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant(value.get_bits() as u32),
                );
            }
        }
        let mut value = 0.0f32;
        if eq(from.base, RegisterRepresentation::float32().base)
            && self.matcher.match_float32_constant(V::from_v_untagged(input), value.p())
        {
            if matches!(kind, ChangeOpKind::FloatConversion) && eq(to.base, RegisterRepresentation::float64().base) {
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float64_constant_f64(value as f64),
                );
            }
        }
        let input_op = self.matcher.get(V::from_v_untagged(input));
        let change_op = input_op.try_cast::<ChangeOp, { OperationT::<ChangeOp>::OPCODE as u8 }>();
        if !change_op.is_null() {
            if eq(change_op.from.base, to.base)
                && eq(change_op.to.base, from.base)
                && change_op.is_reversible_by(kind, SIGNALLING_NAN_POSSIBLE)
            {
                return change_op.input::<Untagged>();
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_change_4::<
                V<Untagged>,
                RegisterRepresentation,
                RegisterRepresentation,
                0,
            >(self, input, kind, assumption, from, to),
        )
    }

    #[inline]
    pub unsafe fn reduce_bitcast_word32_pair_to_float64_2(
        &self,
        hi_word32: V<Word32>,
        lo_word32: V<Word32>,
    ) -> V<index::Float64> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(self, hi_word32, lo_word32));
        }
        let mut lo: u32 = 0;
        let mut hi: u32 = 0;
        if self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(hi_word32), hi.p())
            && self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(lo_word32), lo.p())
        {
            return rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
            )
            .float64_constant_f64(bit_cast::<f64, _>(Ptr::to(&mut (((hi as usize) << 32) | lo as usize))));
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_bitcast_word32_pair_to_float64_2::<V<Word32>>(self, hi_word32, lo_word32))
    }

    #[inline]
    pub unsafe fn reduce_tagged_bitcast_2(
        &self,
        input: V<Any>,
        from: RegisterRepresentation,
        to: RegisterRepresentation,
        kind: TaggedBitcastOpKind,
    ) -> V<Any> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_tagged_bitcast_2::<V<Any>>(self, input, from, to, kind));
        }
        // A Tagged -> Untagged -> Tagged sequence can be short-cut.
        // An Untagged -> Tagged -> Untagged sequence however cannot be removed,
        // because the GC might have modified the pointer.
        let input_bitcast = self.matcher.try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
            V::<AnyOrNone>::from_v_any(input),
        );
        if !input_bitcast.is_null() {
            if eq_register_representation(
                all_of::new(input_bitcast.to.p(), from.p()),
                RegisterRepresentation::word_ptr(),
            ) && eq_register_representation(
                all_of::new(input_bitcast.from.p(), to.p()),
                RegisterRepresentation::tagged(),
            ) {
                return V::from_op_index(input_bitcast.input());
            }
        }
        // An Untagged -> Smi -> Untagged sequence can be short-cut.
        let input_bitcast = self.matcher.try_cast::<TaggedBitcastOp, { OperationT::<TaggedBitcastOp>::OPCODE as u8 }>(
            V::<AnyOrNone>::from_v_any(input),
        );
        if !input_bitcast.is_null()
            && to.is_word()
            && (matches!(kind, TaggedBitcastOpKind::Smi) || matches!(input_bitcast.kind, TaggedBitcastOpKind::Smi))
        {
            if eq(input_bitcast.from.base, to.base) {
                return V::from_op_index(input_bitcast.input());
            }
            if eq(input_bitcast.from.base, RegisterRepresentation::word32().base) {
                // DCHECK_EQ(to, RegisterRepresentation::word64());
                return V::from_v_word64_word_with_bits(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .change_uint32_to_uint64(ConstOrV::from_op_index(input_bitcast.input())),
                );
            }
            // DCHECK(input_bitcast->from == RegisterRepresentation::word64() && to == RegisterRepresentation::word32());
            return V::from_v_word32_word_with_bits(
                rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .truncate_word64_to_word32(ConstOrV::from_op_index(input_bitcast.input())),
            );
        }
        // Try to constant-fold tagged_bitcast from Word Constant to Word.
        if to.is_word() {
            let cst =
                self.matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(input));
            if !cst.is_null() {
                if matches!(cst.kind, ConstantOpKind::Word32 | ConstantOpKind::Word64) {
                    if eq(to.base, RegisterRepresentation::word64().base) {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word64_constant(cst.integral()),
                        );
                    } else {
                        // DCHECK_EQ(to, RegisterRepresentation::word32());
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word32_constant(cst.integral() as u32),
                        );
                    }
                }
            }
        }
        let cst = self.matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::<AnyOrNone>::from_v_any(input));
        if !cst.is_null() {
            // Try to constant-fold Word constant -> Tagged (Smi).
            if cst.is_integral() && eq(to.base, RegisterRepresentation::tagged().base) {
                // Any Tagged value that has the Smi Tag is a Smi, regardless of its
                // value, so there is no need to check that {cst} is in Smi range.
                if has_smi_tag!(cst.integral() as u32) {
                    return V::from_v_smi(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .smi_constant(TaggedSmi::with_ptr(cst.integral())),
                    );
                }
            }
            // Try to constant-fold Smi -> Untagged.
            if matches!(cst.kind, ConstantOpKind::Smi) {
                if eq(to.base, RegisterRepresentation::word32().base) {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant(cst.smi().ptr() as u32),
                    );
                } else if eq(to.base, RegisterRepresentation::word64().base) {
                    return V::from_v_word64_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word64_constant(cst.smi().ptr()),
                    );
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_tagged_bitcast_2::<V<Any>>(self, input, from, to, kind))
    }

    #[inline]
    pub unsafe fn reduce_float_unary_2(
        &self,
        input: V<Float>,
        kind: FloatUnaryOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_unary_2::<V<Float>>(self, input, kind, rep));
        }
        let mut f32_k = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && self.matcher.match_float32_constant(V::from_v_float(input), f32_k.p())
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
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float32_constant_f32(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
        } else {
            let mut f64_k = 0.0f64;
            if eq(rep.base.base, FloatRepresentation::float64().base.base)
                && self.matcher.match_float64_constant(V::from_v_float(input), f64_k.p())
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
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float64_constant_f64(result),
                    );
                }
                if !self.ensure_deterministic_nan {
                    return V::from_v_float64(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float64_constant_f64(f64::NAN),
                    );
                }
            }
        }
        if matches!(kind, FloatUnaryOpKind::SilenceNaN) && self.is_never_signalling_nan(input) {
            return input;
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_unary_2::<
                V<Float>,
            >(self, input, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_word_unary_2(
        &self,
        mut input: V<Word>,
        kind: WordUnaryOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_unary_2::<V<Word>>(self, input, kind, rep));
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            input = self.try_remove_word32_to_word64_conversion(input);
        }
        let mut w32_k: u32 = 0;
        if eq(rep.base.base, WordRepresentation::word32().base.base)
            && self.matcher.match_integral_word32_constant(V::from_v(input), w32_k.p())
        {
            match kind {
                WordUnaryOpKind::ReverseBytes => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant(reverse_bytes_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::CountLeadingZeros => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant(count_leading_zeros_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::CountTrailingZeros => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant(count_trailing_zeros_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::PopCount => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant(count_population_u32(w32_k)),
                    );
                }
                WordUnaryOpKind::SignExtend8 => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant_i32(w32_k as i8 as i32),
                    );
                }
                WordUnaryOpKind::SignExtend16 => {
                    return V::from_v_word32_word_with_bits(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant_i32(w32_k as i16 as i32),
                    );
                }
            }
        } else {
            let mut w64_k: usize = 0;
            if eq(rep.base.base, WordRepresentation::word64().base.base)
                && self.matcher.match_integral_word64_constant(V::from_v(input), w64_k.p())
            {
                match kind {
                    WordUnaryOpKind::ReverseBytes => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word64_constant(reverse_bytes_usize(w64_k)),
                        );
                    }
                    WordUnaryOpKind::CountLeadingZeros => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word64_constant(count_leading_zeros_usize(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::CountTrailingZeros => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word64_constant(count_trailing_zeros(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::PopCount => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word64_constant(count_population_usize(w64_k) as usize),
                        );
                    }
                    WordUnaryOpKind::SignExtend8 => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word64_constant_isize(w64_k as i8 as isize),
                        );
                    }
                    WordUnaryOpKind::SignExtend16 => {
                        return V::from_v_word64_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word64_constant_isize(w64_k as i16 as isize),
                        );
                    }
                }
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_unary_2::<
                V<Word>,
            >(self, input, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_float_binop_2(
        &self,
        lhs: V<Float>,
        rhs: V<Float>,
        kind: FloatBinopOpKind,
        rep: FloatRepresentation,
    ) -> V<Float> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_binop_2::<V<Float>>(self, lhs, rhs, kind, rep));
        }
        // Place constant on the right for commutative operators.
        if FloatBinopOp::is_commutative(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_float(lhs))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_float(rhs))
            && !self.ensure_deterministic_nan
        {
            return self.reduce_float_binop_2(rhs, lhs, kind, rep);
        }
        // constant folding
        let mut _1 = 0.0f32;
        let mut _2 = 0.0f32;
        if eq(rep.base.base, FloatRepresentation::float32().base.base)
            && self.matcher.match_float32_constant(V::from_v_float(lhs), _1.p())
            && self.matcher.match_float32_constant(V::from_v_float(rhs), _2.p())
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
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float32_constant_f32(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
        }
        let mut _1 = 0.0f64;
        let mut _2 = 0.0f64;
        if eq(rep.base.base, FloatRepresentation::float64().base.base)
            && self.matcher.match_float64_constant(V::from_v_float(lhs), _1.p())
            && self.matcher.match_float64_constant(V::from_v_float(rhs), _2.p())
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
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float64_constant_f64(result),
                );
            }
            if !self.ensure_deterministic_nan {
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
            if (self.matcher.match_float32_constant_float32(V::from_v_float(lhs), nan.p())
                && nan.is_nan()
                && !matches!(kind, FloatBinopOpKind::Power))
                || (self.matcher.match_float32_constant_float32(V::from_v_float(rhs), nan.p()) && nan.is_nan())
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float32(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float32_constant_f32(f32::NAN),
                );
            }
            // Same for float64.
            let mut nan = Float64::new();
            if (self.matcher.match_float64_constant_float64(V::from_v_float(lhs), nan.p())
                && nan.is_nan()
                && !matches!(kind, FloatBinopOpKind::Power))
                || (self.matcher.match_float64_constant_float64(V::from_v_float(rhs), nan.p()) && nan.is_nan())
            {
                // Return a quiet NaN since Wasm operations could have signalling NaN as
                // input but not as output.
                return V::from_v_float64(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float64_constant_f64(f64::NAN),
                );
            }
        }
        if self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v_float(rhs)) {
            if matches!(kind, FloatBinopOpKind::Mul) {
                // lhs * 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs * 2  =>  lhs + lhs
                if self.matcher.match_float_f64(V::from_v_float(rhs), 2.0) {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float_add(lhs, lhs, rep);
                }
                // lhs * -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), -1.0) {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float_negate(lhs, rep);
                }
            }
            if matches!(kind, FloatBinopOpKind::Div) {
                // lhs / 1  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), 1.0) {
                    return lhs;
                }
                // lhs / -1  =>  -lhs
                // Note: float_negate does not set the quiet bit so we cannot use this if
                // signalling nans can happen.
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), -1.0) {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float_negate(lhs, rep);
                }
                // All reciprocals of non-denormal powers of two can be represented
                // exactly, so division by power of two can be reduced to
                // multiplication by reciprocal, with the same result.
                // x / k  =>  x * (1 / k)
                if eq(rep.base.base, FloatRepresentation::float32().base.base) {
                    let mut k = 0.0f32;
                    if self.matcher.match_float32_constant(V::from_v_float(rhs), k.p())
                        && isnormal(k)
                        && k != 0.0
                        && isfinite(k)
                        && is_power_of_two_usize(Double::new(k as f64).significand())
                    {
                        let recip: f32 = 1.0 / k;
                        if isnormal(recip) {
                            return rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .float_mul(
                                lhs,
                                V::from_op_index(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                    if self.matcher.match_float64_constant(V::from_v_float(rhs), k.p())
                        && isnormal_f64(k)
                        && k != 0.0
                        && isfinite_f64(k)
                        && is_power_of_two_usize(Double::new(k).significand())
                    {
                        let recip: f64 = 1.0 / k;
                        if isnormal_f64(recip) {
                            return rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .float_mul(
                                lhs,
                                V::from_op_index(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                if self.matcher.match_float_f64(V::from_v_float(rhs), 0.0) {
                    return V::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float_constant(f64::NAN, rep),
                    );
                }
            }
            if matches!(kind, FloatBinopOpKind::Sub) {
                // lhs - +0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), 0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Add) {
                // lhs + -0.0  =>  lhs
                if !SIGNALLING_NAN_POSSIBLE && self.matcher.match_float_f64(V::from_v_float(rhs), -0.0) {
                    return lhs;
                }
            }
            if matches!(kind, FloatBinopOpKind::Power) {
                if self.matcher.match_float_f64(V::from_v_float(rhs), 0.0)
                    || self.matcher.match_float_f64(V::from_v_float(rhs), -0.0)
                {
                    // lhs ** 0  ==>  1
                    return V::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .float_constant(1.0, rep),
                    );
                }
                if self.matcher.match_float_f64(V::from_v_float(rhs), 2.0) {
                    // lhs ** 2  ==>  lhs * lhs
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .float_mul(lhs, lhs, rep);
                }
                if self.matcher.match_float_f64(V::from_v_float(rhs), 0.5) {
                    // lhs ** 0.5  ==>  sqrt(lhs)
                    // (unless if lhs is -infinity)
                    let result = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        VariableReducer<
                            MachineOptimizationReducer<
                                EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                            >,
                        >
                    )
                    .new_loop_invariant_variable(rep.base.base);
                    {
                        let mut state = rt::room!(ControlFlowHelperIfStateMachineOptimizationReducerGraphVisitor);
                        if rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .control_flow_helper_bind_if(
                            ConditionWithHint::new_op_index(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .float_less_than_or_equal(
                                    lhs.base,
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .float_constant(-f64::INFINITY, rep),
                                    rep.base,
                                ),
                                BranchHint::False,
                            ),
                            state.p(),
                        ) {
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                VariableReducer<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                                        >,
                                    >,
                                >
                            )
                            .set_variable_assembler_machine_optimization_reducer(
                                result,
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .float_constant(f64::INFINITY, rep),
                            );
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .control_flow_helper_finish_if_block(state.p());
                        }
                        if rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .control_flow_helper_bind_else(state.p())
                        {
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                VariableReducer<
                                    MachineOptimizationReducer<
                                        EmitProjectionReducer<
                                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor,
                                        >,
                                    >,
                                >
                            )
                            .set_variable_assembler_machine_optimization_reducer(
                                result,
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .float_sqrt(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .float_add(
                                        lhs,
                                        V::from_op_index(
                                            rt::base_after!(
                                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                                AssemblerData,
                                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                            )
                                            .float_constant(0.0, rep),
                                        ),
                                        rep,
                                    ),
                                    rep,
                                )
                                .base,
                            );
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .control_flow_helper_finish_if_block(state.p());
                        }
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .control_flow_helper_end_if(state.p());
                    }
                    return V::from_op_index(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            VariableReducer<
                                MachineOptimizationReducer<
                                    EmitProjectionReducer<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>,
                                >,
                            >
                        )
                        .get_variable(result),
                    );
                }
            }
        }
        if !SIGNALLING_NAN_POSSIBLE
            && matches!(kind, FloatBinopOpKind::Sub)
            && self.matcher.match_float_f64(V::from_v_float(lhs), -0.0)
        {
            // -0.0 - round_down(-0.0 - y) => round_up(y)
            let mut a = V::<Float>::new();
            let mut b = V::<Float>::new();
            let mut c = V::<Float>::new();
            if FloatUnaryOp::is_supported(FloatUnaryOpKind::RoundUp, rep)
                && self.matcher.match_float_round_down(V::from_v_float(rhs), a.p(), rep)
                && self.matcher.match_float_sub(V::from_v_float(a), b.p(), c.p(), rep)
                && self.matcher.match_float_f64(V::from_v_float(b), -0.0)
            {
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .float_round_up(c, rep);
            }
            // -0.0 - rhs  =>  -rhs
            return rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
            )
            .float_negate(rhs, rep);
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_float_binop_2::<
                V<Float>,
            >(self, lhs, rhs, kind, rep),
        )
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
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_binop_4::<V<Word>>(self, left, right, kind, rep));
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(_1.wrapping_add(_2), rep);
                }
                WordBinopOpKind::Mul => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(_1.wrapping_mul(_2), rep);
                }
                WordBinopOpKind::BitwiseAnd => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(_1 & _2, rep);
                }
                WordBinopOpKind::BitwiseOr => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(_1 | _2, rep);
                }
                WordBinopOpKind::BitwiseXor => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(_1 ^ _2, rep);
                }
                WordBinopOpKind::Sub => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(_1.wrapping_sub(_2), rep);
                }
                WordBinopOpKind::SignedMulOverflownBits => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(
                        if is_64 { unsigned_div64(_1, _2) } else { unsigned_div32(_1 as u32, _2 as u32) as usize },
                        rep,
                    );
                }
                WordBinopOpKind::SignedMod => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                self.asm::<AssemblerMachineOptimizationReducer>().output_graph(),
                right,
            );
            if right_bitfield.to_bool() {
                let left_bitfield = BitfieldCheck::detect(
                    self.matcher,
                    self.asm::<AssemblerMachineOptimizationReducer>().output_graph(),
                    left,
                );
                if left_bitfield.to_bool() {
                    let combined_bitfield = left_bitfield.arrow_mut().try_combine(*right_bitfield.deref_mut_2());
                    if combined_bitfield.to_bool() {
                        let mut source = combined_bitfield.arrow_mut().source;
                        if combined_bitfield.arrow_mut().truncate_from_64_bit {
                            source = V::<Word>::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .truncate_word64_to_word32(ConstOrV::from_v(V::<Word64>::cast(source))),
                            );
                        }
                        return V::from_v_word32_word_with_bits(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word32_equal(
                                ConstOrV::from_v(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_bitwise_or(x, right, rep);
                    }
                }
                WordBinopOpKind::Mul => {
                    // left * 0  =>  0
                    if right_value == 0 {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word_constant(0, rep),
                            left,
                            rep,
                        );
                    }
                    // left * 2^k  =>  left << k
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            V::<Word>::from_v_word32_word_with_bits(
                                self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducer, List1>(
                                    left,
                                ),
                            )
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
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word_constant(1, rep);
                        } else if self.asm::<AssemblerMachineOptimizationReducer>().get(left.base).is_op_mask_t::<{
                            OP_MASK_T_MASK_1095216660735
                        }, {
                            OpMaskT::<ConstantOp, 0xff000000ff, 17179869267>::VALUE
                        }>(
                        ) {
                            return rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            return V::from_v_word64_word_with_bits(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor).change_uint32_to_uint64(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor).word32_bitwise_and(ConstOrV::from_v(rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor).word32_shift_right_logical(ConstOrV::from_v(self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducer, List1>(x)), <ConstOrV<Word32, u32>>::new(shift as u32))), <ConstOrV<Word32, u32>>::new(right_value as u32)))));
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
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .word_bitwise_and(x, right, rep),
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word_add(
                                    x,
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word_add(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                    return self.reduce_signed_div::<AssemblerMachineOptimizationReducer, List1>(
                        left,
                        right_value_signed,
                        rep,
                    );
                }
                WordBinopOpKind::UnsignedDiv => {
                    return self.reduce_unsigned_div::<AssemblerMachineOptimizationReducer, List1>(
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .shift_right_logical(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word_bitwise_and(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word_add(left, m, rep),
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_mul(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_constant(0, rep);
                    }
                    // x % 2^n => x & (2^n - 1)
                    if is_power_of_two_usize(right_value) {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_bitwise_and(
                            left,
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .word_constant(right_value.wrapping_sub(1), rep),
                            rep,
                        );
                    }
                    // The `uint_div` with a constant right-hand side will be turned into a
                    // multiplication, avoiding the expensive integer division.
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_sub(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_mul(
                            right,
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .word_sub(y, x, rep);
            }
            // x + (0 - y) => x - y
            if self.matcher.match_word_sub::<_, ValueMatchWord>(V::from_v(right), zero.p(), y.p(), rep)
                && self.matcher.match_zero(V::from_v(zero))
            {
                x = left;
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                self.asm::<AssemblerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(0, rep);
                }
                // x / x  =>  x != 0
                WordBinopOpKind::SignedDiv | WordBinopOpKind::UnsignedDiv => {
                    let mut zero = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_constant(0, rep);
                    let result = rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_equal(
                        ConstOrV::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                            )
                            .equal(V::from_v(left), V::from_v(zero), rep.base),
                        ),
                        <ConstOrV<Word32, u32>>::new(0),
                    );
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .zero_extend_word32_to_rep(result, rep);
                }
                WordBinopOpKind::Add
                | WordBinopOpKind::Mul
                | WordBinopOpKind::SignedMulOverflownBits
                | WordBinopOpKind::UnsignedMulOverflownBits => {}
            }
        }
        let ror = self.try_reduce_to_ror::<AssemblerMachineOptimizationReducer, List1>(left, right, kind, rep);
        if ror.to_bool() {
            return *ror.deref_mut_2();
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word_binop_4::<
                V<Word>,
            >(self, left, right, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_overflow_checked_binop_2(
        &self,
        mut left: V<Word>,
        mut right: V<Word>,
        kind: OverflowCheckedBinopOpKind,
        rep: WordRepresentation,
    ) -> V<Tuple<Word, Word32>> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_overflow_checked_binop_2::<V<Word>>(self, left, right, kind, rep));
        }
        if OverflowCheckedBinopOp::is_commutative(kind)
            && self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(left))
            && !self.matcher.is::<{ OPERATION_T_OPCODE as u8 }>(V::from_v(right))
        {
            return self.reduce_overflow_checked_binop_2(right, left, kind, rep);
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = self.try_remove_word32_to_word64_conversion(left);
            right = self.try_remove_word32_to_word64_conversion(right);
        }
        // constant folding
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            let mut _1: i32 = 0;
            let mut _2: i32 = 0;
            if self.matcher.match_integral_word32_constant_i32(V::from_v(left), _1.p())
                && self.matcher.match_integral_word32_constant_i32(V::from_v(right), _2.p())
            {
                let mut res: i32 = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow32(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow32(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow32(_1, _2, res.p()),
                };
                return V::from_v_word32_pair(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .make_tuple_indices(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant_i32(res),
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant_i32(overflow as i32),
                    ),
                );
            }
        } else {
            // DCHECK_EQ(rep, WordRepresentation::word64());
            let mut _1: isize = 0;
            let mut _2: isize = 0;
            if self.matcher.match_integral_word64_constant_isize(V::from_v(left), _1.p())
                && self.matcher.match_integral_word64_constant_isize(V::from_v(right), _2.p())
            {
                let mut res: isize = 0;
                let overflow: bool = match kind {
                    OverflowCheckedBinopOpKind::SignedAdd => signed_add_overflow64(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedMul => signed_mul_overflow64(_1, _2, res.p()),
                    OverflowCheckedBinopOpKind::SignedSub => signed_sub_overflow64(_1, _2, res.p()),
                };
                return V::from_v_word64_tuple(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .make_tuple_indices(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word64_constant_isize(res),
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
        ) && self.matcher.match_zero(V::from_v(right))
        {
            return rt::base_after!(
                self.asm::<AssemblerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
            )
            .make_tuple_indices(
                left,
                rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .word32_constant_i32(0),
            );
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedMul) {
            let mut k: isize = 0;
            if self.matcher.match_integral_word_constant(V::from_v(right), rep, k.p()) {
                // left * 0  =>  (0, false)
                if k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .make_tuple_indices(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_constant(0, rep),
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant_i32(false as i32),
                    );
                }
                // left * 1  =>  (left, false)
                if k == 1 {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .make_tuple_indices(
                        left,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word32_constant_i32(false as i32),
                    );
                }
                // left * -1  =>  0 - left
                if k == -1 {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .int_sub_check_overflow(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_constant(0, rep),
                        left,
                        rep,
                    );
                }
                // left * 2  =>  left + left
                if k == 2 {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .int_add_check_overflow(left, left, rep);
                }
            }
        }
        if matches!(kind, OverflowCheckedBinopOpKind::SignedAdd) && left.eq(right.base) {
            let mut amount: u16 = 0;
            // untag_smi(x) + untag_smi(x)  =>  (x, false)
            // (where untag_smi(x) = x >> 1   with a ShiftOutZeros shift)
            let mut x = V::<Word32>::new();
            if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(
                V::from_v(left),
                x.p(),
                WordRepresentation::word32(),
                amount.p(),
            ) && amount == 1
            {
                return V::from_v_word32_pair(
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .make_tuple_indices(
                        x,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
            let mut t1 = V::<Word32>::new();
            let mut tk = V::<Word32>::new();
            if self.matcher.match_word_binop(
                V::from_v(left),
                ValueMatch::<Word32, u32>::new(t1.p()),
                ValueMatch::<Word32, u32>::new(tk.p()),
                OptionMatch::from_ptr(bitwise_op_kind.p()),
                OptionMatch::from_value(WordRepresentation::word32()),
            ) {
                let mut x = V::<Word32>::new();
                if self.matcher.match_constant_shift_right_arithmetic_shift_out_zeros(
                    V::from_v_word32_word_with_bits(t1),
                    x.p(),
                    WordRepresentation::word32(),
                    amount.p(),
                ) && amount == 1
                {
                    let mut k: i32 = 0;
                    if self.matcher.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(tk), k.p()) {
                        match bitwise_op_kind {
                            WordBinopOpKind::BitwiseAnd | WordBinopOpKind::BitwiseOr | WordBinopOpKind::BitwiseXor => {
                                // If the topmost two bits are not identical then retagging
                                // the smi could cause an overflow, so we do not optimize that
                                // here.
                                if ((k >> 31) & 1) == ((k >> 30) & 1) {
                                    return rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .make_tuple_indices(
                                        rt::base_after!(
                                            self.asm::<AssemblerMachineOptimizationReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                        )
                                        .word_binop(
                                            V::from_v_word32_word_with_bits(x),
                                            V::from_v_word32_word_with_bits(
                                                rt::base_after!(
                                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                                    AssemblerData,
                                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                                )
                                                .word32_constant_i32(k << 1),
                                            ),
                                            bitwise_op_kind,
                                            WordRepresentation::word32(),
                                        ),
                                        rt::base_after!(
                                            self.asm::<AssemblerMachineOptimizationReducer>(),
                                            AssemblerData,
                                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_overflow_checked_binop_2::<V<Word>>(self, left, right, kind, rep))
    }

    #[inline]
    pub unsafe fn reduce_word64_add_sub128_binop_2(
        &self,
        al: V<Word64>,
        ah: V<Word64>,
        bl: V<Word64>,
        bh: V<Word64>,
        kind: Word64AddSub128BinopOpKind,
    ) -> V<Word64Pair> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word64_add_sub128_binop_2::<V<Word64>>(self, al, ah, bl, bh, kind));
        }
        if matches!(kind, Word64AddSub128BinopOpKind::Add) {
            // add128(add128(x, 0, y, 0), z, 0) -> add3(x, y, z)
            let nested = self.try_match_add3(al, ah, bh);
            if !nested.is_null() {
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .word64_add3(nested.left_low(), nested.right_low(), bl);
            }
            // add128(x, 0, add128(y, 0, z, 0)) -> add3(x, y, z)
            let nested = self.try_match_add3(bl, bh, ah);
            if !nested.is_null() {
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .word64_add3(al, nested.left_low(), nested.right_low());
            }
        }
        // TODO(ryandiaz): sub128(sub128(x, 0, y, 0), z, 0) -> sub2(x, y, z)
        // TODO(ryandiaz): sub128(x, 0, add128(y, 0, z, 0)) -> sub2(x, y, z)
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_word64_add_sub128_binop_2::<V<Word64>>(self, al, ah, bl, bh, kind))
    }

    #[inline]
    pub unsafe fn reduce_comparison_2(
        &self,
        mut left: V<Any>,
        mut right: V<Any>,
        kind: ComparisonOpKind,
        rep: RegisterRepresentation,
    ) -> V<Word32> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_comparison_4::<V<Any>, RegisterRepresentation>(self, left, right, kind, rep));
        }
        if matches!(kind, ComparisonOpKind::Equal) {
            return self.reduce_compare_equal::<AssemblerMachineOptimizationReducer, List1, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>(left, right, rep);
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant_i32(1);
                }
                ComparisonOpKind::UnsignedLessThan | ComparisonOpKind::SignedLessThan => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::SignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .word32_constant_i32((_1 < _2) as i32);
                                }
                                ComparisonOpKind::UnsignedLessThanOrEqual => {
                                    return rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word32_constant_i32((_1 < _2) as i32);
                            }
                            ComparisonOpKind::SignedLessThanOrEqual => {
                                return rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                self.asm::<AssemblerMachineOptimizationReducer>(),
                AssemblerData,
                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
            )
            .comparison(
                self.undo_float32_to_float64_conversion::<AssemblerMachineOptimizationReducer, List1>(V::cast(left))
                    .base,
                self.undo_float32_to_float64_conversion::<AssemblerMachineOptimizationReducer, List1>(V::cast(right))
                    .base,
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant_i32(1);
                }
                // x <= MaxUint  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant_i32(1);
                }
                // x <= 0  =>  x == 0
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(right, rep_w, k.p(), Ptr::null()) && k == 0 {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .equal(
                        left,
                        V::from_v(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word32_constant_i32(0);
                }
                // MaxUint < x  =>  true
                let mut k: usize = 0;
                if self.matcher.match_integral_word_constant_usize(left, rep_w, k.p(), Ptr::null())
                    && k == rep.max_unsigned_value()
                {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .comparison(
                        x.base,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .comparison(
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .comparison(
                            self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducer, List1>(
                                V::from_v_word64_word_with_bits(V::cast(left)),
                            )
                            .base,
                            self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducer, List1>(
                                V::from_v_word64_word_with_bits(V::cast(right)),
                            )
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .comparison(
                            self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducer, List1>(
                                V::from_v_word64_word_with_bits(V::cast(left)),
                            )
                            .base,
                            self.undo_word32_to_word64_conversion::<AssemblerMachineOptimizationReducer, List1>(
                                V::from_v_word64_word_with_bits(V::cast(right)),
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
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_comparison_4::<
                V<Any>,
                RegisterRepresentation,
            >(self, left, right, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_shift_2(
        &self,
        mut left: V<Word>,
        right: V<Word32>,
        kind: ShiftOpKind,
        rep: WordRepresentation,
    ) -> V<Word> {
        if should_skip_optimization_step() {
            return V::from_op_index(
                UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_shift_5::<
                    V<Word>,
                    V<Word32>,
                >(self, left, right, kind, rep),
            );
        }
        if eq(rep.base.base, WordRepresentation::word32().base.base) {
            left = self.try_remove_word32_to_word64_conversion(left);
        }
        let mut c_unsigned: usize = 0;
        let mut c_signed: isize = 0;
        if self.matcher.match_integral_word_constant_usize(V::from_v(left), rep, c_unsigned.p(), c_signed.p()) {
            let mut amount: u32 = 0;
            if self.matcher.match_integral_word32_constant(V::from_v_word32_word_with_bits(right), amount.p()) {
                amount = amount & (rep.bit_width() as u32).wrapping_sub(1);
                match kind {
                    ShiftOpKind::ShiftRightArithmeticShiftOutZeros | ShiftOpKind::ShiftRightArithmetic => {
                        if kind == ShiftOpKind::ShiftRightArithmeticShiftOutZeros {
                            if count_trailing_zeros_isize(c_signed) < amount {
                                // This assumes that we never hoist operations to before their
                                // original place in the control flow.
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .unreachable();
                                return V::invalid();
                            }
                        }
                        match rep.value() {
                            WordRepresentationEnum::Word32 => {
                                return V::from_v_word32_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .word32_constant_i32((c_signed as i32).wrapping_shr(amount)),
                                );
                            }
                            WordRepresentationEnum::Word64 => {
                                return V::from_v_word64_word_with_bits(
                                    rt::base_after!(
                                        self.asm::<AssemblerMachineOptimizationReducer>(),
                                        AssemblerData,
                                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                    )
                                    .word64_constant_isize(c_signed.wrapping_shr(amount)),
                                );
                            }
                        }
                    }
                    ShiftOpKind::ShiftRightLogical => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word32_constant((c_unsigned as u32).wrapping_shr(amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word64_constant(c_unsigned.wrapping_shr(amount)),
                            );
                        }
                    },
                    ShiftOpKind::ShiftLeft => {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_constant(c_unsigned.wrapping_shl(amount), rep);
                    }
                    ShiftOpKind::RotateRight => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word32_constant(rotate_right32(c_unsigned as u32, amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word64_constant(rotate_right64(c_unsigned, amount as usize)),
                            );
                        }
                    },
                    ShiftOpKind::RotateLeft => match rep.value() {
                        WordRepresentationEnum::Word32 => {
                            return V::from_v_word32_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word32_constant(rotate_left32(c_unsigned as u32, amount)),
                            );
                        }
                        WordRepresentationEnum::Word64 => {
                            return V::from_v_word64_word_with_bits(
                                rt::base_after!(
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .word64_constant(rotate_left64(c_unsigned, amount as usize)),
                            );
                        }
                    },
                }
            }
        }
        let mut amount: i32 = 0;
        if self.matcher.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(right), amount.p())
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
                let mut x = V::<Word>::new();
                if self.matcher.match_constant_shift_shift_op_kind(
                    V::from_v(left),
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .shift_right_arithmetic_shift_out_zeros(
                            x,
                            <ConstOrV<Word32, u32>>::new(k.wrapping_sub(l) as u32),
                            rep,
                        );
                    } else if k < l {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                if self.matcher.match_constant_right_shift(V::from_v(left), x.p(), rep, k.p()) && k == amount {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .word_bitwise_and(
                        x,
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                let mut x = V::<Word>::new();
                let mut left_shift_amount: i32 = 0;
                // (x << k) >> k
                if self.matcher.match_constant_shift_shift_op_kind(
                    V::from_v(left),
                    x.p(),
                    ShiftOpKind::ShiftLeft,
                    rep,
                    left_shift_amount.p(),
                ) && amount == left_shift_amount
                {
                    // x << (bit_width - 1) >> (bit_width - 1)  =>  0 - x  if x is 0 or 1
                    if amount == rep.bit_width() as i32 - 1 && self.is_bit(x) {
                        return rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .word_sub(
                            rt::base_after!(
                                self.asm::<AssemblerMachineOptimizationReducer>(),
                                AssemblerData,
                                AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                let mut x = V::<Word>::new();
                let mut inner_kind = ShiftOpKind::ShiftRightArithmeticShiftOutZeros;
                let mut inner_rep = WordRepresentation::new();
                let mut inner_amount: i32 = 0;
                if self.matcher.match_constant_shift(
                    V::from_v(left),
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
            let mut amount = V::<Word32>::new();
            let mut mask: usize = 0;
            if self.matcher.match_bitwise_and_with_constant::<_, u32>(
                V::from_v_word32_word_with_bits(right),
                amount.p(),
                mask.p(),
                WordRepresentation::word32(),
            ) && (mask & shift_mask) == shift_mask
            {
                return rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .shift(left, ConstOrV::from_v(amount), kind, rep);
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_shift_5::<
                V<Word>,
                V<Word32>,
            >(self, left, right, kind, rep),
        )
    }

    #[inline]
    pub unsafe fn reduce_branch_3(
        &self,
        condition: OpIndex,
        mut if_true: Ptr<Block>,
        mut if_false: Ptr<Block>,
        mut hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            // Try to replace the Branch by a Goto.
            let decision = self.match_bool_constant(V::from_op_index(condition));
            if decision.to_bool() {
                rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .goto(if *decision.deref_mut() { if_true } else { if_false });
                return V::invalid();
            }
            // Try to simplify the Branch's condition (eg, `if (x == 0) A else B` can
            // become `if (x) B else A`).
            let mut negated = false;
            let new_condition = optional_3::<OpIndex>::from_word32(Ptr::to(
                &mut self.reduce_branch_condition::<AssemblerMachineOptimizationReducer, List1>(
                    V::from_op_index(condition),
                    negated.p(),
                ),
            ));
            if new_condition.to_bool() {
                if negated {
                    swap_mut(if_true.p(), if_false.p());
                    hint = negate_branch_hint(hint);
                }
                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, Self)
                    .reduce_branch_3(*new_condition.value_mut(), if_true, if_false, hint);
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_branch_2::<
                OpIndex,
            >(self, condition, if_true, if_false, hint),
        )
    }

    #[inline]
    pub unsafe fn reduce_deoptimize_if_2(
        &self,
        condition: V<Word32>,
        frame_state: V<EagerFrameState>,
        mut negated: bool,
        parameters: Ptr<DeoptimizeParameters>,
    ) -> V<None_> {
        if should_skip_optimization_step() {
            return V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(self, condition, frame_state, negated, parameters));
        }
        let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(condition));
        if decision.to_bool() {
            if *decision.deref_mut() != negated {
                rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .deoptimize(frame_state, parameters);
            }
            // `DeoptimizeIf` doesn't produce a value.
            return V::invalid();
        }
        let new_condition =
            self.reduce_branch_condition::<AssemblerMachineOptimizationReducer, List1>(condition, negated.p());
        if new_condition.to_bool() {
            rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, Self)
                .reduce_deoptimize_if_2(*new_condition.value_mut(), frame_state, negated, parameters)
        } else {
            V::<None_>::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_deoptimize_if_2::<V<Word32>, V<EagerFrameState>>(self, condition, frame_state, negated, parameters))
        }
    }

    #[inline]
    pub unsafe fn reduce_trap_if_3(
        &self,
        condition: V<Word32>,
        frame_state: OptionalV<EagerFrameState>,
        mut negated: bool,
        trap_id: TrapId,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(condition));
            if decision.to_bool() {
                if *decision.deref_mut() != negated {
                    rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .wasm_trap_eager_frame_state(frame_state, trap_id);
                }
                // `trap_if` doesn't produce a value.
                return V::invalid();
            }
            let new_condition =
                self.reduce_branch_condition::<AssemblerMachineOptimizationReducer, List1>(condition, negated.p());
            if new_condition.to_bool() {
                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, Self)
                    .reduce_trap_if_3(*new_condition.value_mut(), frame_state, negated, trap_id);
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_trap_if_2::<
                V<Word32>,
                OptionalV<EagerFrameState>,
            >(self, condition, frame_state, negated, trap_id),
        )
    }

    #[inline]
    pub unsafe fn reduce_select_3(
        &self,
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
            let decision = self.match_bool_constant(V::from_v_word32_word_with_bits(cond));
            if decision.to_bool() {
                return *if *decision.deref_mut() { vtrue.p() } else { vfalse.p() };
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_select_3::<
                V<Word32>,
                V<Any>,
                0,
            >(self, cond, vtrue, vfalse, rep, hint, implem),
        )
    }

    #[inline]
    pub unsafe fn reduce_static_assert_2(&self, condition: V<Word32>, source: Ptr<i8>) -> V<None_> {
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
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_static_assert_2::<
                V<Word32>,
            >(self, condition, source),
        )
    }

    #[inline]
    pub unsafe fn reduce_switch_3(
        &self,
        input: V<Word32>,
        cases: Vector<SwitchOpCase>,
        default_case: Ptr<Block>,
        default_hint: BranchHint,
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let mut value: i32 = 0;
            if self.matcher.match_integral_word32_constant_i32(V::from_v_word32_word_with_bits(input), value.p()) {
                for if_value in rt::each(cases.begin(), cases.end()) {
                    if if_value.value == value {
                        rt::base_after!(
                            self.asm::<AssemblerMachineOptimizationReducer>(),
                            AssemblerData,
                            AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                        )
                        .goto(if_value.destination);
                        return V::new();
                    }
                }
                rt::base_after!(
                    self.asm::<AssemblerMachineOptimizationReducer>(),
                    AssemblerData,
                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                )
                .goto(default_case);
                return V::new();
            }
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_switch_word32_3(
                self,
                input,
                cases,
                default_case,
                default_hint,
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_store_2(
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
    ) -> V<None_> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            if stored_rep.size_in_bytes() <= 4 {
                value = self.try_remove_word32_to_word64_conversion(V::from_op_index(value)).base;
            }
            index =
                OptionalOpIndex::from_op_index(self.reduce_memory_index::<AssemblerMachineOptimizationReducer, List1>(
                    index.value_or_invalid(),
                    offset.p(),
                    element_scale.p(),
                ));
            match stored_rep.to_memory_representation_enum() {
                1 | 0 => {
                    value = self
                        .reduce_with_truncation::<AssemblerMachineOptimizationReducer, List1>(
                            V::from_op_index(value),
                            u8::MAX as usize,
                            WordRepresentation::word32(),
                        )
                        .base;
                }
                3 | 2 => {
                    value = self
                        .reduce_with_truncation::<AssemblerMachineOptimizationReducer, List1>(
                            V::from_op_index(value),
                            u16::MAX as usize,
                            WordRepresentation::word32(),
                        )
                        .base;
                }
                5 | 4 => {
                    value = self
                        .reduce_with_truncation::<AssemblerMachineOptimizationReducer, List1>(
                            V::from_op_index(value),
                            u32::MAX as usize,
                            WordRepresentation::word32(),
                        )
                        .base;
                }
                _ => {}
            }
            // If index is invalid and base is `left+right`, we use `left` as base and
            // `right` as index.
            if !index.valid() && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627841>::VALUE }>(V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*self.matcher).cast::<WordBinopOp>(V::from_op_index(base_idx));
                base_idx = base.left().base;
                index = OptionalOpIndex::from_op_index(base.right().base);
                // We go through the Store stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Store.
                rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor).store_optional_op_index_atomic_memory_order(base_idx, index, value, kind, stored_rep, write_barrier, memory_order, offset, element_scale, maybe_initializing_or_transitioning, maybe_trusted_pointer_tag);
                return V::invalid();
            }
            return V::from_op_index(
                UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_store_2(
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
                ),
            );
        }
        V::from_op_index(
            UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_store_2(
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
            ),
        )
    }

    #[inline]
    pub unsafe fn reduce_load_2(
        &self,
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
                index = OptionalOpIndex::from_op_index(
                    self.reduce_memory_index::<AssemblerMachineOptimizationReducer, List1>(
                        index.value_or_invalid(),
                        offset.p(),
                        element_scale.p(),
                    ),
                );
                if !kind.tagged_base_bit() && !index.valid() {
                    let mut left = V::<Word64>::new();
                    let mut right = V::<Word64>::new();
                    if self.matcher.match_word_add::<_, ValueMatch<Word64, usize>>(
                        V::from_op_index(base_idx),
                        left.p(),
                        right.p(),
                        WordRepresentation::word_ptr(),
                    ) && self.try_adjust_offset(
                        offset.p(),
                        self.matcher.get(V::from_v_word64_word_with_bits(right)),
                        element_scale,
                    ) {
                        base_idx = left.base;
                        continue;
                    }
                }
                break;
            }
            if kind.tagged_base_bit() && !kind.is_atomic() && !index.valid() {
                let base =
                    self.matcher.try_cast::<ConstantOp, { OPERATION_T_OPCODE as u8 }>(V::from_op_index(base_idx));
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                                )
                                .heap_constant(Ptr::to(&mut map.arrow()).arrow().object())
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
                                    self.asm::<AssemblerMachineOptimizationReducer>(),
                                    AssemblerData,
                                    AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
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
            if !index.valid() && self.matcher.is_op_mask_t::<{ OP_MASK_T_MASK_281470681743615 }, { OpMaskT::<WordBinopOp, 0xffff000000ff, 1099511627841>::VALUE }>(V::from_op_index(base_idx)) {
    // DCHECK_EQ(element_scale, 0);
                let base = (*self.matcher).cast::<WordBinopOp>(V::from_op_index(base_idx));
                base_idx = base.left().base;
                index = OptionalOpIndex::from_op_index(base.right().base);
                // We go through the Load stack again, which might merge {index} into
                // {offset}, or just do other optimizations on this Load.
                return rt::base_after!(self.asm::<AssemblerMachineOptimizationReducer>(), AssemblerData, AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor).load_optional_op_index_register_representation(base_idx, index, kind, loaded_rep, result_rep, offset, element_scale);
            }
            return UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_load_2(
                self,
                base_idx,
                index,
                kind,
                loaded_rep,
                result_rep,
                offset,
                element_scale,
            );
        }
        UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_load_2(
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

    #[inline]
    pub unsafe fn reduce_simd256_extract128_lane(&self, input: V<Simd256>, lane: u8) -> V<Simd128> {
        'no_change: {
            if should_skip_optimization_step() {
                break 'no_change;
            }
            let constant_input = self
                .asm::<AssemblerMachineOptimizationReducer>()
                .get(input.base)
                .try_cast::<Simd256ConstantOp, { OperationT::<Simd256ConstantOp>::OPCODE as u8 }>();
            if constant_input.is_null() {
                break 'no_change;
            }
            match lane {
                0 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .simd128_constant(constant_input.value.data());
                }
                1 => {
                    return rt::base_after!(
                        self.asm::<AssemblerMachineOptimizationReducer>(),
                        AssemblerData,
                        AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor
                    )
                    .simd128_constant(constant_input.value.index((SIMD256_SIZE / 2) as usize));
                }
                _ => {
                    unreachable!();
                }
            }
        }
        V::from_op_index(UniformReducerAdapter::<AssemblerOpInterfaceMachineOptimizationReducerGraphVisitor>::reduce_simd256_extract128_lane_3::<V<Simd256>>(self, input, lane))
    }
}
